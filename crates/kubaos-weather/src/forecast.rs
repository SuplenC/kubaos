//! A place's forecast as Open-Meteo answers it, read into instants: the reading now, the hours and
//! the days of the week ahead, and the air quality by the hour. This is what the cache keeps, so a
//! login shows the last reading at once and the shell's words can be worked out again at any time.
//!
//! The service writes its times on the place's own clock (`timezone=auto`), with the offset it had
//! when asked (`utc_offset_seconds`). A time is read through the place's zone from the system's
//! database, so an hour after a summer time change within the week lands where it is; a zone the
//! database lacks falls back to that one offset.
//!
//! One place is answered with an object and several with an array of them, in the order asked; a
//! value the service has none for is `null`.
//!
//! # Owns
//!
//! - [`Forecast`] and its parts, and reading the forecast's and the air quality's answers
//!   ([`forecasts`], [`air`]) and the service's refusal ([`ApiError`]).
//!
//! # Not here
//!
//! - Asking for them: [`crate::fetch`]. What the shell is told of them: [`crate::present`].

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;
use jiff::tz::TimeZone;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

/// The forecast's query, past the coordinates: the place's own clock, wind in m/s, a week, and the
/// variables the shell reads.
pub const FORECAST_QUERY: &str = "timezone=auto&wind_speed_unit=ms&forecast_days=7\
&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,wind_direction_10m,\
rain,showers,snowfall,visibility,is_day\
&hourly=temperature_2m,weather_code,precipitation_probability,visibility,relative_humidity_2m,uv_index,rain,\
showers,snowfall,wind_speed_10m,wind_direction_10m,apparent_temperature\
&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,wind_speed_10m_max,\
wind_direction_10m_dominant,precipitation_sum,precipitation_probability_max,apparent_temperature_max";

/// The air quality's query, past the coordinates: the US index now and by the hour, which the
/// service has for five days.
pub const AIR_QUERY: &str = "timezone=auto&current=european_aqi,us_aqi&hourly=european_aqi,us_aqi&forecast_days=5";

const HOUR_MS: i64 = 3_600_000;

/// A place's forecast, every time an instant in ms since the epoch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Forecast {
    /// The IANA zone the service reckoned the place's clock in.
    pub zone: String,
    /// The place's offset from UTC when it was read, in seconds.
    pub offset: i32,
    pub now: Now,
    pub hours: Vec<Hour>,
    pub days: Vec<Day>,
    /// The US air quality index by the hour, empty until the air quality is read.
    #[serde(default)]
    pub air: Vec<Air>,
}

/// The reading now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Now {
    pub at: i64,
    pub code: Option<u8>,
    /// °C.
    pub temperature: Option<f64>,
    /// °C.
    pub feels: Option<f64>,
    /// %.
    pub humidity: Option<f64>,
    /// m/s.
    pub wind: Option<f64>,
    /// Degrees, where the wind blows from, 0 north.
    pub wind_from: Option<f64>,
    /// m.
    pub visibility: Option<f64>,
    /// Rain and showers, mm/h.
    pub rain: Option<f64>,
    /// Snowfall, cm/h.
    pub snow: Option<f64>,
    /// The US air quality index.
    pub air: Option<f64>,
}

/// One hour of the forecast, in the same units as [`Now`]; `rain` and `snow` are the hour's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hour {
    pub at: i64,
    pub code: Option<u8>,
    pub temperature: Option<f64>,
    pub feels: Option<f64>,
    /// The chance of rain, %.
    pub chance: Option<f64>,
    pub humidity: Option<f64>,
    pub uv: Option<f64>,
    pub wind: Option<f64>,
    pub wind_from: Option<f64>,
    pub visibility: Option<f64>,
    pub rain: Option<f64>,
    pub snow: Option<f64>,
}

/// One day of the forecast, on the place's own calendar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Day {
    /// `YYYY-MM-DD`.
    pub date: String,
    pub code: Option<u8>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    /// Minutes after the place's midnight; none where the sun doesn't rise or set that day.
    pub sunrise: Option<i32>,
    pub sunset: Option<i32>,
    pub uv: Option<f64>,
    /// The day's strongest wind, m/s, and where the wind blew from most.
    pub wind: Option<f64>,
    pub wind_from: Option<f64>,
    /// The day's highest felt temperature, °C.
    pub feels: Option<f64>,
}

/// The air quality of one hour.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Air {
    pub at: i64,
    /// The US index.
    pub index: Option<f64>,
}

/// What the service said instead of a forecast.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// It refused the request, in its own words.
    #[error("Open-Meteo refused: {0}")]
    Refused(String),
    #[error("Open-Meteo's answer isn't JSON")]
    Json(#[source] serde_json::Error),
    #[error("Open-Meteo's answer isn't in the shape asked for")]
    Shape(#[source] serde_json::Error),
    /// It answered for another number of places than were asked for.
    #[error("Open-Meteo answered for {got} places, not {asked}")]
    Count { asked: usize, got: usize },
}

/// The answer for one place, as the service writes it.
#[derive(Deserialize)]
struct ForecastAnswer {
    timezone: String,
    utc_offset_seconds: i32,
    current: CurrentAnswer,
    hourly: HourlyAnswer,
    daily: DailyAnswer,
}

#[derive(Deserialize)]
struct CurrentAnswer {
    time: String,
    /// The seconds the precipitation's sums span.
    interval: Option<f64>,
    temperature_2m: Option<f64>,
    apparent_temperature: Option<f64>,
    relative_humidity_2m: Option<f64>,
    weather_code: Option<f64>,
    wind_speed_10m: Option<f64>,
    wind_direction_10m: Option<f64>,
    rain: Option<f64>,
    showers: Option<f64>,
    snowfall: Option<f64>,
    visibility: Option<f64>,
}

#[derive(Deserialize)]
struct HourlyAnswer {
    time: Vec<String>,
    temperature_2m: Vec<Option<f64>>,
    weather_code: Vec<Option<f64>>,
    precipitation_probability: Vec<Option<f64>>,
    visibility: Vec<Option<f64>>,
    relative_humidity_2m: Vec<Option<f64>>,
    uv_index: Vec<Option<f64>>,
    rain: Vec<Option<f64>>,
    showers: Vec<Option<f64>>,
    snowfall: Vec<Option<f64>>,
    wind_speed_10m: Vec<Option<f64>>,
    wind_direction_10m: Vec<Option<f64>>,
    apparent_temperature: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct DailyAnswer {
    time: Vec<String>,
    weather_code: Vec<Option<f64>>,
    temperature_2m_max: Vec<Option<f64>>,
    temperature_2m_min: Vec<Option<f64>>,
    sunrise: Vec<Option<String>>,
    sunset: Vec<Option<String>>,
    uv_index_max: Vec<Option<f64>>,
    wind_speed_10m_max: Vec<Option<f64>>,
    wind_direction_10m_dominant: Vec<Option<f64>>,
    apparent_temperature_max: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct AirAnswer {
    timezone: String,
    utc_offset_seconds: i32,
    current: Option<AirNow>,
    hourly: AirHourly,
}

#[derive(Deserialize)]
struct AirNow {
    us_aqi: Option<f64>,
}

#[derive(Deserialize)]
struct AirHourly {
    time: Vec<String>,
    us_aqi: Vec<Option<f64>>,
}

/// The forecasts in `body`, one a place in the order asked; `asked` is how many were.
///
/// # Errors
///
/// [`ApiError`] when the service refused, or the answer doesn't read or holds another count.
pub fn forecasts(body: &[u8], asked: usize) -> Result<Vec<Forecast>, ApiError> {
    answers::<ForecastAnswer>(body, asked).map(|answers| answers.into_iter().map(read_forecast).collect())
}

/// The air quality in `body` put into `forecasts`, one a place in the same order.
///
/// # Errors
///
/// [`ApiError`] when the service refused, or the answer doesn't read or holds another count.
pub fn air(body: &[u8], forecasts: &mut [Forecast]) -> Result<(), ApiError> {
    let answers = answers::<AirAnswer>(body, forecasts.len())?;
    for (forecast, answer) in forecasts.iter_mut().zip(answers) {
        let clock = Clock::new(&answer.timezone, answer.utc_offset_seconds);
        let times = clock.instants(&answer.hourly.time);
        forecast.air = times
            .into_iter()
            .zip(answer.hourly.us_aqi)
            .map(|(at, index)| Air {
                at,
                index: measured(index),
            })
            .collect();
        forecast.now.air = measured(answer.current.and_then(|now| now.us_aqi));
    }
    Ok(())
}

/// An air quality index the service measured, none for a 0: no air anywhere is that clean, and the
/// service answers 0 for every hour of a region whose model run is missing (Europe's, with its
/// particles at 0.0 too), so a 0 is its blank, not good air.
fn measured(index: Option<f64>) -> Option<f64> {
    index.filter(|&index| index > 0.0)
}

/// The answers in `body`: an object for one place, an array for several, or the refusal.
fn answers<T: serde::de::DeserializeOwned>(body: &[u8], asked: usize) -> Result<Vec<T>, ApiError> {
    let value: Value = serde_json::from_slice(body).map_err(ApiError::Json)?;
    if let Some(reason) = refusal(&value) {
        return Err(ApiError::Refused(reason));
    }
    let values = match value {
        Value::Array(values) => values,
        one => vec![one],
    };
    if values.len() != asked {
        return Err(ApiError::Count {
            asked,
            got: values.len(),
        });
    }
    values
        .into_iter()
        .map(|value| serde_json::from_value(value).map_err(ApiError::Shape))
        .collect()
}

/// The service's reason, when `value` is its refusal: `{"error": true, "reason": "…"}`.
pub fn refusal(value: &Value) -> Option<String> {
    (value.get("error").and_then(Value::as_bool) == Some(true)).then(|| {
        value
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("no reason given")
            .to_owned()
    })
}

fn read_forecast(answer: ForecastAnswer) -> Forecast {
    let clock = Clock::new(&answer.timezone, answer.utc_offset_seconds);
    let current = answer.current;
    // The precipitation now is summed over `interval` seconds, a quarter of an hour.
    let per_hour = 3600.0 / current.interval.filter(|&seconds| seconds > 0.0).unwrap_or(3600.0);
    let rain = sum(current.rain, current.showers).map(|mm| mm * per_hour);
    let now = Now {
        at: clock.instant(&current.time).unwrap_or_default(),
        code: code(current.weather_code),
        temperature: current.temperature_2m,
        feels: current.apparent_temperature,
        humidity: current.relative_humidity_2m,
        wind: current.wind_speed_10m,
        wind_from: current.wind_direction_10m,
        visibility: current.visibility,
        rain,
        snow: current.snowfall.map(|cm| cm * per_hour),
        air: None,
    };
    let hourly = answer.hourly;
    let at = |values: &[Option<f64>], index: usize| values.get(index).copied().flatten();
    let hours = clock
        .instants(&hourly.time)
        .into_iter()
        .enumerate()
        .map(|(i, at_ms)| Hour {
            at: at_ms,
            code: code(at(&hourly.weather_code, i)),
            temperature: at(&hourly.temperature_2m, i),
            feels: at(&hourly.apparent_temperature, i),
            chance: at(&hourly.precipitation_probability, i),
            humidity: at(&hourly.relative_humidity_2m, i),
            uv: at(&hourly.uv_index, i),
            wind: at(&hourly.wind_speed_10m, i),
            wind_from: at(&hourly.wind_direction_10m, i),
            visibility: at(&hourly.visibility, i),
            rain: sum(at(&hourly.rain, i), at(&hourly.showers, i)),
            snow: at(&hourly.snowfall, i),
        })
        .collect();
    let daily = answer.daily;
    let text = |values: &[Option<String>], index: usize| values.get(index).cloned().flatten();
    let days = daily
        .time
        .iter()
        .enumerate()
        .map(|(i, date)| Day {
            date: date.clone(),
            code: code(at(&daily.weather_code, i)),
            high: at(&daily.temperature_2m_max, i),
            low: at(&daily.temperature_2m_min, i),
            sunrise: text(&daily.sunrise, i).and_then(|time| minutes(&time, date)),
            sunset: text(&daily.sunset, i).and_then(|time| minutes(&time, date)),
            uv: at(&daily.uv_index_max, i),
            wind: at(&daily.wind_speed_10m_max, i),
            wind_from: at(&daily.wind_direction_10m_dominant, i),
            feels: at(&daily.apparent_temperature_max, i),
        })
        .collect();
    Forecast {
        zone: answer.timezone,
        offset: answer.utc_offset_seconds,
        now,
        hours,
        days,
        air: Vec::new(),
    }
}

/// Two amounts that fall together, rain and showers: what there is of them.
fn sum(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(0.0) + b.unwrap_or(0.0)),
    }
}

/// A weather code, which JSON carries as a number.
fn code(value: Option<f64>) -> Option<u8> {
    value.filter(|code| (0.0..=255.0).contains(code)).map(|code| code as u8)
}

/// The minutes after midnight on `date` of the local time `time`, `2026-12-15T08:10`; a time on
/// another day, as a polar day's sunset can be, is none.
fn minutes(time: &str, date: &str) -> Option<i32> {
    let time: DateTime = time.parse().ok()?;
    (time.date().to_string() == date).then(|| i32::from(time.hour()) * 60 + i32::from(time.minute()))
}

/// A place's clock, which turns its local times into instants.
struct Clock {
    zone: TimeZone,
}

impl Clock {
    /// The clock of the zone `name`, else of the fixed `offset` the service gave with it.
    fn new(name: &str, offset: i32) -> Self {
        let zone = TimeZone::get(name)
            .unwrap_or_else(|_| TimeZone::fixed(Offset::from_seconds(offset).unwrap_or(Offset::UTC)));
        Clock { zone }
    }

    /// The instant of the local time `text`, `2026-12-15T10:45`; a time summer time skips counts
    /// as the one after the gap, and one it repeats as the first.
    fn instant(&self, text: &str) -> Option<i64> {
        let time: DateTime = text.parse().ok()?;
        let zoned = self.zone.to_ambiguous_zoned(time).compatible().ok()?;
        Some(zoned.timestamp().as_millisecond())
    }

    /// The instants of a run of hours, each at least an hour after the one before: an hour that
    /// summer time's end repeats reads as the hour after, so no two hours share an instant.
    fn instants(&self, times: &[String]) -> Vec<i64> {
        let mut out: Vec<i64> = Vec::with_capacity(times.len());
        for text in times {
            let last = out.last().copied();
            let at = match (self.instant(text), last) {
                (Some(at), Some(last)) if at <= last => last + HOUR_MS,
                (Some(at), _) => at,
                (None, Some(last)) => last + HOUR_MS,
                (None, None) => Timestamp::UNIX_EPOCH.as_millisecond(),
            };
            out.push(at);
        }
        out
    }
}

#[cfg(test)]
mod tests;
