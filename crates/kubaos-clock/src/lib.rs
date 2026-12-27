//! KubaOS's date engine, offline: date search and maths, the month calendar with holidays, world
//! clocks and countdowns, and the timers, alarms and stopwatch it keeps. The clock popup reaches it
//! through `kubaos-clock serve`, a long-lived process speaking a line of JSON each way; the Command
//! menu's KubaOS Extension links it.
//!
//! ```text
//! bar clock ─click─▶ ClockPopup.qml ─{"op":"query",...}─▶ kubaos-clock serve ─▶ query, calendar
//!                         ▲                                       │
//!                         └──────────── {"id":1,"answer":...} ◀───┘
//! menu ─"days until christmas"─▶ kotodama-kubaos ─▶ query::evaluate ─▶ the answer row
//! ```
//!
//! # Owns
//!
//! - Reading queries ([`query`]) and what repeats ([`recurrence`]), the calendar's months and days
//!   ([`calendar`]), holidays ([`holidays`]), zone names ([`zones`]), and the settings in the user
//!   layer ([`settings`]).
//! - Reading the words that make a timer, an alarm, a countdown or the stopwatch ([`reading`]), and
//!   keeping them, what rings and what was missed, in the state folder ([`keeping`]).
//! - The popup's protocol ([`serve`]).
//!
//! # Not here
//!
//! - The popup itself: `config/quickshell/modules/clock/`; the time-keeping pill and its sheet:
//!   `config/quickshell/modules/timekeeping/`. The menu's answers and Items:
//!   `crates/kotodama-kubaos/src/clock.rs`, `time_keeping.rs` and `config/kotodama/kubaos.toml`.

pub mod calendar;
pub mod holidays;
pub mod keeping;
mod parse;
pub mod query;
pub mod reading;
pub mod recurrence;
pub mod serve;
pub mod settings;
mod words;
pub mod zones;

pub use self::parse::alarm;
pub use self::parse::duration;
pub use self::query::Answer;
pub use self::query::Context;
pub use self::query::evaluate;
