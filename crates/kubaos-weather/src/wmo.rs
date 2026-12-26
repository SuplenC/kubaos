//! The WMO weather codes (WMO 4677, `ww`, 0 to 99) sorted into the shell's nine weathers, and the
//! hail a code carries. Open-Meteo sends a subset of them; the rest are sorted by their group in
//! the table, so a code the service starts sending still draws a sky.
//!
//! <https://open-meteo.com/en/docs#weather_variable_documentation>
//!
//! # Owns
//!
//! - [`Sky`], [`Hail`] and the table from a code to them.
//!
//! # Not here
//!
//! - What a weather looks like and is called: the shell
//!   (`config/quickshell/modules/clock/words.js`).

/// One of the nine weathers the shell draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Fair,
    Partly,
    Overcast,
    Fog,
    Rain,
    Thunderstorm,
    Snow,
    Hail,
}

impl Sky {
    /// The name in the shell's contract.
    pub fn name(self) -> &'static str {
        match self {
            Sky::Clear => "clear",
            Sky::Fair => "fair",
            Sky::Partly => "partly",
            Sky::Overcast => "overcast",
            Sky::Fog => "fog",
            Sky::Rain => "rain",
            Sky::Thunderstorm => "thunderstorm",
            Sky::Snow => "snow",
            Sky::Hail => "hail",
        }
    }
}

/// How hard it hails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hail {
    None,
    Slight,
    Heavy,
}

impl Hail {
    /// The name in the shell's contract.
    pub fn name(self) -> &'static str {
        match self {
            Hail::None => "none",
            Hail::Slight => "slight",
            Hail::Heavy => "heavy",
        }
    }
}

/// The weather and the hail of WMO code `code`; a code past 99 is the clear sky.
pub fn weather(code: u8) -> (Sky, Hail) {
    let sky = match code {
        0 | 100..=u8::MAX => Sky::Clear,
        1 => Sky::Fair,
        2 => Sky::Partly,
        // Clouds forming or dissolving, precipitation in sight but not here, and squalls.
        3 | 14..=16 | 18 => Sky::Overcast,
        // Haze, smoke, dust, mist, fog, and dust or sand storms.
        4..=12 | 28 | 30..=35 | 40..=49 => Sky::Fog,
        // Lightning, thunder, funnel clouds, and a thunderstorm now or in the hour before.
        13 | 17 | 19 | 29 | 95 | 97 | 98 => Sky::Thunderstorm,
        // Drizzle, rain, freezing rain and rain showers, now or in the hour before.
        20 | 21 | 24 | 25 | 50..=67 | 80..=82 | 91 | 92 => Sky::Rain,
        // Snow, sleet, blowing snow, snow grains, ice pellets and snow showers.
        22 | 23 | 26 | 36..=39 | 68..=79 | 83..=86 | 93 | 94 => Sky::Snow,
        // Hail and snow pellets, alone or in a thunderstorm.
        27 | 87..=90 | 96 | 99 => Sky::Hail,
    };
    let hail = match code {
        27 | 87 | 89 | 96 => Hail::Slight,
        88 | 90 | 99 => Hail::Heavy,
        _ => Hail::None,
    };
    (sky, hail)
}

#[cfg(test)]
mod tests;
