//! The geometry check of the specimen: every page laid out at every supported scale, light and
//! dark, the components page a part at a time, then held to the design language's rules
//! (`kubaos-geometry`). And parity with QML: the components page as `KubaOS.Components` lays it
//! out, part by part, held to the same rules and to the iced parts' boxes.
//!
//! # Owns
//!
//! - The frames of every page ([`frames`]), the rules from the tokens ([`rules`]), the parity
//!   report ([`parity`]), and the mockups' components held to the specimen's ([`mockup`]).
//!
//! # Not here
//!
//! - Laying one page out: [`crate::shot::frame`]. The rules themselves: `kubaos-geometry`.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use kubaos_geometry::Frame;
use kubaos_geometry::Rules;
use kubaos_geometry::parity;
use kubaos_ui::Mode;
use kubaos_ui::Scale;
use kubaos_ui::tokens;
use kubaos_ui::tokens::Space;

use crate::SHOT_WIDTH;
use crate::shot;
use crate::specimen::Page;
use crate::specimen::Specimen;

/// The rules of the tokens: the grid and the spacing scale.
pub fn rules() -> Rules {
    Rules {
        grid: f32::from(tokens::GRID),
        spacing: Space::ALL.iter().map(|space| f32::from(space.px())).collect(),
        container: tokens::CONTAINER
            .iter()
            .map(|&(from, padding)| (f32::from(from), f32::from(padding.px())))
            .collect(),
    }
}

/// Every page, dark then light, at every supported scale, laid out as the screenshots are: the
/// components page a part at a time.
///
/// # Errors
///
/// As [`shot::frame`].
pub fn frames() -> Result<Vec<Frame>, shot::Error> {
    let mut frames = Vec::new();
    for page in Page::ALL {
        frames.extend(page_frames(page)?);
    }
    Ok(frames)
}

/// `page`'s frames, dark then light, at every supported scale, each scale's parts in the page's
/// order. The `identical` rule holds each component to the first of its kind in this order: the
/// same as the whole page's, so laying the page out a part at a time picks the same first.
fn page_frames(page: Page) -> Result<Vec<Frame>, shot::Error> {
    let mut frames = Vec::new();
    for mode in [Mode::Dark, Mode::Light] {
        for scale in Scale::SUPPORTED {
            for part in Specimen::parts(page) {
                let specimen = Specimen {
                    page,
                    mode,
                    scale,
                    seconds: 0.0,
                    live: false,
                    part,
                };
                frames.push(shot::frame(&specimen, SHOT_WIDTH)?);
            }
        }
    }
    Ok(frames)
}

/// What the parity check found.
#[derive(Debug, Default)]
pub struct Parity {
    /// How many QML frames were compared.
    pub frames: usize,
    /// Nodes where QML and iced part ways.
    pub differences: usize,
    /// Geometry findings in the QML frames.
    pub findings: usize,
    /// What to print: the first differences of each frame, then the findings.
    pub lines: Vec<String>,
}

/// Why the QML frames couldn't be compared.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ParityError {
    #[error("reading {}", path.display())]
    Read {
        path: std::path::PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("reading the frame in {}", path.display())]
    Frame {
        path: std::path::PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("laying the iced page out")]
    Shot(#[source] shot::Error),
}

/// The components page as `KubaOS.Components` lays it out, a part at a time, read from `dir` as
/// `components-PART-MODE-SCALEx.json` for every part in both modes at every supported scale, held
/// to the geometry rules and to the iced part's boxes, node for node. QML's parts, as it lists them
/// in `components-MODE-SCALEx.parts`, are held to the iced page's as a list: a part one side has
/// and the other lacks, a name twice, or a part in another place is a difference.
///
/// # Errors
///
/// When a QML frame can't be read, or the iced page can't be laid out.
pub fn parity(dir: &Path) -> Result<Parity, ParityError> {
    let iced = page_frames(Page::Components).map_err(ParityError::Shot)?;
    parity_with(&iced, dir)
}

/// [`parity`] with the iced page's frames given: each mode and scale's parts in the page's order.
fn parity_with(iced: &[Frame], dir: &Path) -> Result<Parity, ParityError> {
    let mut report = Parity::default();
    let mut qml_frames = Vec::new();
    let mut at_each: Vec<(String, Vec<&Frame>)> = Vec::new();
    for frame in iced {
        let at = format!("{}-{}x", frame.mode, frame.scale);
        match at_each.last_mut() {
            Some((last, frames)) if *last == at => frames.push(frame),
            _ => at_each.push((at, vec![frame])),
        }
    }
    let page = Page::Components.slug();
    for (at, frames) in at_each {
        let listed = dir.join(format!("{page}-{at}.parts"));
        let qml_names: Vec<String> = match fs::read_to_string(&listed) {
            Ok(text) => text
                .lines()
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect(),
            Err(source) if source.kind() == io::ErrorKind::NotFound => {
                report.differences += 1;
                report.lines.push(format!(
                    "{page}-{at}: QML listed no parts ({} is missing)",
                    listed.display()
                ));
                continue;
            }
            Err(source) => return Err(ParityError::Read { path: listed, source }),
        };
        let iced_names: Vec<String> = frames.iter().map(|frame| part_name(frame, page)).collect();
        for difference in order_differences(&iced_names, &qml_names) {
            report.differences += 1;
            report.lines.push(format!("{page}-{at}: {difference}"));
        }
        for (iced, name) in frames.iter().zip(&iced_names) {
            if !qml_names.contains(name) {
                continue;
            }
            let frame_name = iced.name();
            let path = dir.join(format!("{frame_name}.json"));
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(source) if source.kind() == io::ErrorKind::NotFound => {
                    report.differences += 1;
                    report
                        .lines
                        .push(format!("{frame_name}: QML listed this part and wrote no frame of it"));
                    continue;
                }
                Err(source) => return Err(ParityError::Read { path, source }),
            };
            let qml: Frame = serde_json::from_str(&text).map_err(|source| ParityError::Frame { path, source })?;
            let differences = parity::compare(iced, &qml, ("iced", "QML"));
            report.differences += differences.len();
            report
                .lines
                .extend(differences.iter().take(parity::SHOWN).map(ToString::to_string));
            if differences.len() > parity::SHOWN {
                report.lines.push(format!(
                    "{frame_name}: {} more difference(s)",
                    differences.len() - parity::SHOWN
                ));
            }
            report.frames += 1;
            qml_frames.push(qml);
        }
    }
    let findings = kubaos_geometry::check(&qml_frames, &rules());
    report.findings = findings.len();
    report.lines.extend(findings.iter().map(ToString::to_string));
    Ok(report)
}

/// The part an iced frame of `page` shows: its page name past `page-`.
fn part_name(frame: &Frame, page: &str) -> String {
    frame
        .page
        .strip_prefix(page)
        .and_then(|rest| rest.strip_prefix('-'))
        .unwrap_or(&frame.page)
        .to_owned()
}

/// How QML's list of parts differs from the iced page's, each difference in words: a name QML has
/// twice (two sections with one title), a part one side has and the other lacks, and a part both
/// have in another place. The parts in place are the longest run both lists hold in the same
/// order; each other part both have is out of place.
fn order_differences(iced: &[String], qml: &[String]) -> Vec<String> {
    let mut differences = Vec::new();
    let mut seen = BTreeSet::new();
    let mut twice = BTreeSet::new();
    for name in qml {
        if !seen.insert(name) && twice.insert(name) {
            let count = qml.iter().filter(|other| *other == name).count();
            differences.push(format!(
                "{count} of QML's sections are named {name}, from their titles: each needs a title of its own"
            ));
        }
    }
    let mut unique_qml = Vec::new();
    let mut kept = BTreeSet::new();
    for name in qml {
        if kept.insert(name) {
            unique_qml.push(name);
        }
    }
    for name in iced.iter().filter(|name| !seen.contains(name)) {
        differences.push(format!(
            "the iced page has the part {name} and QML hasn't: its file, its line in the page's list, or a title in other words"
        ));
    }
    for name in unique_qml.iter().filter(|name| !iced.contains(name)) {
        differences.push(format!("QML has the part {name} and the iced page hasn't"));
    }
    let both_iced: Vec<&String> = iced.iter().filter(|name| seen.contains(name)).collect();
    let both_qml: Vec<&String> = unique_qml.into_iter().filter(|name| iced.contains(name)).collect();
    let in_place = longest_common(&both_iced, &both_qml);
    let before = |list: &[&String], name: &String| -> String {
        let at = list.iter().position(|other| *other == name).unwrap_or(0);
        at.checked_sub(1)
            .map_or_else(|| "first".to_owned(), |previous| format!("after {}", list[previous]))
    };
    for name in both_qml.iter().filter(|name| !in_place.contains(*name)) {
        differences.push(format!(
            "the part {name} is in another place: QML lays it out {}, the iced page {}",
            before(&both_qml, name),
            before(&both_iced, name)
        ));
    }
    differences
}

/// The longest run of names `one` and `other` both hold in the same order.
fn longest_common<'a>(one: &[&'a String], other: &[&'a String]) -> BTreeSet<&'a String> {
    let mut lengths = vec![vec![0_usize; other.len() + 1]; one.len() + 1];
    for (i, a) in one.iter().enumerate().rev() {
        for (j, b) in other.iter().enumerate().rev() {
            lengths[i][j] = if a == b {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let mut kept = BTreeSet::new();
    let (mut i, mut j) = (0, 0);
    while i < one.len() && j < other.len() {
        if one[i] == other[j] {
            kept.insert(one[i]);
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    kept
}

/// What holding the mockups' frames to the specimen found.
#[derive(Debug, Default)]
pub struct Mockup {
    /// How many mockup frames were read.
    pub frames: usize,
    /// How many of their components had a twin in the specimen.
    pub compared: usize,
    /// The components with no twin (words the specimen doesn't show, a part it doesn't draw), by
    /// name and variant (`Dialog Info`), each with how many the pages draw: the most any one frame
    /// of a page holds, added up over the pages.
    pub unmatched: BTreeMap<String, usize>,
    /// The components drawn ahead of their twins, each with why and how many places it differs,
    /// as `Popover reading "Open": 3 difference(s), menu.md: …`.
    pub ahead: Vec<String>,
    /// Boxes of a component that differ from its twin's.
    pub differences: usize,
    /// Geometry findings in the mockup frames.
    pub findings: usize,
    /// What to print: the first differences of each frame, then the findings.
    pub lines: Vec<String>,
}

/// The mockup site's frames in `dir` (`PAGE-MODE-SCALEx.json`, from `scripts/render.ts`), each
/// held to the geometry rules, and each of its components to its twin on the specimen's pages at
/// the same mode and scale, wherever each page puts it. With `shell_only`, the parts only
/// `KubaOS.Components` has are twins too: the QML specimen's frames of them in that directory.
///
/// # Errors
///
/// When a directory or a frame in it can't be read, or a page of the specimen can't be laid out.
pub fn mockup(dir: &Path, shell_only: Option<&Path>) -> Result<Mockup, ParityError> {
    let mut specimen = frames().map_err(ParityError::Shot)?;
    if let Some(shell_only) = shell_only {
        specimen.extend(read_frames(shell_only)?);
    }
    let mut report = Mockup::default();
    let mockups = read_frames(dir)?;
    let mut twinless = Twinless::default();
    for frame in &mockups {
        let found = parity::components(&specimen, frame, ("specimen", "mockup"));
        report.frames += 1;
        report.compared += found.compared;
        report.differences += found.differences.len();
        report
            .lines
            .extend(found.differences.iter().take(parity::SHOWN).map(ToString::to_string));
        if found.differences.len() > parity::SHOWN {
            report.lines.push(format!(
                "{}: {} more difference(s)",
                frame.name(),
                found.differences.len() - parity::SHOWN
            ));
        }
        twinless.add(&frame.page, found.unmatched);
        report.ahead.extend(
            found
                .ahead
                .iter()
                .map(|a| format!("{}: {} difference(s), {}", a.component, a.differences, a.reason)),
        );
    }
    let findings = kubaos_geometry::check(&mockups, &rules());
    report.findings = findings.len();
    report.lines.extend(findings.iter().map(ToString::to_string));
    report.unmatched = twinless.counted();
    report.ahead.sort();
    report.ahead.dedup();
    Ok(report)
}

/// Every frame in `dir`, its `.json` files in the order of their names.
fn read_frames(dir: &Path) -> Result<Vec<Frame>, ParityError> {
    let entries = fs::read_dir(dir).map_err(|source| ParityError::Read {
        path: dir.to_path_buf(),
        source,
    })?;
    let mut paths: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).map_err(|source| ParityError::Read {
                path: path.clone(),
                source,
            })?;
            serde_json::from_str(&text).map_err(|source| ParityError::Frame { path, source })
        })
        .collect()
}

/// The components with no twin, counted per page. Every frame of a page draws the same samples,
/// but for one drawn in one mode only, so a page draws as many of a kind as its fullest frame.
#[derive(Debug, Default)]
struct Twinless {
    /// Per page, per kind (`Dialog Info`), the most any one of its frames holds.
    pages: BTreeMap<String, BTreeMap<String, usize>>,
}

impl Twinless {
    /// One frame of `page`, with the kind of each component in it that has no twin.
    fn add(&mut self, page: &str, kinds: Vec<String>) {
        let mut in_frame: BTreeMap<String, usize> = BTreeMap::new();
        for kind in kinds {
            *in_frame.entry(kind).or_default() += 1;
        }
        let most = self.pages.entry(page.to_owned()).or_default();
        for (kind, count) in in_frame {
            let page_most = most.entry(kind).or_default();
            *page_most = (*page_most).max(count);
        }
    }

    /// Each kind with how many the pages draw, added up over them.
    fn counted(self) -> BTreeMap<String, usize> {
        let mut counted = BTreeMap::new();
        for (kind, count) in self.pages.into_values().flatten() {
            *counted.entry(kind).or_default() += count;
        }
        counted
    }
}

#[cfg(test)]
mod tests;
