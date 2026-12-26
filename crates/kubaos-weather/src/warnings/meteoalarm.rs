//! MeteoAlarm's answers: a country's Atom feed, which lists the warnings in force or to come with
//! the areas each covers, and one warning's CAP document, which holds its words in each language it
//! was issued in.
//!
//! A feed entry is one warning in one area: a warning over three areas is three entries, each
//! linking the same CAP document. An area given both ways is two entries, one with its `EMMA_ID`
//! and one with its polygon, which share the [`Entry::area`] they stand for. Cancelled warnings
//! leave the feed.
//!
//! # Owns
//!
//! - [`Entry`] and reading a feed ([`feed`]); [`Alert`], [`Info`] and reading a CAP document
//!   ([`alert`]); the info block an entry names ([`Alert::block`]) and its words in a language
//!   ([`Alert::words`]).
//!
//! # Not here
//!
//! - Which entries hold for a place: [`super::matching`]. Where a feed is: [`super::sources`].

use jiff::Timestamp;
use roxmltree::Document;
use roxmltree::Node;

use super::sources;

/// CAP 1.2's namespace, which the feed's warning fields are in.
const CAP: &str = "urn:oasis:names:tc:emergency:cap:1.2";
/// Atom's namespace.
const ATOM: &str = "http://www.w3.org/2005/Atom";

/// One warning in a feed, in one area.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The CAP area it stands for: its document and the area's place in it, the same for the
    /// entry that gives the area by `EMMA_ID` and the one that gives it by polygon.
    pub area: String,
    /// The CAP document's info block it stands for (`index_info` in its id), whose level, times
    /// and areas it gives.
    pub info: usize,
    /// The areas it covers, by `EMMA_ID`, as its geocodes or the link to it on MeteoAlarm's map
    /// name them.
    pub areas: Vec<String>,
    /// The polygons it covers, each a ring of points as latitude and longitude.
    pub polygons: Vec<Vec<(f64, f64)>>,
    pub event: String,
    /// When it was issued, its onset and its end, in ms since the epoch.
    pub sent: i64,
    pub onset: i64,
    pub expires: i64,
    /// Its CAP document's URL.
    pub document: String,
}

impl Entry {
    /// Whether it is in force at `now`, in ms since the epoch.
    pub fn in_force(&self, now: i64) -> bool {
        self.onset <= now && now < self.expires
    }
}

/// Why an answer couldn't be read.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("the answer isn't XML")]
    Xml(#[source] roxmltree::Error),
    #[error("the answer is no {0}")]
    Shape(&'static str),
    #[error("the answer is nested deeper than {DEPTH} elements")]
    Deep,
}

/// The deepest nesting of elements a feed or a CAP document is read with: theirs is under ten,
/// and the XML reader takes a frame of the stack for each level, on a thread with little of it.
const DEPTH: usize = 64;

/// Refuses `text` nested deeper than [`DEPTH`], read through once, before it is parsed. Comments,
/// CDATA, processing instructions and declarations are passed over, their end looked for only after
/// their opener (so `<!-->` opens a comment and doesn't close one), and a start tag ends at the
/// first `>` outside its attributes' quotes, as the XML reader ends them.
fn shallow(text: &str) -> Result<(), ReadError> {
    let mut depth = 0usize;
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        rest = &rest[at..];
        let skip_to = |open: &str, end: &str| {
            rest[open.len()..]
                .find(end)
                .map_or(rest.len(), |at| open.len() + at + end.len())
        };
        let step = if rest.starts_with("<!--") {
            skip_to("<!--", "-->")
        } else if rest.starts_with("<![CDATA[") {
            skip_to("<![CDATA[", "]]>")
        } else if rest.starts_with("<?") {
            skip_to("<?", "?>")
        } else if rest.starts_with("<!") {
            skip_to("<!", ">")
        } else if rest.starts_with("</") {
            depth = depth.saturating_sub(1);
            skip_to("</", ">")
        } else {
            let end = tag_end(rest);
            if !rest[..end].ends_with("/>") {
                depth += 1;
                if depth > DEPTH {
                    return Err(ReadError::Deep);
                }
            }
            end
        };
        rest = &rest[step..];
    }
    Ok(())
}

/// How long the start tag `rest` begins with is, to its `>` outside quotes; all of it when it has
/// none.
fn tag_end(rest: &str) -> usize {
    let mut quote = None;
    for (at, byte) in rest.bytes().enumerate() {
        match (quote, byte) {
            (None, b'"' | b'\'') => quote = Some(byte),
            (Some(open), _) if byte == open => quote = None,
            (None, b'>') => return at + 1,
            _ => {}
        }
    }
    rest.len()
}

/// The warnings in the feed `body`. An entry missing its times or its document is left out.
///
/// # Errors
///
/// [`ReadError`] when the body isn't an Atom feed.
pub fn feed(body: &[u8]) -> Result<Vec<Entry>, ReadError> {
    let text = std::str::from_utf8(body).map_err(|_| ReadError::Shape("text"))?;
    shallow(text)?;
    let doc = Document::parse(text).map_err(ReadError::Xml)?;
    let root = doc.root_element();
    if !root.has_tag_name((ATOM, "feed")) {
        return Err(ReadError::Shape("Atom feed"));
    }
    Ok(root
        .children()
        .filter(|node| node.has_tag_name((ATOM, "entry")))
        .filter_map(read_entry)
        .collect())
}

fn read_entry(entry: Node<'_, '_>) -> Option<Entry> {
    let cap = |name: &str| child_text(entry, CAP, name);
    if cap("status").is_some_and(|status| status != "Actual") || cap("message_type") == Some("Cancel") {
        return None;
    }
    let sent = time(cap("sent")?)?;
    let onset = cap("onset").or(cap("effective")).map_or(Some(sent), time)?;
    let document = entry
        .children()
        .filter(|node| node.has_tag_name((ATOM, "link")))
        .find(|link| link.attribute("type") == Some("application/cap+xml"))?
        .attribute("href")
        .filter(|href| href.starts_with(sources::DOCUMENTS))?
        .to_owned();
    // A warning given by another code (France's, Bulgaria's and Hungary's NUTS) still names its
    // area's `EMMA_ID` in the link to it on MeteoAlarm's map.
    let mut areas: Vec<String> = entry
        .children()
        .filter(|node| node.has_tag_name((CAP, "geocode")))
        .filter(|geocode| {
            child_text(*geocode, ATOM, "valueName").or(child_text(*geocode, "", "valueName")) == Some("EMMA_ID")
        })
        .filter_map(|geocode| child_text(geocode, ATOM, "value").or(child_text(geocode, "", "value")))
        .chain(
            entry
                .children()
                .filter(|node| node.has_tag_name((ATOM, "link")))
                .filter_map(|link| link.attribute("href")?.split_once("geocode=EMMA_ID:"))
                .map(|(_, code)| code),
        )
        .filter(|code| !code.is_empty())
        .map(str::to_owned)
        .collect();
    areas.sort();
    areas.dedup();
    let polygons = entry
        .children()
        .filter(|node| node.has_tag_name((CAP, "polygon")))
        .filter_map(|polygon| ring(polygon.text()?))
        .collect();
    let id = entry
        .children()
        .find(|node| node.has_tag_name((ATOM, "id")))
        .and_then(|id| id.text());
    let info = id.and_then(info_of).unwrap_or(0);
    let area = id.map_or_else(
        || format!("{document}#{}", cap("areaDesc").unwrap_or_default()),
        area_of,
    );
    Some(Entry {
        area,
        info,
        areas,
        polygons,
        event: cap("event").unwrap_or_default().to_owned(),
        sent,
        onset,
        expires: time(cap("expires")?)?,
        document,
    })
}

/// The CAP area an entry's `id` stands for: the id less the index of its polygon or geocode, which
/// is all that tells the entries of one area apart.
fn area_of(id: &str) -> String {
    let Some((base, query)) = id.split_once('?') else {
        return id.to_owned();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|param| !param.starts_with("index_polygon=") && !param.starts_with("index_geocode="))
        .collect();
    format!("{base}?{}", kept.join("&"))
}

/// The info block an entry's `id` names, `index_info=N`.
fn info_of(id: &str) -> Option<usize> {
    id.split_once('?')?
        .1
        .split('&')
        .find_map(|param| param.strip_prefix("index_info="))?
        .parse()
        .ok()
}

/// A CAP polygon, `lat,lon lat,lon …`; none with fewer than three points or one that doesn't read.
fn ring(text: &str) -> Option<Vec<(f64, f64)>> {
    let points: Option<Vec<(f64, f64)>> = text
        .split_whitespace()
        .map(|pair| {
            let (lat, lon) = pair.split_once(',')?;
            Some((lat.parse().ok()?, lon.parse().ok()?))
        })
        .collect();
    points.filter(|points| points.len() >= 3)
}

/// A warning's CAP document.
#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    /// Who issued it: a service's site.
    pub sender: String,
    /// When it was issued, ms since the epoch.
    pub sent: i64,
    /// Its info blocks, in the document's order, which a feed entry's `index_info` counts in: one
    /// for each language of each thing it warns of.
    pub infos: Vec<Info>,
}

/// One info block of a warning: its words in one language, and what they are about.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    /// Its language, as CAP writes it (`pl-PL`, `en-GB`).
    pub language: String,
    pub event: String,
    pub description: String,
    /// MeteoAlarm's level, 1 (green) to 4 (red), from its `awareness_level`, else from its
    /// severity, where Minor says nothing: Germany's yellow warnings are Minor.
    pub level: Option<u8>,
    /// What it warns of, by the number of its `awareness_type` (`1` of `1; Wind`), which is the
    /// same in every language.
    pub hazard: Option<String>,
    /// Its onset and its end, in ms since the epoch, and its areas: their geocodes and polygons,
    /// sorted. Two blocks with these, its level and its hazard the same say one thing in two
    /// languages.
    pub onset: Option<i64>,
    pub expires: Option<i64>,
    pub areas: Vec<String>,
}

impl Info {
    /// Whether `other` is this block in another language: the same level, hazard, times and areas.
    pub fn says_as(&self, other: &Info) -> bool {
        self.level == other.level
            && self.hazard == other.hazard
            && self.onset == other.onset
            && self.expires == other.expires
            && self.areas == other.areas
    }

    /// Whether it says no particular awareness is required: MeteoAlarm's level 1, green, which is
    /// no warning.
    pub fn green(&self) -> bool {
        self.level == Some(1)
    }
}

impl Alert {
    /// Its block number `index`, as a feed entry names it; the first when it has no such block.
    pub fn block(&self, index: usize) -> Option<&Info> {
        self.infos.get(index).or_else(|| self.infos.first())
    }

    /// The words of block `index` in `language` (`pl`): of the block itself and the blocks that say
    /// the same as it, the one in that very language, else in its macrolanguage (Bokmål and
    /// Nynorsk are both Norwegian), else in English, else the block itself; the block itself first
    /// at each step.
    pub fn words(&self, index: usize, language: &str) -> Option<&Info> {
        let named = self.block(index)?;
        let blocks = || std::iter::once(named).chain(self.infos.iter().filter(|info| info.says_as(named)));
        let exactly = |wanted: &str| blocks().find(|info| code(info).eq_ignore_ascii_case(wanted));
        Some(
            exactly(language)
                .or_else(|| blocks().find(|info| macro_language(code(info)) == macro_language(language)))
                .or_else(|| exactly("en"))
                .unwrap_or(named),
        )
    }
}

/// `info`'s language, without its region (`pl` of `pl-PL`).
fn code(info: &Info) -> &str {
    info.language.split(['-', '_']).next().unwrap_or_default()
}

/// The macrolanguage of the language `code`: Norwegian (`no`) for Bokmål (`nb`) and Nynorsk
/// (`nn`), else the language itself, in small letters.
fn macro_language(code: &str) -> String {
    match code.to_ascii_lowercase().as_str() {
        "nb" | "nn" => "no".to_owned(),
        other => other.to_owned(),
    }
}

/// The CAP document `body`.
///
/// # Errors
///
/// [`ReadError`] when the body isn't a CAP alert with a time of issue.
pub fn alert(body: &[u8]) -> Result<Alert, ReadError> {
    let text = std::str::from_utf8(body).map_err(|_| ReadError::Shape("text"))?;
    shallow(text)?;
    let doc = Document::parse(text).map_err(ReadError::Xml)?;
    let root = doc.root_element();
    if !root.has_tag_name((CAP, "alert")) {
        return Err(ReadError::Shape("CAP alert"));
    }
    let field = |node: Node<'_, '_>, name: &str| child_text(node, CAP, name).unwrap_or_default().to_owned();
    let sent = child_text(root, CAP, "sent")
        .and_then(time)
        .ok_or(ReadError::Shape("CAP alert with its time of issue"))?;
    let infos = root
        .children()
        .filter(|node| node.has_tag_name((CAP, "info")))
        .map(|info| Info {
            language: child_text(info, CAP, "language").unwrap_or("en-US").to_owned(),
            event: field(info, "event"),
            description: field(info, "description"),
            level: awareness_level(info).or_else(|| severity_level(child_text(info, CAP, "severity")?)),
            hazard: parameter(info, "awareness_type")
                .and_then(|value| value.split(';').next())
                .map(|number| number.trim().to_owned()),
            onset: child_text(info, CAP, "onset")
                .or(child_text(info, CAP, "effective"))
                .and_then(time),
            expires: child_text(info, CAP, "expires").and_then(time),
            areas: info_areas(info),
        })
        .collect();
    Ok(Alert {
        sender: field(root, "sender"),
        sent,
        infos,
    })
}

/// The geocodes and polygons of an `info`'s areas, sorted, its area names left out: they are in its
/// language.
fn info_areas(info: Node<'_, '_>) -> Vec<String> {
    let mut areas: Vec<String> = info
        .children()
        .filter(|node| node.has_tag_name((CAP, "area")))
        .flat_map(|area| area.children())
        .filter_map(|node| {
            if node.has_tag_name((CAP, "geocode")) {
                child_text(node, CAP, "value").map(str::to_owned)
            } else if node.has_tag_name((CAP, "polygon")) {
                node.text().map(|text| text.trim().to_owned())
            } else {
                None
            }
        })
        .collect();
    areas.sort();
    areas
}

/// The level of an `info`'s `awareness_level` parameter, `2; yellow; Moderate`.
fn awareness_level(info: Node<'_, '_>) -> Option<u8> {
    parameter(info, "awareness_level")
        .and_then(|value| value.split(';').next()?.trim().parse().ok())
        .filter(|level| (1..=4).contains(level))
}

/// The value of `info`'s parameter `name`.
fn parameter<'a>(info: Node<'a, '_>, name: &str) -> Option<&'a str> {
    info.children()
        .filter(|node| node.has_tag_name((CAP, "parameter")))
        .find(|parameter| child_text(*parameter, CAP, "valueName") == Some(name))
        .and_then(|parameter| child_text(parameter, CAP, "value"))
}

/// MeteoAlarm's level for a CAP severity, for a block with no `awareness_level`: Moderate yellow,
/// Severe orange, Extreme red. Minor says nothing of it: Germany's yellow warnings are Minor, so it
/// is never taken for green.
pub fn severity_level(severity: &str) -> Option<u8> {
    match severity {
        "Moderate" => Some(2),
        "Severe" => Some(3),
        "Extreme" => Some(4),
        _ => None,
    }
}

/// The trimmed text of `node`'s first child named `name` in `namespace`, none when it is missing
/// or empty.
fn child_text<'a>(node: Node<'a, '_>, namespace: &str, name: &str) -> Option<&'a str> {
    node.children()
        .find(|child| {
            child.is_element()
                && child.tag_name().name() == name
                && child.tag_name().namespace().unwrap_or_default() == namespace
        })
        .and_then(|child| child.text())
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

/// An RFC 3339 time in ms since the epoch.
pub fn time(text: &str) -> Option<i64> {
    text.parse::<Timestamp>().ok().map(Timestamp::as_millisecond)
}

#[cfg(test)]
mod tests;
