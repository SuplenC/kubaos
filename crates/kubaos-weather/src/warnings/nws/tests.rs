use super::*;
use crate::testing;
use crate::testing::at;

#[test]
fn the_alerts_at_a_point_are_read_with_their_office_and_times() {
    let alerts = alerts(testing::NWS_SEATTLE).expect("alerts");

    assert_eq!(alerts.len(), 3);
    let advisory = &alerts[0];
    assert_eq!(advisory.event, "Coastal Flood Advisory");
    assert_eq!(advisory.office, "NWS Seattle WA");
    assert_eq!(advisory.rank, 1);
    assert_eq!(advisory.sent, at("2026-12-25T18:12:00Z"));
    assert_eq!(advisory.ends, at("2026-12-25T23:00:00Z"));
    let statement = &alerts[2];
    assert_eq!(statement.ends, at("2026-12-26T00:00:00Z"), "no end: until it expires");
}

#[test]
fn the_services_refusal_is_no_list() {
    assert!(alerts(testing::NWS_REFUSAL).is_err());
}
