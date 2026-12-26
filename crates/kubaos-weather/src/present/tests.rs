use kubaos_clock::settings::Temperature;
use kubaos_clock::settings::WindSpeed;

use super::*;
use crate::cache::Entry;
use crate::fetch::Point;
use crate::forecast;
use crate::testing;
use crate::testing::at;

const UNITS: Units = Units {
    temperature: Temperature::Celsius,
    wind: WindSpeed::KilometresPerHour,
};

fn place(zone: &str, role: Role) -> Place {
    Place {
        role,
        name: zone.rsplit('/').next().unwrap_or(zone).to_owned(),
        country: "Somewhere".into(),
        zone: zone.into(),
        point: Point {
            latitude: 1.0,
            longitude: 2.0,
        },
    }
}

/// The forecast for `zone` from the local midnight of `first`, read at `read_at`.
fn read(zone: &str, first: &str, read_at: i64) -> Forecast {
    let answer = testing::week(zone, first, read_at);
    forecast::forecasts(answer.to_string().as_bytes(), 1)
        .expect("reads")
        .remove(0)
}

fn dates(city: &Value) -> Vec<&str> {
    city["days"]
        .as_array()
        .expect("days")
        .iter()
        .map(|day| day["date"].as_str().expect("a date"))
        .collect()
}

#[test]
fn a_reading_is_current_under_two_hours_aged_to_a_day_and_lost_past_it() {
    let read_at = at("2026-12-15T10:00:00Z");
    let hours = |n: i64| read_at + n * 3_600_000;

    assert_eq!(Age::of(read_at, hours(2) - 1), Age::Current);
    assert_eq!(Age::of(read_at, hours(2)), Age::Aged);
    assert_eq!(Age::of(read_at, hours(24)), Age::Aged);
    assert_eq!(Age::of(read_at, hours(24) + 1), Age::Lost);
    assert_eq!(Age::next_change(read_at, read_at), Some(hours(2)));
    assert_eq!(Age::next_change(read_at, hours(3)), Some(hours(24) + 1));
    assert_eq!(Age::next_change(read_at, hours(25)), None);
}

#[test]
fn today_shows_twelve_hours_from_the_one_now_and_another_day_from_eight() {
    let now = at("2026-12-15T09:47:00Z");
    let forecast = read("Europe/Berlin", "2026-12-15", now);

    let city = city(&place("Europe/Berlin", Role::Home), &forecast, now, &Told::Off);

    let today = &city["days"][0]["hours"];
    assert_eq!(today.as_array().expect("hours").len(), 12);
    assert_eq!(today[0]["at"], at("2026-12-15T09:00:00Z"));
    let tomorrow = &city["days"][1]["hours"];
    assert_eq!(tomorrow[0]["at"], at("2026-12-16T07:00:00Z"));
    assert_eq!(tomorrow.as_array().expect("hours").len(), 12);
    assert_eq!(city["days"][1]["sunrise"], 6 * 60 + 30);
    assert_eq!(city["offset"], 3600);
    assert_eq!(city["temperature"], 20.0);
    assert_eq!(city["readings"]["rain"], 1.0);
    assert_eq!(city["readings"]["visibility"], 24.0);
    assert_eq!(city["warning"], Value::Null);
    assert_eq!(city["warnings"], "off");
    assert_eq!(city["warningsFrom"], "");
}

#[test]
fn midnight_at_home_is_already_tomorrow_morning_there() {
    let read_at = at("2026-12-15T14:00:00Z");
    let tokyo = read("Asia/Tokyo", "2026-12-15", read_at);
    // 23:30 in Warsaw is 07:30 the next day in Tokyo.
    let now = at("2026-12-15T22:30:00Z");

    let city = city(
        &place("Asia/Tokyo", Role::Clock("Asia/Tokyo".into())),
        &tokyo,
        now,
        &Told::Off,
    );

    assert_eq!(dates(&city)[0], "2026-12-16");
    assert_eq!(dates(&city).len(), 6);
    assert_eq!(city["days"][0]["hours"][0]["at"], at("2026-12-15T22:00:00Z"));
}

#[test]
fn either_side_of_the_date_line_has_its_own_today() {
    let now = at("2026-12-15T12:00:00Z");
    let kiritimati = read("Pacific/Kiritimati", "2026-12-16", now);
    let pago_pago = read("Pacific/Pago_Pago", "2026-12-15", now);

    let east = city(
        &place("Pacific/Kiritimati", Role::Clock("Pacific/Kiritimati".into())),
        &kiritimati,
        now,
        &Told::Off,
    );
    let west = city(
        &place("Pacific/Pago_Pago", Role::Clock("Pacific/Pago_Pago".into())),
        &pago_pago,
        now,
        &Told::Off,
    );

    assert_eq!(dates(&east)[0], "2026-12-16");
    assert_eq!(dates(&west)[0], "2026-12-15");
    assert_eq!(east["offset"], 14 * 3600);
    assert_eq!(west["offset"], -11 * 3600);
}

#[test]
fn a_clock_half_an_hour_off_starts_its_hours_on_its_own_half_hour() {
    let now = at("2026-12-15T09:47:00Z");
    let kolkata = read("Asia/Kolkata", "2026-12-15", now);

    let city = city(&place("Asia/Kolkata", Role::Home), &kolkata, now, &Told::Off);

    assert_eq!(city["days"][0]["hours"][0]["at"], at("2026-12-15T09:30:00Z"));
}

#[test]
fn an_old_reading_now_gives_way_to_the_forecasts_hour() {
    let read_at = at("2026-12-15T09:47:00Z");
    let forecast = read("Europe/Berlin", "2026-12-15", read_at);
    let later = read_at + 3 * 3_600_000;

    let city = city(&place("Europe/Berlin", Role::Home), &forecast, later, &Told::Off);

    // The hour starting 12:00 UTC is the run's 13th, from Berlin's midnight at 23:00 UTC.
    assert_eq!(city["temperature"], 13.0);
    assert_eq!(city["weather"], "rain");
}

#[test]
fn a_day_past_the_air_qualitys_five_has_no_air() {
    let now = at("2026-12-15T09:47:00Z");
    let mut berlin = forecast::forecasts(testing::BERLIN, 1).expect("reads");
    forecast::air(testing::AIR_BERLIN, &mut berlin).expect("reads");

    let city = city(&place("Europe/Berlin", Role::Home), &berlin[0], now, &Told::Off);

    let air: Vec<&Value> = city["days"]
        .as_array()
        .expect("days")
        .iter()
        .map(|day| &day["readings"]["air"])
        .collect();
    // The fixture's first two days are the service's blank, all 0, so they have none either.
    assert!(air[..2].iter().all(|air| air.is_null()), "{air:?}");
    assert!(air[2..5].iter().all(|air| air.is_number()), "{air:?}");
    assert!(air[5..].iter().all(|air| air.is_null()), "{air:?}");
}

#[test]
fn the_state_holds_home_and_the_cities_with_a_reading_and_its_age() {
    let read_at = at("2026-12-15T09:47:00Z");
    let home = place("Europe/Berlin", Role::Home);
    let tokyo = Place {
        point: Point {
            latitude: 3.0,
            longitude: 4.0,
        },
        ..place("Asia/Tokyo", Role::Clock("Asia/Tokyo".into()))
    };
    let wanted = Wanted {
        places: vec![home.clone(), tokyo],
        lookups: Vec::new(),
        home_name: "Berlin".into(),
    };
    let reading = Reading {
        read_at,
        entries: vec![Entry {
            latitude: 1.0,
            longitude: 2.0,
            forecast: read("Europe/Berlin", "2026-12-15", read_at),
        }],
    };
    let inputs = Inputs {
        on: true,
        bar: true,
        units: UNITS,
        wanted: &wanted,
        reading: Some(&reading),
        failed: false,
        warnings: &Watcher::default(),
    };

    let fresh = state(&inputs, read_at + 60_000);
    let aged = state(&inputs, read_at + 3 * 3_600_000);

    assert_eq!(fresh["home"]["name"], "Berlin");
    assert_eq!(fresh["cities"], json!([]));
    assert_eq!(fresh["reading"], "current");
    assert_eq!(fresh["readAt"], read_at);
    assert_eq!(fresh["source"]["weather"], "Open-Meteo");
    assert_eq!(fresh["source"]["air"], "CAMS");
    assert_eq!(fresh["source"]["site"], "https://open-meteo.com");
    assert_eq!(fresh["source"]["warnings"]["name"], "MeteoAlarm");
    assert_eq!(fresh["source"]["warnings"]["site"], "https://meteoalarm.org");
    assert!(
        fresh["source"]["warnings"]["disclaimer"]
            .as_str()
            .is_some_and(|said| said.starts_with("Time delays between this website"))
    );
    assert_eq!(fresh["units"], json!({ "temperature": "c", "wind": "km/h" }));
    assert_eq!(aged["reading"], "aged");
}

#[test]
fn a_home_never_read_is_null_until_a_fetch_fails_and_then_lost_by_name() {
    let wanted = Wanted {
        places: vec![place("Europe/Berlin", Role::Home)],
        lookups: Vec::new(),
        home_name: "Berlin".into(),
    };
    let mut inputs = Inputs {
        on: true,
        bar: true,
        units: UNITS,
        wanted: &wanted,
        reading: None,
        failed: false,
        warnings: &Watcher::default(),
    };
    let now = at("2026-12-15T09:47:00Z");

    let waiting = state(&inputs, now);
    inputs.failed = true;
    let failed = state(&inputs, now);

    assert_eq!(waiting["home"], Value::Null);
    assert_eq!(waiting["readAt"], 0);
    assert_eq!(failed["home"]["name"], "Berlin");
    assert_eq!(failed["reading"], "lost");
}
