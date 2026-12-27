use super::ROW_RADIUS;
use super::WELL_INSET;
use super::WELL_RADIUS;
use super::flow_columns;
use crate::look::concentric;
use crate::tokens::Radius;

#[test]
fn rows_are_concentric_with_their_well() {
    assert_eq!(concentric(WELL_RADIUS.corner(), WELL_INSET), Some(ROW_RADIUS));
}

#[test]
fn a_rows_corner_is_the_row_radius() {
    assert_eq!(ROW_RADIUS, Radius::Row.corner());
}

#[test]
fn a_flowing_list_has_one_column_in_a_text_columns_width() {
    assert_eq!(flow_columns(560.0), 1);
}

#[test]
fn a_flowing_list_fills_a_wider_well_with_columns_two_thirds_of_a_text_column_wide() {
    assert_eq!(flow_columns(800.0), 2);
    assert_eq!(flow_columns(1200.0), 3);
}

#[test]
fn a_flowing_list_has_a_column_however_narrow_its_well() {
    assert_eq!(flow_columns(0.0), 1);
}
