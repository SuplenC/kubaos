//! The units the shell writes the weather in: the clock settings' `temperature` and `wind_speed`,
//! or, on Auto, the ones the locale's region writes them in.
//!
//! # Owns
//!
//! - [`Units`] and Auto's choice by region ([`Units::for_region`]).
//!
//! # Not here
//!
//! - The settings: `kubaos_clock::settings`. Converting and writing a value: the shell
//!   (`config/quickshell/modules/clock/words.js`).

use kubaos_clock::settings;
use kubaos_clock::settings::Settings;
use kubaos_clock::settings::Temperature;
use kubaos_clock::settings::WindSpeed;

/// The regions that write temperatures in °F: the United States and the few that follow it.
const FAHRENHEIT: &[&str] = &["us", "lr", "mm", "bs", "bz", "ky", "pw", "fm", "mh"];
/// The regions whose forecasts give wind in mph.
const MPH: &[&str] = &["us", "gb", "lr", "mm"];
/// The regions whose forecasts give wind in m/s: the Nordic countries' and Russia's.
const METRES_PER_SECOND: &[&str] = &["no", "se", "fi", "dk", "is", "ru"];

/// The units the weather is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Units {
    pub temperature: Temperature,
    pub wind: WindSpeed,
}

impl Units {
    /// The units `settings` pick, Auto's by the locale's region.
    pub fn of(settings: &Settings) -> Self {
        let auto = Self::for_region(settings::locale_region().as_deref());
        Units {
            temperature: settings.temperature.unwrap_or(auto.temperature),
            wind: settings.wind_speed.unwrap_or(auto.wind),
        }
    }

    /// Auto's units for the region `region`, a lowercase country code: °C and km/h where nothing
    /// says otherwise.
    pub fn for_region(region: Option<&str>) -> Self {
        let region = region.unwrap_or_default();
        let temperature = if FAHRENHEIT.contains(&region) {
            Temperature::Fahrenheit
        } else {
            Temperature::Celsius
        };
        let wind = if MPH.contains(&region) {
            WindSpeed::MilesPerHour
        } else if METRES_PER_SECOND.contains(&region) {
            WindSpeed::MetresPerSecond
        } else {
            WindSpeed::KilometresPerHour
        };
        Units { temperature, wind }
    }
}
