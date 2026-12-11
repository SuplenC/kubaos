use super::list_row;
use crate::icon::Icon;

fn variant(row: &super::ListRow<'_, ()>) -> String {
    row.variant().join(" ")
}

#[test]
fn a_rows_variant_says_its_lines_and_its_lead() {
    assert_eq!(variant(&list_row("Polish")).trim(), "one-line");
    assert_eq!(
        variant(&list_row("Kissa").subtitle("Open").icon(Icon::Wifi)).trim(),
        "two-line icon"
    );
}

#[test]
fn a_tall_rows_variant_says_its_title_stands_alone() {
    let row = list_row("Files").tile(Icon::Folder).tall().tight();

    assert_eq!(variant(&row), "two-line tile title-alone");
}

#[test]
fn a_row_with_a_tip_says_so_in_its_variant() {
    let row = list_row("Start on login")
        .subtitle("Files")
        .tile(Icon::RocketLaunch)
        .tip("Press [Ctrl] [K] on an app.");

    assert_eq!(variant(&row), "two-line tile tip");
}
