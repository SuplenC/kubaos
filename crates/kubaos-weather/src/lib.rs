//! KubaOS's weather, from Open-Meteo: home's city and each extra clock's, read into the shell's
//! weather service (`config/quickshell/services/Weather.qml`) by `kubaos-weather serve`, a
//! process as long-lived as the shell, and the city search behind the Command menu's "Home city…".
//!
//! ```text
//! Weather.qml ─{"op":"pace",...}─▶ kubaos-weather serve ─curl─▶ Open-Meteo (forecast, air, search)
//!      ▲                                  │      │   └─curl─▶ MeteoAlarm, the NWS (warnings)
//!      └──────────── the state ◀──────────┘      └─▶ ~/.cache/kubaos/weather/
//! menu "Home city…" ─▶ kotodama-kubaos ─▶ search::search ─curl─▶ Open-Meteo's city search
//! ```
//!
//! Only coordinates, and the words typed into the city search, leave the machine, and, while a card
//! shows a city's weather, the name of its country's warnings feed; with the weather off, or no
//! city to read, nothing does. The machine is never located: home is the city picked, or the time
//! zone's own.
//!
//! # Owns
//!
//! - Asking the services ([`fetch`]) and reading their answers ([`forecast`], [`search`]), the WMO
//!   codes ([`wmo`]), the places to read ([`places`]), the cache ([`cache`]), when to read
//!   ([`schedule`]), the units ([`units`]), the official warnings ([`warnings`]), the shell's state
//!   ([`present`]) and the shell's protocol ([`serve`]).
//!
//! # Not here
//!
//! - The settings, in the clock's file: `kubaos_clock::settings`. The card, the bar's clock and
//!   their words: `config/quickshell/modules/clock/`. The menu's Items:
//!   `crates/kotodama-kubaos/src/weather.rs` and `config/kotodama/kubaos.toml`.

pub mod cache;
pub mod fetch;
pub mod forecast;
pub mod places;
pub mod present;
pub mod schedule;
pub mod search;
pub mod serve;
pub mod units;
pub mod warnings;
pub mod wmo;

#[cfg(test)]
mod testing;
