use kubaos_clock::settings::HomeCity;

use super::*;

fn found(name: &str, zone: &str, latitude: f64) -> Found {
    Found {
        name: name.into(),
        region: String::new(),
        country: "Somewhere".into(),
        latitude,
        longitude: 1.0,
        zone: zone.into(),
    }
}

fn settings(zones: &[&str]) -> Settings {
    Settings {
        zones: zones.iter().map(|zone| (*zone).to_owned()).collect(),
        ..Settings::default()
    }
}

#[test]
fn with_the_weather_off_nothing_is_wanted_at_all() {
    let settings = Settings {
        weather: false,
        ..settings(&["Asia/Tokyo"])
    };

    let wanted = wanted(&settings, &Zones::new(), Some("Europe/Warsaw"), &Lookups::new());

    assert_eq!(wanted, Wanted::default());
}

#[test]
fn a_picked_home_city_is_read_at_its_own_coordinates() {
    let settings = Settings {
        home_city: Some(HomeCity {
            name: "Berlin".into(),
            region: "New Hampshire".into(),
            country: "United States".into(),
            latitude: 44.46867,
            longitude: -71.18508,
            zone: "America/New_York".into(),
        }),
        ..settings(&[])
    };

    let wanted = wanted(&settings, &Zones::new(), Some("Europe/Warsaw"), &Lookups::new());

    let home = wanted.home().expect("home");
    assert_eq!((home.name.as_str(), home.zone.as_str()), ("Berlin", "America/New_York"));
    assert!(wanted.lookups.is_empty());
}

#[test]
fn without_a_picked_city_home_is_the_time_zones_looked_up_once() {
    let zones = Zones::new();

    let before = wanted(&settings(&[]), &zones, Some("Europe/Warsaw"), &Lookups::new());
    let lookups = Lookups::from([(
        "Europe/Warsaw".to_owned(),
        Some(found("Warszawa", "Europe/Warsaw", 52.2)),
    )]);
    let after = wanted(&settings(&[]), &zones, Some("Europe/Warsaw"), &lookups);

    assert_eq!(before.places, []);
    assert_eq!(before.home_name, "Warsaw");
    assert_eq!(
        before.lookups,
        [Lookup {
            zone: "Europe/Warsaw".into(),
            label: "Warsaw".into(),
            home: true
        }]
    );
    assert_eq!(after.home().expect("home").name, "Warszawa");
    assert_eq!(after.lookups, []);
}

#[test]
fn a_zone_with_no_city_has_no_home() {
    let wanted = wanted(&settings(&[]), &Zones::new(), Some("UTC"), &Lookups::new());

    assert_eq!(wanted, Wanted::default());
}

#[test]
fn an_extra_clock_keeps_its_label_and_one_the_search_found_nothing_for_has_no_weather() {
    let lookups = Lookups::from([
        (
            "Europe/Warsaw".to_owned(),
            Some(found("Warszawa", "Europe/Warsaw", 52.2)),
        ),
        ("Asia/Tokyo".to_owned(), Some(found("東京", "Asia/Tokyo", 35.7))),
        ("America/Sao_Paulo".to_owned(), None),
    ]);

    let wanted = wanted(
        &settings(&["Asia/Tokyo", "America/Sao_Paulo", "Europe/London"]),
        &Zones::new(),
        Some("Europe/Warsaw"),
        &lookups,
    );

    let names: Vec<&str> = wanted.places.iter().map(|place| place.name.as_str()).collect();
    assert_eq!(names, ["Warszawa", "Tokyo"]);
    assert_eq!(wanted.places[1].role, Role::Clock("Asia/Tokyo".into()));
    assert_eq!(wanted.lookups.len(), 1);
    assert_eq!(wanted.lookups[0].zone, "Europe/London");
}
