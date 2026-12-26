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

const RIGA: Point = Point {
    latitude: 56.9754,
    longitude: 24.1285,
};

const DAUGAVPILS: Point = Point {
    latitude: 55.8747,
    longitude: 26.5362,
};

/// At sea off Groningen, inside the polygon of Rottum's wind warning.
const ROTTUM: Point = Point {
    latitude: 53.7942,
    longitude: 6.0189,
};

const AMSTERDAM: Point = Point {
    latitude: 52.3676,
    longitude: 4.9041,
};

/// The areas file's word on a place inside the areas `inside`, holding the shapes of `held`.
fn placed(inside: &[&str], held: &[&str]) -> Placed {
    Placed {
        inside: inside.iter().map(|code| (*code).to_owned()).collect(),
        held: held.iter().map(|code| (*code).to_owned()).collect(),
    }
}

/// Every area of the Polish feed's cut, in the file.
fn polish_file(inside: &[&str]) -> Placed {
    placed(inside, &["PL3261", "PL2461", "PL805", "PL1465"])
}

#[test]
fn a_warning_given_by_emma_id_holds_in_its_areas_and_nowhere_else() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    let night = at("2026-12-26T02:00:00Z");

    let before = matched(
        &entries,
        KOSZALIN,
        Some(&polish_file(&["PL3261"])),
        at("2026-12-25T22:00:00Z"),
    );
    let during = matched(&entries, KOSZALIN, Some(&polish_file(&["PL3261"])), night);
    let elsewhere = matched(&entries, KOSZALIN, Some(&polish_file(&["PL1465"])), night);

    assert!(needs_areas(&entries, night));
    assert!(
        before.held.iter().all(|entry| entry.event != "Yellow Fog warning"),
        "the fog starts at 23:00"
    );
    assert_eq!(during.held.len(), 1);
    assert_eq!(during.held[0].event, "Yellow Fog warning");
    assert!(!during.unplaced);
    assert!(elsewhere.held.is_empty(), "never a warning for another area");
    assert!(!elsewhere.unplaced, "every warning in force is placed, elsewhere");
}

#[test]
fn a_warning_whose_areas_the_file_lacks_cannot_be_placed() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    let night = at("2026-12-26T02:00:00Z");

    let lacking = matched(&entries, KOSZALIN, Some(&placed(&["PL1465"], &["PL1465"])), night);
    let no_file = matched(&entries, KOSZALIN, None, night);

    assert!(lacking.held.is_empty());
    assert!(lacking.unplaced);
    assert!(no_file.unplaced);
}

#[test]
fn a_warning_given_by_a_polygon_alone_holds_where_it_does_with_no_file() {
    let entries = meteoalarm::feed(testing::FEED_LATVIA).expect("a feed");
    let night = at("2026-12-26T02:00:00Z");

    let riga = matched(&entries, RIGA, None, night);
    let daugavpils = matched(&entries, DAUGAVPILS, None, night);

    assert!(
        !needs_areas(&entries, night),
        "Latvia's areas are in the file, its warning isn't"
    );
    assert_eq!(riga.held.len(), 1);
    assert_eq!(riga.held[0].event, "Yellow Fog Warning");
    assert!(daugavpils.held.is_empty());
    assert!(!daugavpils.unplaced);
}

#[test]
fn an_area_given_both_ways_is_placed_by_its_polygon() {
    let entries = meteoalarm::feed(testing::FEED_NETHERLANDS).expect("a feed");
    let now = at("2026-12-26T12:00:00Z");
    // The file puts Amsterdam inside NL805, which the polygon doesn't reach.
    let file = placed(&["NL805"], &["NL805"]);

    let rottum = matched(&entries, ROTTUM, None, now);
    let amsterdam = matched(&entries, AMSTERDAM, Some(&file), now);

    assert!(!needs_areas(&entries, now));
    assert_eq!(rottum.held.len(), 1, "one warning, though two entries");
    assert_eq!(rottum.held[0].event, "Moderate Wind");
    assert!(
        amsterdam.held.is_empty(),
        "the warning's own outline over the file's area"
    );
    assert!(!amsterdam.unplaced);
}

#[test]
fn a_warning_that_gives_no_area_cannot_be_placed() {
    let mut entries = meteoalarm::feed(testing::FEED_LATVIA).expect("a feed");
    entries[0].polygons.clear();

    let found = matched(&entries, RIGA, None, at("2026-12-26T02:00:00Z"));

    assert!(found.held.is_empty());
    assert!(found.unplaced);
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

    let found = matched(&entries, glasgow, None, now).held;

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].event, "Yellow rain warning");
    assert!(matched(&entries, london, None, now).held.is_empty());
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

#[test]
fn a_green_all_clear_is_no_warning() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    let green_text = String::from_utf8(testing::CAP_POLAND.to_vec())
        .expect("text")
        .replace("2; yellow; Moderate", "1; green; Minor");
    let green = meteoalarm::alert(green_text.as_bytes()).expect("a document");
    let yellow = meteoalarm::alert(testing::CAP_POLAND).expect("a document");

    assert_eq!(pick_meteoalarm(&[(&entries[0], &green)], poland(), "en"), None);
    assert_eq!(
        pick_meteoalarm(&[(&entries[0], &green), (&entries[1], &yellow)], poland(), "en")
            .expect("the yellow one")
            .level,
        Some(2)
    );
}

#[test]
fn the_level_shown_is_the_named_blocks() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    // Only the Polish block, block 0, turns orange; the entry names block 1, the English one.
    let text = String::from_utf8(testing::CAP_POLAND.to_vec()).expect("text").replacen(
        "2; yellow; Moderate",
        "3; orange; Severe",
        1,
    );
    let alert = meteoalarm::alert(text.as_bytes()).expect("a document");

    let shown = pick_meteoalarm(&[(&entries[0], &alert)], poland(), "en").expect("a warning");

    assert_eq!(shown.level, Some(2));
}

#[test]
fn the_blocks_of_one_document_are_held_apart() {
    let entries = meteoalarm::feed(testing::FEED_POLAND).expect("a feed");
    let mut other_block = entries[0].clone();
    other_block.info = 0;
    other_block.area = format!("{}-polish", entries[0].area);
    let both = [entries[0].clone(), other_block];

    let found = matched(
        &both,
        KOSZALIN,
        Some(&polish_file(&["PL3261"])),
        at("2026-12-26T02:00:00Z"),
    );

    assert_eq!(found.held.len(), 2);
}
