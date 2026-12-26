//! What the shell is told: the weather's state, in the shape
//! `config/quickshell/services/Weather.qml` holds and `docs/CONTRACTS.md`, "The weather",
//! describes. Plain data in plain units (°C, m/s, km, mm/h, cm/h), worked out from the last reading
//! as of a moment, so the same reading moves on with the clock: the hours start at the one now, the
//! days at the place's today, and the reading ages from current to aged to lost.
//!
//! # Owns
//!
//! - The state's JSON ([`state`]) and a city's ([`city`]), and a reading's age ([`Age`]).
//!
//! # Not here
//!
//! - The forecast itself: [`crate::forecast`]. Putting it into words: the shell
//!   (`config/quickshell/modules/clock/words.js`).

use jiff::Timestamp;
use jiff::Zoned;
use jiff::civil::Date;
use jiff::tz::Offset;
use jiff::tz::TimeZone;
use serde_json::Value;
use serde_json::json;

use crate::cache::Reading;
use crate::forecast::Air;
use crate::forecast::Forecast;
use crate::forecast::Hour;
use crate::places::Place;
use crate::places::Role;
use crate::places::Wanted;
use crate::units::Units;
use crate::warnings;
use crate::warnings::Told;
use crate::warnings::sources;
use crate::warnings::watch::Watcher;
use crate::wmo;
use crate::wmo::Hail;

/// Where the forecast comes from, as it writes its name.
pub const SOURCE: &str = "Open-Meteo";
/// Where Open-Meteo's air quality comes from, which its licence asks to credit beside it.
pub const AIR_SOURCE: &str = "CAMS";
/// The forecast's site, which its licence asks to link beside its data.
pub const SOURCE_SITE: &str = "https://open-meteo.com";

/// A reading is current while it is younger than this: 2 hours, in ms.
pub const CURRENT_FOR: i64 = 2 * HOUR;
/// A reading is aged up to this old, and lost after: a day, in ms.
pub const AGED_FOR: i64 = 24 * HOUR;

/// How many hours a day's row shows.
const HOURS: usize = 12;
/// The hour another day's row starts at.
const DAY_STARTS: i8 = 8;
/// The reading now stands for the hour after it; past that the forecast's hour stands in.
const NOW_HOLDS: i64 = HOUR;

const HOUR: i64 = 3_600_000;

/// How fresh a reading is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    /// Under [`CURRENT_FOR`] old.
    Current,
    /// Up to [`AGED_FOR`] old: the card shows it dimmed, with its age.
    Aged,
    /// Older: too old to show, the card says No connection.
    Lost,
}

impl Age {
    /// The age of a reading read at `read_at`, as of `now`, both ms since the epoch.
    pub fn of(read_at: i64, now: i64) -> Self {
        let age = now - read_at;
        if age < CURRENT_FOR {
            Age::Current
        } else if age <= AGED_FOR {
            Age::Aged
        } else {
            Age::Lost
        }
    }

    /// The name in the shell's contract.
    pub fn name(self) -> &'static str {
        match self {
            Age::Current => "current",
            Age::Aged => "aged",
            Age::Lost => "lost",
        }
    }

    /// When a reading read at `read_at` next changes age, after `now`; none once lost.
    pub fn next_change(read_at: i64, now: i64) -> Option<i64> {
        [read_at + CURRENT_FOR, read_at + AGED_FOR + 1]
            .into_iter()
            .find(|&at| at > now)
    }
}

/// What the state is worked out from.
#[derive(Debug)]
pub struct Inputs<'a> {
    /// Whether the weather is on, and in the bar.
    pub on: bool,
    pub bar: bool,
    pub units: Units,
    pub wanted: &'a Wanted,
    pub reading: Option<&'a Reading>,
    /// Whether the last fetch failed, so a place with no reading has none to wait for.
    pub failed: bool,
    /// The official warnings read so far.
    pub warnings: &'a Watcher,
}

/// The weather's state as of `now`, ms since the epoch.
pub fn state(inputs: &Inputs<'_>, now: i64) -> Value {
    let reading = inputs.reading;
    let read = |place: &Place| reading.and_then(|reading| reading.at(place.point));
    let home_forecast = inputs
        .wanted
        .home()
        .and_then(|place| read(place).map(|forecast| (place, forecast)));
    let age = match (home_forecast, reading) {
        (Some(_), Some(reading)) => Age::of(reading.read_at, now),
        _ if inputs.failed => Age::Lost,
        (None, Some(reading)) => Age::of(reading.read_at, now),
        (_, None) => Age::Current,
    };
    let home = match home_forecast {
        Some((place, forecast)) => city(place, forecast, now, &inputs.warnings.told(place, now)),
        None if inputs.failed && !inputs.wanted.home_name.is_empty() => json!({
            "name": inputs.wanted.home_name,
            "zone": inputs
                .wanted
                .home()
                .map(|place| place.zone.as_str())
                .or_else(|| inputs.wanted.lookups.iter().find(|lookup| lookup.home).map(|lookup| lookup.zone.as_str()))
                .unwrap_or_default(),
        }),
        None => Value::Null,
    };
    let cities: Vec<Value> = inputs
        .wanted
        .places
        .iter()
        .filter(|place| matches!(place.role, Role::Clock(_)))
        .filter_map(|place| read(place).map(|forecast| city(place, forecast, now, &inputs.warnings.told(place, now))))
        .collect();
    json!({
        "on": inputs.on,
        "bar": inputs.bar,
        "units": { "temperature": inputs.units.temperature.name(), "wind": inputs.units.wind.name() },
        "home": home,
        "cities": cities,
        "reading": age.name(),
        "readAt": reading.map_or(0, |reading| reading.read_at),
        "source": {
            "weather": SOURCE,
            "air": AIR_SOURCE,
            "site": SOURCE_SITE,
            "warnings": {
                "name": warnings::METEOALARM,
                "site": sources::METEOALARM_SITE,
                "disclaimer": warnings::DISCLAIMER,
            },
        },
    })
}

/// `place`'s city as the shell holds it, from its `forecast`, as of `now`, with what its weather
/// says of its warnings, `told`.
pub fn city(place: &Place, forecast: &Forecast, now: i64, told: &Told) -> Value {
    let zone = TimeZone::get(&place.zone)
        .or_else(|_| TimeZone::get(&forecast.zone))
        .unwrap_or_else(|_| TimeZone::fixed(Offset::from_seconds(forecast.offset).unwrap_or(Offset::UTC)));
    let here = Timestamp::from_millisecond(now)
        .unwrap_or_default()
        .to_zoned(zone.clone());
    let today = here.date();
    let this_hour = hour_start(&here);
    let current = Current::of(forecast, now);
    let days: Vec<Value> = forecast
        .days
        .iter()
        .filter_map(|day| Some((day, day.date.parse::<Date>().ok()?)))
        .filter(|(_, date)| *date >= today)
        .map(|(day, date)| {
            let of_day: Vec<&Hour> = forecast
                .hours
                .iter()
                .filter(|hour| local(hour.at, &zone).date() == date)
                .collect();
            let (hours, readings): (Vec<&Hour>, Value) = if date == today {
                let hours = forecast
                    .hours
                    .iter()
                    .filter(|hour| hour.at >= this_hour)
                    .take(HOURS)
                    .collect();
                (hours, current.readings())
            } else {
                let hours = of_day
                    .iter()
                    .copied()
                    .filter(|hour| local(hour.at, &zone).hour() >= DAY_STARTS)
                    .take(HOURS)
                    .collect();
                (hours, day_readings(day, &of_day, &forecast.air, date, &zone))
            };
            json!({
                "date": day.date,
                "weather": sky(day.code),
                "high": day.high,
                "low": day.low,
                "readings": readings,
                "sunrise": day.sunrise,
                "sunset": day.sunset,
                "hours": hours.iter().map(|hour| json!({
                    "at": hour.at,
                    "weather": sky(hour.code),
                    "temperature": hour.temperature,
                    "rain": hour.chance,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "name": place.name,
        "zone": place.zone,
        "offset": here.offset().seconds(),
        "weather": sky(current.code),
        "temperature": current.temperature,
        "feels": current.feels,
        "readings": current.readings(),
        "warning": told.warning().map_or(Value::Null, warnings::Warning::json),
        "warnings": told.name(),
        "warningsFrom": match told {
            Told::Off | Told::NoSource => "",
            _ => sources::of_zone(&place.zone).map_or("", sources::Source::name),
        },
        "country": place.country,
        "days": days,
    })
}

/// The weather now at a place: the reading now while it is fresh, else the forecast's hour.
struct Current {
    code: Option<u8>,
    temperature: Option<f64>,
    feels: Option<f64>,
    wind: Option<f64>,
    wind_from: Option<f64>,
    visibility: Option<f64>,
    uv: Option<f64>,
    humidity: Option<f64>,
    air: Option<f64>,
    rain: Option<f64>,
    snow: Option<f64>,
}

impl Current {
    fn of(forecast: &Forecast, now: i64) -> Self {
        let hour = forecast
            .hours
            .iter()
            .rev()
            .find(|hour| hour.at <= now && now - hour.at < HOUR)
            .cloned()
            .unwrap_or_default();
        let air = forecast
            .air
            .iter()
            .rev()
            .find(|air| air.at <= now && now - air.at < HOUR)
            .and_then(|air| air.index);
        let reading = &forecast.now;
        if (0..NOW_HOLDS).contains(&(now - reading.at)) {
            Current {
                code: reading.code.or(hour.code),
                temperature: reading.temperature.or(hour.temperature),
                feels: reading.feels.or(hour.feels),
                wind: reading.wind.or(hour.wind),
                wind_from: reading.wind_from.or(hour.wind_from),
                visibility: reading.visibility.or(hour.visibility),
                uv: hour.uv,
                humidity: reading.humidity.or(hour.humidity),
                air: reading.air.or(air),
                rain: reading.rain.or(hour.rain),
                snow: reading.snow.or(hour.snow),
            }
        } else {
            Current {
                code: hour.code,
                temperature: hour.temperature,
                feels: hour.feels,
                wind: hour.wind,
                wind_from: hour.wind_from,
                visibility: hour.visibility,
                uv: hour.uv,
                humidity: hour.humidity,
                air,
                rain: hour.rain,
                snow: hour.snow,
            }
        }
    }

    fn readings(&self) -> Value {
        readings(&Readings {
            wind: self.wind,
            wind_from: self.wind_from,
            visibility: self.visibility,
            uv: self.uv,
            humidity: self.humidity,
            air: self.air,
            feels: self.feels,
            rain: self.rain,
            snow: self.snow,
            hail: hail(self.code),
        })
    }
}

/// The readings of a day or of now, before they are JSON.
struct Readings {
    wind: Option<f64>,
    wind_from: Option<f64>,
    /// m.
    visibility: Option<f64>,
    uv: Option<f64>,
    humidity: Option<f64>,
    air: Option<f64>,
    feels: Option<f64>,
    rain: Option<f64>,
    snow: Option<f64>,
    hail: Hail,
}

fn readings(of: &Readings) -> Value {
    json!({
        "wind": of.wind,
        "windFrom": of.wind_from,
        "visibility": of.visibility.map(|metres| metres / 1000.0),
        "uv": of.uv,
        "humidity": of.humidity,
        "air": of.air,
        "feels": of.feels,
        "rain": of.rain,
        "snow": of.snow,
        "hail": of.hail.name(),
    })
}

/// A later day's readings: its own strongest wind, highest UV and felt temperature, its hours'
/// mean humidity and visibility, their heaviest rain and snow, and its worst air. The air quality
/// is read five days ahead, so a later day has none: `null`.
fn day_readings(day: &crate::forecast::Day, hours: &[&Hour], air: &[Air], date: Date, zone: &TimeZone) -> Value {
    let mean = |of: fn(&Hour) -> Option<f64>| {
        let values: Vec<f64> = hours.iter().filter_map(|hour| of(hour)).collect();
        (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
    };
    let most = |of: fn(&Hour) -> Option<f64>| hours.iter().filter_map(|hour| of(hour)).reduce(f64::max);
    let worst_air = air
        .iter()
        .filter(|air| local(air.at, zone).date() == date)
        .filter_map(|air| air.index)
        .reduce(f64::max);
    readings(&Readings {
        wind: day.wind,
        wind_from: day.wind_from,
        visibility: mean(|hour| hour.visibility),
        uv: day.uv,
        humidity: mean(|hour| hour.humidity),
        air: worst_air,
        feels: day.feels,
        rain: most(|hour| hour.rain),
        snow: most(|hour| hour.snow),
        hail: hail(day.code),
    })
}

fn sky(code: Option<u8>) -> &'static str {
    code.map_or(wmo::Sky::Clear, |code| wmo::weather(code).0).name()
}

fn hail(code: Option<u8>) -> Hail {
    code.map_or(Hail::None, |code| wmo::weather(code).1)
}

fn local(at: i64, zone: &TimeZone) -> Zoned {
    Timestamp::from_millisecond(at)
        .unwrap_or_default()
        .to_zoned(zone.clone())
}

/// The instant the hour `here` is in began, on its own clock: half past on a clock half an hour
/// off UTC's.
fn hour_start(here: &Zoned) -> i64 {
    let minutes = i64::from(here.minute()) * 60_000 + i64::from(here.second()) * 1000;
    here.timestamp().as_millisecond() - minutes - i64::from(here.millisecond())
}

#[cfg(test)]
mod tests;
