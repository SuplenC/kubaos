use super::*;
use crate::testing;
use crate::testing::at;

#[test]
fn a_feed_lists_each_warning_with_its_areas_times_and_document() {
    let entries = feed(testing::FEED_POLAND).expect("a feed");

    assert_eq!(entries.len(), 3);
    let fog = &entries[0];
    assert_eq!(fog.areas, ["PL3261"]);
    assert_eq!(fog.event, "Yellow Fog warning");
    assert_eq!(fog.sent, at("2026-12-25T11:10:00Z"));
    assert_eq!(fog.onset, at("2026-12-25T23:00:00Z"));
    assert_eq!(fog.expires, at("2026-12-26T11:00:00Z"));
    assert_eq!(
        fog.document,
        "https://feeds.meteoalarm.org/api/v1/warnings/feeds-poland/e0d74568-ed8d-42e9-b48d-ee61b9925fd0"
    );
    assert!(fog.polygons.is_empty());
}

#[test]
fn a_warning_is_in_force_from_its_onset_until_it_expires() {
    let fog = &feed(testing::FEED_POLAND).expect("a feed")[0];

    assert!(!fog.in_force(at("2026-12-25T22:59:59Z")));
    assert!(fog.in_force(at("2026-12-25T23:00:00Z")));
    assert!(!fog.in_force(at("2026-12-26T11:00:00Z")));
}

#[test]
fn the_united_kingdoms_warnings_carry_their_polygons() {
    let entries = feed(testing::FEED_UK).expect("a feed");

    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.areas.is_empty()));
    let flood = &entries[0];
    assert_eq!(flood.polygons.len(), 1);
    assert_eq!(flood.polygons[0][0], (50.7875, -0.94139));
}

#[test]
fn what_is_not_a_feed_is_refused() {
    assert!(feed(b"<html><body>Not here</body></html>").is_err());
    assert!(feed(b"{\"page\": {}}").is_err());
    assert!(feed(b"").is_err());
}

#[test]
fn a_cap_document_holds_its_words_in_each_language_with_its_level() {
    let alert = alert(testing::CAP_POLAND).expect("a CAP document");

    assert_eq!(alert.sender, "https://www.imgw.pl");
    assert_eq!(alert.sent, at("2026-12-25T11:10:00Z"));
    assert_eq!(alert.infos.len(), 2);
    assert_eq!(alert.level(), Some(2));
    let polish = alert.info_in("pl").expect("Polish");
    assert_eq!(polish.event, "Żółty alert na gęsta mgła");
    let english = alert.info_in("de").expect("English, for a language it lacks");
    assert_eq!(english.event, "Yellow Fog warning");
    assert!(english.description.starts_with("It is forecasted dense fog"));
}

#[test]
fn a_level_falls_back_on_the_severity() {
    let body = String::from_utf8(testing::CAP_POLAND.to_vec())
        .expect("text")
        .replace("<valueName>awareness_level</valueName>", "<valueName>other</valueName>")
        .replace("<severity>Moderate</severity>", "<severity>Severe</severity>");

    assert_eq!(alert(body.as_bytes()).expect("a CAP document").level(), Some(3));
}
