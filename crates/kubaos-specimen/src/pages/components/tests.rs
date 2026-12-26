use std::collections::BTreeSet;

use super::Part;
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
