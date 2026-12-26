//! The tests' stand-ins: the service's real answers kept as fixtures, answers made up for a zone
//! and a week the fixtures don't cover, and a fake [`Fetch`] that answers each service from them.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;
use serde_json::json;

use crate::fetch::Fetch;
use crate::fetch::FetchError;
use crate::fetch::Limits;

/// Berlin's forecast as the service answered it, 15 December 2026, 10:45 there.
pub const BERLIN: &[u8] = include_bytes!("../tests/fixtures/forecast-berlin.json");
/// Tokyo's and Sydney's, asked for in one request.
pub const TWO_CITIES: &[u8] = include_bytes!("../tests/fixtures/forecast-two-cities.json");
/// Berlin's air quality.
pub const AIR_BERLIN: &[u8] = include_bytes!("../tests/fixtures/air-berlin.json");
/// The city search for `ber`: Berlin in Germany, then two in the United States.
pub const GEOCODE_BER: &[u8] = include_bytes!("../tests/fixtures/geocode-ber.json");
/// The city search finding nothing.
pub const GEOCODE_NONE: &[u8] = include_bytes!("../tests/fixtures/geocode-none.json");
/// The service refusing a request.
pub const ERROR: &[u8] = include_bytes!("../tests/fixtures/error.json");
/// MeteoAlarm's feed for Poland, three of its warnings as it held them on 25 December 2026: fog
/// over Koszalin from 23:00 UTC, snow and ice in force until 13:00 UTC, and a wind warning over.
pub const FEED_POLAND: &[u8] = include_bytes!("../tests/fixtures/feed-poland-cut.atom");
/// The CAP document of the fog over Koszalin, in Polish and in English.
pub const CAP_POLAND: &[u8] = include_bytes!("../tests/fixtures/cap-poland.xml");
/// MeteoAlarm's feed for the United Kingdom, whose warnings carry polygons, the same day.
pub const FEED_UK: &[u8] = include_bytes!("../tests/fixtures/feed-united-kingdom.atom");
/// MeteoAlarm's feed for Latvia, one of its warnings on 26 December 2026: fog over Riga until
/// 07:00 UTC, given by a polygon alone, though Latvia's areas are in MeteoAlarm's file.
pub const FEED_LATVIA: &[u8] = include_bytes!("../tests/fixtures/feed-latvia-cut.atom");
/// MeteoAlarm's feed for the Netherlands the same day: one warning's area, Rottum, given twice, by
/// its `EMMA_ID` and by its polygon, wind until 00:48 UTC the next day.
pub const FEED_NETHERLANDS: &[u8] = include_bytes!("../tests/fixtures/feed-netherlands-cut.atom");
/// MeteoAlarm's feed for France the same day, one warning: avalanches over the Hautes-Pyrénées,
/// given by its NUTS code, with its `EMMA_ID` only in its link.
pub const FEED_FRANCE: &[u8] = include_bytes!("../tests/fixtures/feed-france-cut.atom");
/// MeteoAlarm's areas, cut down to Koszalin, the county round it, Warsaw and Berlin.
pub const AREAS: &[u8] = include_bytes!("../tests/fixtures/areas-cut.json");
/// MeteoAlarm's Redistribution Hub, as its content API served it on 26 December 2026.
pub const HUB: &[u8] = include_bytes!("../tests/fixtures/hub.json");
/// The National Weather Service's alerts at Seattle, 25 December 2026.
pub const NWS_SEATTLE: &[u8] = include_bytes!("../tests/fixtures/nws-seattle.json");
/// The National Weather Service refusing a request.
pub const NWS_REFUSAL: &[u8] = include_bytes!("../tests/fixtures/nws-refusal.json");

/// The instant of `text`, an RFC 3339 time.
pub fn at(text: &str) -> i64 {
    text.parse::<Timestamp>().expect("an RFC 3339 time").as_millisecond()
}

/// A week's forecast for a place in `zone`, as the service would answer it, from the local
/// midnight of `first` (`2026-03-26`) for seven days: its hours step an hour of real time each and
/// are written on the zone's clock, so a summer time change shows as it would. Each hour's
/// temperature is its place in the run, so a test can tell which one it got; the reading now is
/// at `now` and 20 °C.
pub fn week(zone: &str, first: &str, now: i64) -> Value {
    let tz = TimeZone::get(zone).expect("a zone the system knows");
    let start = first
        .parse::<jiff::civil::Date>()
        .expect("a date")
        .to_zoned(tz.clone())
        .expect("its midnight")
        .timestamp()
        .as_millisecond();
    let local = |ms: i64| {
        Timestamp::from_millisecond(ms)
            .expect("an instant")
            .to_zoned(tz.clone())
            .strftime("%Y-%m-%dT%H:%M")
            .to_string()
    };
    let hours: Vec<i64> = (0..7 * 24).map(|i| start + i * 3_600_000).collect();
    let mut dates: Vec<String> = Vec::new();
    for &hour in &hours {
        let date = local(hour)[..10].to_owned();
        if !dates.contains(&date) {
            dates.push(date);
        }
    }
    dates.truncate(7);
    let n = hours.len();
    let days = dates.len();
    let offset = Timestamp::from_millisecond(now)
        .expect("an instant")
        .to_zoned(tz.clone())
        .offset()
        .seconds();
    json!({
        "latitude": 0.0,
        "longitude": 0.0,
        "utc_offset_seconds": offset,
        "timezone": zone,
        "current": {
            "time": local(now - now.rem_euclid(900_000)),
            "interval": 900,
            "temperature_2m": 20.0,
            "apparent_temperature": 18.0,
            "relative_humidity_2m": 50,
            "weather_code": 2,
            "wind_speed_10m": 3.0,
            "wind_direction_10m": 90,
            "rain": 0.25,
            "showers": 0.0,
            "snowfall": 0.0,
            "visibility": 24000.0,
            "is_day": 1
        },
        "hourly": {
            "time": hours.iter().map(|&hour| local(hour)).collect::<Vec<_>>(),
            "temperature_2m": (0..n).map(|i| i as f64).collect::<Vec<_>>(),
            "weather_code": vec![61; n],
            "precipitation_probability": vec![40; n],
            "visibility": vec![10000.0; n],
            "relative_humidity_2m": vec![80; n],
            "uv_index": vec![1.0; n],
            "rain": vec![0.5; n],
            "showers": vec![0.0; n],
            "snowfall": vec![0.0; n],
            "wind_speed_10m": vec![4.0; n],
            "wind_direction_10m": vec![180; n],
            "apparent_temperature": (0..n).map(|i| i as f64 - 2.0).collect::<Vec<_>>()
        },
        "daily": {
            "time": dates,
            "weather_code": vec![3; days],
            "temperature_2m_max": vec![12.0; days],
            "temperature_2m_min": vec![4.0; days],
            "sunrise": dates.iter().map(|date| format!("{date}T06:30")).collect::<Vec<_>>(),
            "sunset": dates.iter().map(|date| format!("{date}T18:45")).collect::<Vec<_>>(),
            "uv_index_max": vec![3.0; days],
            "wind_speed_10m_max": vec![9.0; days],
            "wind_direction_10m_dominant": vec![200; days],
            "precipitation_sum": vec![1.0; days],
            "precipitation_probability_max": vec![60; days],
            "apparent_temperature_max": vec![10.0; days]
        }
    })
}

/// A fake [`Fetch`]: each service answers with the body given for it, by the start of its URL,
/// or the error; every URL asked is kept, in order.
#[derive(Debug, Default)]
pub struct FakeFetch {
    answers: Mutex<BTreeMap<&'static str, Result<Vec<u8>, ()>>>,
    hooks: Mutex<BTreeMap<&'static str, Hook>>,
    pub asked: Mutex<Vec<String>>,
}

/// What runs when a service is asked, before it answers.
#[derive(Clone)]
struct Hook(Arc<dyn Fn() + Send + Sync>);

impl std::fmt::Debug for Hook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Hook")
    }
}

/// What `table` holds for the longest start `url` has, so one document can answer apart from its
/// feed's others.
fn longest<T: Clone>(table: &BTreeMap<&'static str, T>, url: &str) -> Option<T> {
    table
        .iter()
        .filter(|(start, _)| url.starts_with(**start))
        .max_by_key(|(start, _)| start.len())
        .map(|(_, found)| found.clone())
}

impl FakeFetch {
    /// Answers the service at `url` with `body`.
    pub fn answer(&self, url: &'static str, body: impl Into<Vec<u8>>) -> &Self {
        self.answers.lock().expect("answers").insert(url, Ok(body.into()));
        self
    }

    /// Answers the service at `url` as if there were no network.
    pub fn offline(&self, url: &'static str) -> &Self {
        self.answers.lock().expect("answers").insert(url, Err(()));
        self
    }

    /// Runs `hook` each time the service at `url` is asked, before it answers: to pass time or to
    /// hold the answer back.
    pub fn on_ask(&self, url: &'static str, hook: impl Fn() + Send + Sync + 'static) -> &Self {
        self.hooks.lock().expect("hooks").insert(url, Hook(Arc::new(hook)));
        self
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().expect("asked").clone()
    }
}

impl Fetch for FakeFetch {
    fn get_within(&self, url: &str, _limits: Limits) -> Result<Vec<u8>, FetchError> {
        self.asked.lock().expect("asked").push(url.to_owned());
        let hook = longest(&self.hooks.lock().expect("hooks"), url);
        if let Some(Hook(hook)) = hook {
            hook();
        }
        let answer = longest(&self.answers.lock().expect("answers"), url);
        match answer {
            Some(Ok(body)) => Ok(body),
            Some(Err(())) | None => Err(FetchError::Curl {
                code: 6,
                said: "Could not resolve host".to_owned(),
            }),
        }
    }
}
