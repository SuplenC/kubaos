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
//!   ([`alert`]); picking the words for a language ([`Alert::info_in`]).
//!
//! # Not here
//!
//! - Which entries hold for a place: [`super::matching`]. Where a feed is: [`super::sources`].

use jiff::Timestamp;
use roxmltree::Document;
use roxmltree::Node;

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
}

/// The warnings in the feed `body`. An entry missing its times or its document is left out.
///
/// # Errors
///
/// [`ReadError`] when the body isn't an Atom feed.
pub fn feed(body: &[u8]) -> Result<Vec<Entry>, ReadError> {
    let text = std::str::from_utf8(body).map_err(|_| ReadError::Shape("text"))?;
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
        .attribute("href")?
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
    let area = entry
        .children()
        .find(|node| node.has_tag_name((ATOM, "id")))
        .and_then(|id| id.text())
        .map_or_else(
            || format!("{document}#{}", cap("areaDesc").unwrap_or_default()),
            area_of,
        );
    Some(Entry {
        area,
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
    /// Its words, one block a language.
    pub infos: Vec<Info>,
}

/// A warning's words in one language.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    /// Its language, as CAP writes it (`pl-PL`, `en-GB`).
    pub language: String,
    pub event: String,
    pub description: String,
    /// MeteoAlarm's level, 1 (green) to 4 (red), from its `awareness_level`, else its severity.
    pub level: Option<u8>,
}

impl Alert {
    /// Its words in `language` (`pl`), else in English, else the first it has.
    pub fn info_in(&self, language: &str) -> Option<&Info> {
        let speaks = |info: &&Info, language: &str| {
            info.language
                .split(['-', '_'])
                .next()
                .is_some_and(|code| code.eq_ignore_ascii_case(language))
        };
        self.infos
            .iter()
            .find(|info| speaks(info, language))
            .or_else(|| self.infos.iter().find(|info| speaks(info, "en")))
            .or_else(|| self.infos.first())
    }

    /// Its level: its blocks' highest.
    pub fn level(&self) -> Option<u8> {
        self.infos.iter().filter_map(|info| info.level).max()
    }
}

/// The CAP document `body`.
///
/// # Errors
///
/// [`ReadError`] when the body isn't a CAP alert with a time of issue.
pub fn alert(body: &[u8]) -> Result<Alert, ReadError> {
    let text = std::str::from_utf8(body).map_err(|_| ReadError::Shape("text"))?;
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
        })
        .collect();
    Ok(Alert {
        sender: field(root, "sender"),
        sent,
        infos,
    })
}

/// The level of an `info`'s `awareness_level` parameter, `2; yellow; Moderate`.
fn awareness_level(info: Node<'_, '_>) -> Option<u8> {
    info.children()
        .filter(|node| node.has_tag_name((CAP, "parameter")))
        .find(|parameter| child_text(*parameter, CAP, "valueName") == Some("awareness_level"))
        .and_then(|parameter| child_text(parameter, CAP, "value"))
        .and_then(|value| value.split(';').next()?.trim().parse().ok())
        .filter(|level| (1..=4).contains(level))
}

/// MeteoAlarm's level for a CAP severity: Minor is green, Moderate yellow, Severe orange, Extreme
/// red.
pub fn severity_level(severity: &str) -> Option<u8> {
    match severity {
        "Minor" => Some(1),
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
