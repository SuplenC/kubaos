use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use kubaos_geometry::Fixed;
use kubaos_geometry::Role;

use super::Twinless;
use super::frames;
use super::rules;
use crate::shot;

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

    assert!(parts.len() > 1, "{} parts of the components page", parts.len());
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
