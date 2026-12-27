use std::fs;

use super::*;
use crate::forecast;
use crate::search::Found;
use crate::testing;

fn reading() -> Reading {
    Reading {
        read_at: testing::at("2026-12-15T09:50:00Z"),
        entries: vec![Entry {
            latitude: 52.52,
            longitude: 13.41,
            forecast: forecast::forecasts(testing::BERLIN, 1).expect("reads").remove(0),
        }],
    }
}

#[test]
fn a_reading_comes_back_as_it_was_kept() {
    let dir = tempfile::tempdir().expect("a folder");

    save_reading(dir.path(), &reading()).expect("saved");

    assert_eq!(super::reading(dir.path()), Some(reading()));
    assert!(!dir.path().join("forecast.json.new").exists());
}

#[test]
fn a_damaged_cache_is_dropped() {
    let dir = tempfile::tempdir().expect("a folder");
    fs::write(dir.path().join(FORECAST_FILE), "{\"version\":1,\"body\":{\"read_at\":").expect("write");
    fs::write(dir.path().join(PLACES_FILE), "{\"version\":99,\"body\":{}}").expect("write");

    assert_eq!(super::reading(dir.path()), None);
    assert_eq!(lookups(dir.path()), Lookups::new());
    assert!(!dir.path().join(FORECAST_FILE).exists());
    assert!(!dir.path().join(PLACES_FILE).exists());
}

#[test]
fn a_zone_the_search_found_nothing_for_is_kept_so_it_is_not_asked_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let kept = Lookups::from([
        ("Atlantis/Lost".to_owned(), None),
        (
            "Asia/Tokyo".to_owned(),
            Some(Found {
                name: "Tokyo".into(),
                region: "Tokyo".into(),
                country: "Japan".into(),
                latitude: 35.6895,
                longitude: 139.69171,
                zone: "Asia/Tokyo".into(),
            }),
        ),
    ]);

    save_lookups(dir.path(), &kept).expect("saved");

    assert_eq!(lookups(dir.path()), kept);
}

#[test]
fn a_reading_finds_a_place_by_its_point() {
    let reading = reading();

    assert!(
        reading
            .at(Point {
                latitude: 52.52,
                longitude: 13.41
            })
            .is_some()
    );
    assert!(
        reading
            .at(Point {
                latitude: 52.53,
                longitude: 13.41
            })
            .is_none()
    );
}
