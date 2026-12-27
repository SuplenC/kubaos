use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use kubaos_geometry::Fixed;
use kubaos_geometry::Frame;
use kubaos_geometry::Role;
use kubaos_ui::Mode;
use kubaos_ui::Scale;

use super::Twinless;
use super::frames;
use super::parity_with;
use super::rules;
use crate::SHOT_WIDTH;
use crate::pages::components::SECTIONS;
use crate::shot;
use crate::specimen::Page;
use crate::specimen::Specimen;

fn count(node: &kubaos_geometry::Node, matches: &dyn Fn(&Role) -> bool) -> usize {
    usize::from(matches(&node.role)) + node.children.iter().map(|c| count(c, matches)).sum::<usize>()
}

#[test]
fn every_page_holds_to_the_geometry_rules_at_every_scale_in_both_modes() {
    shot::load_fonts();
    let frames = frames().expect("lay every page out");

    let findings = kubaos_geometry::check(&frames, &rules());

    let report: Vec<String> = findings.iter().take(40).map(ToString::to_string).collect();
    assert!(
        findings.is_empty(),
        "{} geometry finding(s), `cargo run -p kubaos-specimen -- check` lists them:\n{}",
        findings.len(),
        report.join("\n")
    );
}

#[test]
fn the_probes_report_the_components_pages_buttons_texts_and_icons() {
    shot::load_fonts();
    let frames = frames().expect("lay every page out");
    let parts: Vec<_> = frames
        .iter()
        .filter(|f| f.page.starts_with("components-") && f.mode == "dark" && (f.scale - 1.0).abs() < f32::EPSILON)
        .collect();
    let counted = |matches: &dyn Fn(&Role) -> bool| parts.iter().map(|f| count(&f.root, matches)).sum::<usize>();

    let buttons =
        counted(&|role| matches!(role, Role::Component { name, .. } if name == "Button" || name == "IconButton"));
    let texts = counted(&|role| matches!(role, Role::Text { content, .. } if !content.is_empty()));
    let icons = counted(&|role| matches!(role, Role::Icon { .. }));

    assert_eq!(parts.len(), SECTIONS.len() + 2, "the head, each section and the gaps");
    assert!(buttons > 100, "{buttons} buttons");
    assert!(texts > 100, "{texts} texts");
    assert!(icons > 50, "{icons} icons");
}

/// DESIGN.md's table of variants: each component name, the words its variant may use, and which
/// measures it fixes, or each set of them it may.
fn documented_variants() -> BTreeMap<String, (BTreeSet<String>, Vec<Fixed>)> {
    let design = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/DESIGN.md"))
        .expect("read docs/DESIGN.md");
    let table = design
        .split("<!-- variants:start -->")
        .nth(1)
        .and_then(|rest| rest.split("<!-- variants:end -->").next())
        .expect("DESIGN.md's variants table");
    let backticked = |cell: &str| -> Vec<String> { cell.split('`').skip(1).step_by(2).map(str::to_owned).collect() };
    let mut documented = BTreeMap::new();
    for row in table.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let fixed = match cells[3] {
            "both" => vec![Fixed::BOTH],
            "height" => vec![Fixed::HEIGHT],
            "height or none" => vec![Fixed::HEIGHT, Fixed::NONE],
            "width" => vec![Fixed {
                width: true,
                height: false,
                holds: false,
            }],
            "none" => vec![Fixed::NONE],
            "none, holds content" => vec![Fixed::HOLDS],
            "both, holds content" => vec![Fixed {
                holds: true,
                ..Fixed::BOTH
            }],
            other => panic!("{other:?} isn't a fixed measure"),
        };
        let words: BTreeSet<String> = backticked(cells[2]).into_iter().collect();
        for name in backticked(cells[1]) {
            documented.insert(name, (words.clone(), fixed.clone()));
        }
    }
    documented
}

#[test]
fn every_component_reports_the_variant_words_and_fixed_measures_design_md_documents() {
    shot::load_fonts();
    let frames = frames().expect("lay every page out");
    let documented = documented_variants();
    let mut reported: BTreeMap<String, (BTreeSet<String>, Vec<Fixed>)> = BTreeMap::new();
    let mut pending: Vec<&kubaos_geometry::Node> = frames.iter().map(|f| &f.root).collect();
    while let Some(node) = pending.pop() {
        if let Role::Component { name, variant, fixed } = &node.role {
            let entry = reported.entry(name.clone()).or_default();
            if !entry.1.contains(fixed) {
                entry.1.push(*fixed);
            }
            entry.0.extend(variant.split_whitespace().map(str::to_owned));
        }
        pending.extend(&node.children);
    }

    for (name, (words, fixed)) in &reported {
        let (allowed, documented_fixed) = documented
            .get(name)
            .unwrap_or_else(|| panic!("{name} isn't in DESIGN.md's variants table"));
        assert!(
            fixed.iter().all(|fixed| documented_fixed.contains(fixed)),
            "{name} fixes {fixed:?}, and DESIGN.md says {documented_fixed:?}"
        );
        let undocumented: Vec<&String> = words.difference(allowed).collect();
        assert!(
            undocumented.is_empty(),
            "{name} uses undocumented variant words {undocumented:?}"
        );
    }
    let missing: Vec<&String> = documented.keys().filter(|name| !reported.contains_key(*name)).collect();
    assert!(
        missing.is_empty(),
        "DESIGN.md documents {missing:?}, which no page reports"
    );
}

/// Every component of DESIGN.md's variants table has a page under `docs/design/components/` with
/// a heading naming it, and DESIGN.md's index links every page, so a component documented in one
/// place is found from the other.
#[test]
fn every_documented_component_has_a_page_and_every_page_is_in_the_index() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let design = fs::read_to_string(docs.join("DESIGN.md")).expect("read docs/DESIGN.md");
    let mut headed = BTreeSet::new();
    let mut unlisted = Vec::new();
    for entry in fs::read_dir(docs.join("design/components")).expect("read docs/design/components") {
        let path = entry.expect("read a page").path();
        let page = fs::read_to_string(&path).expect("read a page");
        for heading in page.lines().filter_map(|line| line.strip_prefix("## ")) {
            headed.extend(heading.split('`').skip(1).step_by(2).map(str::to_owned));
        }
        let name = path.file_name().and_then(|name| name.to_str()).expect("a page's name");
        if !design.contains(&format!("(design/components/{name})")) {
            unlisted.push(name.to_owned());
        }
    }

    let homeless: Vec<String> = documented_variants()
        .into_keys()
        .filter(|name| !headed.contains(name))
        .collect();
    assert!(
        homeless.is_empty(),
        "no page under docs/design/components/ has a heading for {homeless:?}"
    );
    assert!(unlisted.is_empty(), "DESIGN.md's index doesn't link {unlisted:?}");
}

#[test]
fn components_with_no_twin_count_each_page_once_whatever_its_frames() {
    let mut twinless = Twinless::default();
    let dialogs = |count: usize| vec!["Dialog Info".to_owned(); count];
    twinless.add("dialog", dialogs(6));
    twinless.add("dialog", dialogs(6));
    // A sample drawn in one mode only is in one of the page's frames.
    twinless.add("dialog", [dialogs(6), vec!["Ring".to_owned()]].concat());
    twinless.add("settings", dialogs(1));

    let counted = twinless.counted();

    assert_eq!(
        counted,
        BTreeMap::from([("Dialog Info".to_owned(), 7), ("Ring".to_owned(), 1)])
    );
}

/// The components page's iced parts, dark at 1x, in the page's order.
fn iced_parts() -> Vec<Frame> {
    iced_parts_at(Mode::Dark, Scale::X1)
}

/// The components page's iced parts in `mode` at `scale`, in the page's order.
fn iced_parts_at(mode: Mode, scale: Scale) -> Vec<Frame> {
    shot::load_fonts();
    Specimen::parts(Page::Components)
        .into_iter()
        .map(|part| {
            let specimen = Specimen {
                page: Page::Components,
                mode,
                scale,
                seconds: 0.0,
                live: false,
                part,
            };
            shot::frame(&specimen, SHOT_WIDTH).expect("lay the part out")
        })
        .collect()
}

/// A folder as `qml-specimen frames` writes it, from `frames` and the list of parts `names`, dark
/// at 1x.
fn written(frames: &[Frame], names: &[String]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a folder for the frames");
    for frame in frames {
        let text = serde_json::to_string(frame).expect("the frame as JSON");
        fs::write(dir.path().join(format!("{}.json", frame.name())), text).expect("write the frame");
    }
    list(dir.path(), "dark-1x", names);
    dir
}

/// The list of parts `names` `qml-specimen frames` writes for the mode and scale `at`, as
/// `light-1.5x`.
fn list(dir: &Path, at: &str, names: &[String]) {
    let mut listed = names.join("\n");
    listed.push('\n');
    fs::write(dir.join(format!("components-{at}.parts")), listed).expect("write the list");
}

fn names(frames: &[Frame]) -> Vec<String> {
    frames
        .iter()
        .map(|frame| frame.page.trim_start_matches("components-").to_owned())
        .collect()
}

#[test]
fn qml_frames_written_from_the_iced_ones_are_the_same_parts() {
    let iced = iced_parts();
    let dir = written(&iced, &names(&iced));

    let report = parity_with(&iced, dir.path()).expect("compare the frames");

    assert_eq!(report.differences, 0, "{:?}", report.lines);
    assert_eq!(report.frames, SECTIONS.len() + 2);
}

#[test]
fn a_part_qml_lacks_and_one_it_has_alone_are_two_differences() {
    let iced = iced_parts();
    let mut qml: Vec<Frame> = iced
        .iter()
        .filter(|frame| frame.page != "components-badges")
        .cloned()
        .collect();
    let mut unknown = qml[3].clone();
    unknown.page = "components-unknown".to_owned();
    qml.push(unknown);
    let dir = written(&qml, &names(&qml));

    let report = parity_with(&iced, dir.path()).expect("compare the frames");

    assert_eq!(report.differences, 2, "{:?}", report.lines);
    assert!(
        report
            .lines
            .iter()
            .any(|line| line.contains("iced page has the part badges and QML hasn't")),
        "{:?}",
        report.lines
    );
    assert!(
        report
            .lines
            .iter()
            .any(|line| line.contains("QML has the part unknown and the iced page hasn't")),
        "{:?}",
        report.lines
    );
}

#[test]
fn two_qml_sections_of_one_name_are_a_difference() {
    let iced = iced_parts();
    let mut listed = names(&iced);
    let tabs = listed.iter().position(|name| name == "tabs").expect("a tabs part");
    listed.insert(tabs + 1, "tabs".to_owned());
    let dir = written(&iced, &listed);

    let report = parity_with(&iced, dir.path()).expect("compare the frames");

    assert_eq!(report.differences, 1, "{:?}", report.lines);
    assert!(
        report.lines[0].contains("2 of QML's sections are named tabs"),
        "{:?}",
        report.lines
    );
}

#[test]
fn two_qml_sections_swapped_are_a_difference() {
    let iced = iced_parts();
    let mut listed = names(&iced);
    let tabs = listed.iter().position(|name| name == "tabs").expect("a tabs part");
    listed.swap(tabs, tabs + 1);
    let dir = written(&iced, &listed);

    let report = parity_with(&iced, dir.path()).expect("compare the frames");

    assert_eq!(report.differences, 1, "{:?}", report.lines);
    assert!(report.lines[0].contains("is in another place"), "{:?}", report.lines);
}

#[test]
fn a_missing_list_of_parts_is_a_difference() {
    let iced = iced_parts();
    let dir = written(&iced, &names(&iced));
    fs::remove_file(dir.path().join("components-dark-1x.parts")).expect("remove the list");

    let report = parity_with(&iced, dir.path()).expect("compare the frames");

    assert_eq!(report.differences, 1, "{:?}", report.lines);
    assert!(report.lines[0].contains("QML listed no parts"), "{:?}", report.lines);
}

#[test]
fn a_part_qml_listed_and_wrote_no_frame_of_is_a_difference_by_name() {
    let iced = iced_parts();
    let dir = written(&iced, &names(&iced));
    fs::remove_file(dir.path().join("components-badges-dark-1x.json")).expect("remove a frame");

    let report = parity_with(&iced, dir.path()).expect("compare the frames");

    assert_eq!(report.differences, 1, "{:?}", report.lines);
    assert_eq!(
        report.lines[0],
        "components-badges-dark-1x: QML listed this part and wrote no frame of it"
    );
    assert_eq!(report.frames, SECTIONS.len() + 1);
}

#[test]
fn each_mode_and_scale_is_held_to_its_own_list_of_parts() {
    let mut iced = iced_parts();
    let light = iced_parts_at(Mode::Light, Scale::X1_5);
    let dir = written(&[iced.as_slice(), light.as_slice()].concat(), &names(&iced));
    let mut listed = names(&light);
    listed.retain(|name| name != "badges");
    list(dir.path(), "light-1.5x", &listed);
    iced.extend(light);

    let report = parity_with(&iced, dir.path()).expect("compare the frames");

    assert_eq!(report.differences, 1, "{:?}", report.lines);
    assert!(
        report.lines[0].starts_with("components-light-1.5x: the iced page has the part badges"),
        "{:?}",
        report.lines
    );
    assert_eq!(report.frames, 2 * (SECTIONS.len() + 2) - 1);
}
