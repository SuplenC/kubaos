use super::*;
use crate::testing;
use crate::testing::at;
use crate::warnings::meteoalarm;
use crate::warnings::sources::COUNTRIES;

const KOSZALIN: Point = Point {
    latitude: 54.1944,
    longitude: 16.1722,
};

fn poland() -> &'static Country {
    COUNTRIES.iter().find(|country| country.code == "PL").expect("Poland")
}

#[test]
fn a_place_gets_the_warnings_in_force_over_its_areas() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    let areas = vec!["PL3261".to_owned()];

    let before = entries_for(&entries, &areas, KOSZALIN, at("2026-12-25T22:00:00Z"));
    let during = entries_for(&entries, &areas, KOSZALIN, at("2026-12-26T02:00:00Z"));
    let elsewhere = entries_for(&entries, &["PL1465".to_owned()], KOSZALIN, at("2026-12-26T02:00:00Z"));

    assert!(before.is_empty(), "the fog starts at 23:00");
    assert_eq!(during.len(), 1);
    assert_eq!(during[0].event, "Yellow Fog warning");
    assert!(elsewhere.is_empty(), "never a warning for another area");
}

#[test]
fn a_warning_is_shown_with_its_service_level_issue_and_end_in_the_persons_language() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    let alert = meteoalarm::alert(testing::CAP_POLAND).expect("a document");

    let shown = pick_meteoalarm(&[(&entries[0], &alert)], poland(), "pl").expect("a warning");
    let english = pick_meteoalarm(&[(&entries[0], &alert)], poland(), "fr").expect("a warning");

    assert_eq!(shown.event, "Żółty alert na gęsta mgła");
    assert_eq!(shown.service, "IMGW");
    assert_eq!(shown.level, Some(2));
    assert_eq!(shown.sent, at("2026-12-25T11:10:00Z"));
    assert_eq!(shown.ends, at("2026-12-26T11:00:00Z"));
    assert_eq!(english.event, "Yellow Fog warning");
}

#[test]
fn of_several_the_highest_level_shows_then_the_soonest_to_end() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    let yellow = meteoalarm::alert(testing::CAP_POLAND).expect("a document");
    let orange_text = String::from_utf8(testing::CAP_POLAND.to_vec())
        .expect("text")
        .replace("2; yellow; Moderate", "3; orange; Severe")
        .replace("Yellow Fog warning", "Orange Fog warning");
    let orange = meteoalarm::alert(orange_text.as_bytes()).expect("a document");
    let mut sooner = entries[0].clone();
    sooner.expires -= 3_600_000;

    let highest = pick_meteoalarm(&[(&entries[0], &yellow), (&entries[1], &orange)], poland(), "en");
    let soonest = pick_meteoalarm(&[(&entries[0], &yellow), (&sooner, &yellow)], poland(), "en");

    assert_eq!(highest.expect("a warning").event, "Orange Fog warning");
    assert_eq!(soonest.expect("a warning").ends, sooner.expires);
}

#[test]
fn a_united_kingdom_warning_holds_where_its_polygon_does() {
    let entries = meteoalarm::feed(testing::FEED_UK).expect("a feed");
    let glasgow = Point {
        latitude: 55.8642,
        longitude: -4.2518,
    };
    let london = Point {
        latitude: 51.5072,
        longitude: -0.1276,
    };
    let now = at("2026-12-26T06:00:00Z");

    let found = entries_for(&entries, &[], glasgow, now);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].event, "Yellow rain warning");
    assert!(entries_for(&entries, &[], london, now).is_empty());
}

#[test]
fn the_nws_shows_the_most_severe_alert_in_force() {
    let alerts = nws::alerts(testing::NWS_SEATTLE).expect("alerts");

    let afternoon = pick_nws(&alerts, at("2026-12-25T21:00:00Z")).expect("an alert");
    let tomorrow = pick_nws(&alerts, at("2026-12-26T13:00:00Z")).expect("an alert");

    assert_eq!(afternoon.event, "Special Weather Statement", "moderate over minor");
    assert_eq!(afternoon.service, "NWS Seattle WA");
    assert_eq!(afternoon.level, None);
    assert_eq!(tomorrow.event, "Coastal Flood Warning");
    assert_eq!(pick_nws(&alerts, at("2026-12-27T00:00:00Z")), None);
}
