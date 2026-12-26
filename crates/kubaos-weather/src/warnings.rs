//! The official weather warnings in a city's weather: MeteoAlarm's for the countries its members
//! serve, the US National Weather Service's for the United States, and none elsewhere
//! ([`sources`]).
//!
//! ```text
//! the card shows a city's weather ─{"op":"watch"}─▶ Watcher ─Job─▶ MeteoAlarm's hub ─▶ the areas
//!                                                     ▲            (once, then weekly)   ▼
//!                                                     │       its country's feed ─▶ its CAP documents
//!                                                     └─ Outcome ◀── or the NWS's alerts at its point
//! ```
//!
//! Nothing is read while no card shows a city's weather. While one does, its warnings are read
//! every [`watch::EVERY`], so a warning shown is at most that behind its source, as MeteoAlarm's
//! terms ask (on average under five minutes, never over ten); one that couldn't be read again for
//! [`watch::STALE`] isn't shown, and the card says the warnings can't be reached.
//!
//! # Owns
//!
//! - [`Warning`], the one a city shows, and [`Told`], what its weather says of its warnings.
//!
//! # Not here
//!
//! - The words around them: `config/quickshell/modules/clock/words.js`. The setting:
//!   `kubaos_clock::settings::Settings::warnings`.

use serde_json::Value;
use serde_json::json;

pub mod areas;
pub mod matching;
pub mod meteoalarm;
pub mod nws;
pub mod sources;
pub mod watch;

/// The terms' disclaimer, which MeteoAlarm asks every redistributor to publish, word for word.
///
/// <https://meteoalarm.org/en/live/page/terms-and-conditions>, section 5.
pub const DISCLAIMER: &str = "Time delays between this website and the www.meteoalarm.org website are possible. For \
                              the most up-to-date awareness information as published by the participating National \
                              Meteorological and Hydrological Services, please refer to www.meteoalarm.org.";
/// MeteoAlarm's name, as its terms ask it written when a source spans more than one country, and
/// as the card credits it.
pub const METEOALARM: &str = "MeteoAlarm";

/// The warning a city's weather shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Warning {
    /// What it warns of, in the person's language when the warning carries it.
    pub event: String,
    /// What to expect, in the same language; for the National Weather Service's, the WHAT of its
    /// description ([`nws::words`]).
    pub description: String,
    /// The national service or the office that issued it (`IMGW`, `NWS Seattle WA`).
    pub service: String,
    /// MeteoAlarm's level, 1 to 4; none for the National Weather Service's.
    pub level: Option<u8>,
    /// When it was issued and when it ends, ms since the epoch.
    pub sent: i64,
    pub ends: i64,
}

impl Warning {
    /// As the shell's contract writes it.
    pub fn json(&self) -> Value {
        json!({
            "event": self.event,
            "description": self.description,
            "service": self.service,
            "level": self.level,
            "sent": self.sent,
            "ends": self.ends,
        })
    }
}

/// What a city's weather says of its warnings.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    /// The warnings are off: nothing is said.
    Off,
    /// Its country has no source the card reads, or its warnings can't be matched to the city.
    NoSource,
    /// Not read yet, or read too long ago: nothing is said until they are.
    Checking,
    /// The last read failed and nothing fresh is kept.
    Unreachable,
    /// Read within [`watch::STALE`]: the warning in force, or none.
    Read(Option<Warning>),
}

impl Told {
    /// The name the shell's contract gives it.
    pub fn name(&self) -> &'static str {
        match self {
            Told::Off => "off",
            Told::NoSource => "none",
            Told::Checking => "checking",
            Told::Unreachable => "unreachable",
            Told::Read(_) => "read",
        }
    }

    /// The warning shown, if any.
    pub fn warning(&self) -> Option<&Warning> {
        match self {
            Told::Read(warning) => warning.as_ref(),
            _ => None,
        }
    }
}
