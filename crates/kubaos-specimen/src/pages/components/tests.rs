use std::collections::BTreeSet;

use super::Part;
use super::SECTIONS;
use super::slug;

#[test]
fn every_part_has_a_name_of_its_own() {
    let names: Vec<String> = Part::each().map(Part::slug).collect();

    let unique: BTreeSet<&String> = names.iter().collect();

    assert_eq!(unique.len(), names.len(), "two parts share a name: {names:?}");
    assert!(
        names.iter().all(|name| !name.is_empty()),
        "a part with no name: {names:?}"
    );
}

#[test]
fn a_title_is_named_in_lower_case_with_hyphens_between_its_words() {
    assert_eq!(
        slug("Switches, checkboxes and radio buttons"),
        "switches-checkboxes-and-radio-buttons"
    );
    assert_eq!(slug("Kōbō's cards"), "k-b-s-cards");
    assert_eq!(slug("Step 2"), "step-2");
}

#[test]
fn the_page_is_its_head_each_section_and_the_gaps() {
    let parts: Vec<Part> = Part::each().collect();

    assert_eq!(parts.len(), SECTIONS.len() + 2);
    assert_eq!(parts.first(), Some(&Part::Head));
    assert_eq!(parts.last(), Some(&Part::Gaps));
}
