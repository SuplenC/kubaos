//! Timers, alarms, countdowns and the stopwatch in the menu. A query that starts with `timer`,
//! `alarm`, `countdown` or `stopwatch` gets an answer in the top row, read by `kubaos-clock` as the
//! sheet's type box reads it (`Timer for 10 min`, rings at 14:42), which Enter makes. Each thing
//! the clock keeps is an Item of its own, titled by its name or an alarm's time, whose Actions
//! pause, resume, stop, turn on or off, pin or remove it; they run `kubaos-clock keep`, whose
//! change the shell's pill and sheet show as the file changes. The Items follow `time-keeping.json`
//! and the clock's settings, which `main.rs` watches.
//!
//! # Owns
//!
//! - Which Live queries get a reading, the answer as a result, and what Enter on it runs.
//! - The things' Items, their Actions, and what each runs.
//!
//! # Not here
//!
//! - Reading the words and keeping the things: `kubaos_clock` (`reading`, `keeping`, `serve`).
//! - "Timers and alarms", which opens the sheet, and the snooze's length: registry actions in
//!   `config/kotodama/kubaos.toml`.
//! - Watching the file: `main.rs`.

use std::path::PathBuf;
use std::time::Duration;

use jiff::Timestamp;
use jiff::Zoned;
use jiff::tz::TimeZone;
use kotodama_extension::Chain;
use kotodama_protocol::Action;
use kotodama_protocol::ActionRole;
use kotodama_protocol::Fraction;
use kotodama_protocol::Item;
use kotodama_protocol::ItemKind;
use kotodama_protocol::LiveResult;
use kotodama_protocol::NamespacedKind;
use kubaos_clock::reading::Reading;
use kubaos_clock::reading::Style;
use kubaos_clock::serve;
use kubaos_clock::serve::Server;
use serde_json::Value;

use crate::run::Runner;
use crate::toggles::Ran;

/// The Item kind of a reading in the top row.
pub const KIND: &str = "kubaos.time-make";
/// The Item kind of a thing the clock keeps.
pub const THING_KIND: &str = "kubaos.time-thing";
/// A reading's one Action: makes what it read.
pub const MAKE: &str = "make";

/// A thing's Actions, named as `kubaos-clock keep` names what it does.
pub const PAUSE: &str = "pause";
pub const RESUME: &str = "resume";
pub const END: &str = "end";
pub const RESTART: &str = "restart";
pub const ON: &str = "on";
pub const OFF: &str = "off";
pub const PIN: &str = "pin";
pub const UNPIN: &str = "unpin";
pub const TOGGLE: &str = "toggle";
pub const LAP: &str = "lap";
pub const RESET: &str = "reset";
pub const REMOVE: &str = "remove";

/// The words a query starts with for a reading.
const LEADS: [&str; 4] = ["timer", "alarm", "countdown", "stopwatch"];
/// A thing's Item is this and its key, `time:timer:3`.
const PREFIX: &str = "time:";
const KEYWORDS: [&str; 4] = ["timer", "alarm", "countdown", "stopwatch"];

/// What reads the queries: the clock's engine, with its settings and things.
#[derive(Debug)]
pub struct Readings {
    server: Server,
}

impl Readings {
    /// Readings with the clock settings in `dir` and the things in `keeping`.
    #[must_use]
    pub fn new(dir: Option<PathBuf>, keeping: Option<PathBuf>) -> Self {
        Readings {
            server: Server::new(dir).keeping_at(keeping),
        }
    }

    /// The reading of the Live query `query` as of `now`, if it starts with a kind of thing and
    /// reads.
    pub fn live(&mut self, query: &str, now: &Zoned) -> Option<LiveResult> {
        let query = query.trim();
        let lead = query.split_whitespace().next()?.to_lowercase();
        if !LEADS.contains(&lead.as_str()) {
            return None;
        }
        self.server.refresh();
        let (reading, _) = self.server.read(query, now)?;
        Some(live_result(query, &reading, now, self.server.style()))
    }

    /// Makes what the query `id` reads.
    ///
    /// # Errors
    ///
    /// When the Action is unknown or `kubaos-clock` can't start; the message is what the user
    /// reads.
    pub fn run(&self, action: &str, id: &str, runner: &impl Runner) -> Result<(), String> {
        if action != MAKE {
            return Err(format!("a reading has no Action `{action}`"));
        }
        launch(runner, &["make", id])
    }
}

fn live_result(query: &str, reading: &Reading, now: &Zoned, style: Style) -> LiveResult {
    let (title, line, _) = reading.answer(now, style);
    let does = match serve::kind(reading) {
        "timer" | "stopwatch" => "Start",
        "alarm" => "Set",
        _ => "Add",
    };
    LiveResult {
        item: Item {
            id: query.to_owned(),
            kind: ItemKind::Namespaced(kind(KIND)),
            identity: None,
            title,
            subtitle: Some(line),
            icon: Some(icon(serve::kind(reading)).to_owned()),
            names: Vec::new(),
            keywords: Vec::new(),
            hidden: false,
            app_only: false,
            weak_keywords: Vec::new(),
            yields: false,
            actions: vec![Action::new(MAKE, does)],
        },
        score: Fraction::new(1.0).expect("1 is a fraction"),
        answer: true,
    }
}

/// The things the clock keeps, as Items.
#[derive(Clone, Debug, Default)]
pub struct Things {
    items: Vec<Item>,
}

impl Things {
    /// The things in their file and the countdowns in the clock's settings, as of now.
    pub fn read() -> Self {
        let server = Server::new(kubaos_clock::settings::dir()).keeping_at(kubaos_clock::keeping::path());
        let now = Zoned::now();
        Things::from_state(&server.keeping_state(&now), &now, server.style())
    }

    /// The Items of `state`, `serve`'s `keeping` as of `now`, its words in `style`.
    #[must_use]
    pub fn from_state(state: &Value, now: &Zoned, style: Style) -> Self {
        let items = state["things"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|thing| item(thing, now, style))
            .collect();
        Things { items }
    }

    /// The Items, in the order the clock keeps them.
    #[must_use]
    pub fn items(&self) -> Vec<Item> {
        self.items.clone()
    }

    /// Runs `action` on the thing Item `id`.
    ///
    /// # Errors
    ///
    /// When there's no such thing or Action, or `kubaos-clock` can't start.
    pub fn run(&self, id: &str, action: &str, runner: &impl Runner) -> Result<Ran, String> {
        let item = self
            .items
            .iter()
            .find(|item| item.id == id)
            .ok_or_else(|| format!("`{id}` is no longer kept"))?;
        if !item.actions.iter().any(|each| each.id == action) {
            return Err(format!("`{id}` has no Action `{action}`"));
        }
        let key = id.strip_prefix(PREFIX).unwrap_or(id);
        launch(runner, &["keep", action, key])?;
        Ok(Ran::Close)
    }
}

/// A thing's Item: its title, the line under it, and the Actions its state takes.
fn item(thing: &Value, now: &Zoned, style: Style) -> Option<Item> {
    let key = thing["key"].as_str()?;
    let kind_of = thing["kind"].as_str()?;
    let name = thing["name"].as_str().unwrap_or_default();
    let clock = |field: &str| at(&thing[field], now.time_zone()).map(|at| style.time(at.time()));
    let remove = Action::new(REMOVE, "Remove")
        .keywords(["delete"])
        .role(ActionRole::Destructive);
    let (title, subtitle, actions) = match kind_of {
        "timer" => {
            let state = thing["state"].as_str()?;
            let (line, mut actions) = match state {
                "running" => (
                    format!("Rings at {}", clock("ends")?),
                    vec![Action::new(PAUSE, "Pause"), Action::new(END, "Stop")],
                ),
                "paused" => (
                    "Paused".to_owned(),
                    vec![Action::new(RESUME, "Resume"), Action::new(END, "Stop")],
                ),
                _ => (
                    format!("Rang at {}", clock("rang")?),
                    vec![Action::new(RESTART, "Restart")],
                ),
            };
            actions.push(remove);
            (name.to_owned(), line, actions)
        }
        "alarm" => {
            let minutes = thing["at"].as_i64()?;
            let time = jiff::civil::Time::new(i8::try_from(minutes / 60).ok()?, i8::try_from(minutes % 60).ok()?, 0, 0)
                .ok()?;
            let repeat = thing["repeat"].as_str().unwrap_or_default();
            let on = thing["on"].as_bool().unwrap_or_default();
            let when = if !on {
                "Off".to_owned()
            } else if repeat.is_empty() {
                clock("next").map_or_else(String::new, |next| format!("Rings at {next}"))
            } else {
                repeat.to_owned()
            };
            let line = if name.is_empty() {
                when
            } else {
                format!("{name} · {when}")
            };
            let switch = if on {
                Action::new(OFF, "Turn off")
            } else {
                Action::new(ON, "Turn on")
            };
            (format!("Alarm at {}", style.time(time)), line, vec![switch, remove])
        }
        "countdown" => {
            let date = thing["date"].as_str()?.parse().ok()?;
            let pinned = thing["pinned"].as_bool().unwrap_or_default();
            let pin = if pinned {
                Action::new(UNPIN, "Unpin from the bar")
            } else {
                Action::new(PIN, "Pin to the bar")
            };
            (
                name.to_owned(),
                format!("Countdown to {}", style.date(date)),
                vec![pin, remove],
            )
        }
        "stopwatch" => {
            let running = thing["running"].as_bool().unwrap_or_default();
            if !running && thing["elapsed"].as_i64().unwrap_or_default() == 0 {
                return None;
            }
            let actions = if running {
                vec![Action::new(TOGGLE, "Pause"), Action::new(LAP, "Lap")]
            } else {
                vec![Action::new(TOGGLE, "Resume"), Action::new(RESET, "Reset")]
            };
            let line = if running { "Running" } else { "Stopped" };
            ("Stopwatch".to_owned(), line.to_owned(), actions)
        }
        _ => return None,
    };
    Some(Item {
        id: format!("{PREFIX}{key}"),
        kind: ItemKind::Namespaced(kind(THING_KIND)),
        identity: None,
        title,
        subtitle: Some(subtitle),
        icon: Some(icon(kind_of).to_owned()),
        names: Vec::new(),
        keywords: KEYWORDS.map(str::to_owned).to_vec(),
        hidden: false,
        app_only: false,
        weak_keywords: Vec::new(),
        yields: false,
        actions,
    })
}

/// A moment in milliseconds since the epoch, where the machine is.
fn at(ms: &Value, zone: &TimeZone) -> Option<Zoned> {
    Some(Timestamp::from_millisecond(ms.as_i64()?).ok()?.to_zoned(zone.clone()))
}

/// The symbol of a kind of thing, a freedesktop icon name as the menu's Items take.
fn icon(kind_of: &str) -> &'static str {
    match kind_of {
        "countdown" => "x-office-calendar",
        _ => "alarm-symbolic",
    }
}

fn kind(name: &str) -> NamespacedKind {
    NamespacedKind::new(name).expect("the time-keeping kinds are valid")
}

/// Runs `kubaos-clock WORDS…`, a notification saying why when it refuses.
fn launch(runner: &impl Runner, words: &[&str]) -> Result<(), String> {
    let argv: Vec<String> = [
        "sh",
        "-c",
        r#"out=$(kubaos-clock "$@" 2>&1) || notify-send -a Clock -u critical Clock "$out""#,
        "sh",
    ]
    .into_iter()
    .chain(words.iter().copied())
    .map(str::to_owned)
    .collect();
    runner
        .launch(&argv, Duration::ZERO)
        .map_err(|err| Chain(&err).to_string())
}

#[cfg(test)]
mod tests;
