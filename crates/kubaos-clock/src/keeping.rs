//! The time-keeping things: timers, alarms and the stopwatch, and which of them, or of the
//! countdowns, is ringing. They live in `~/.local/state/kubaos/time-keeping.json`, so they outlive
//! the shell and the machine; the countdowns are the clock settings' ([`crate::settings`]).
//!
//! Every moment is a point in time (milliseconds since the epoch), never a count of ticks, so a
//! suspend or a clock change shifts nothing. The shell asks [`Keeping::tick`] at the next moment
//! one is due ([`Keeping::next_due`]): what came due within [`LATE`] rings from the moment it was
//! due; what came due longer ago, while the machine was off or asleep, is missed and says so, and
//! never rings as if it were now.
//!
//! ```text
//! timer:   running ─pause─▶ paused ─resume─▶ running ─ends─▶ ended (rang, or missed)
//!                                                              └─restart, +1 min─▶ running
//! alarm:   on (next) ─due─▶ ringing ─stop─▶ off (once) or on at its next day (repeating)
//!                                   └─snooze─▶ on at now + snooze
//! ```
//!
//! # Owns
//!
//! - The things, what each change does to them, what is due and what rings, and their file.
//!
//! # Not here
//!
//! - Reading what is typed: [`crate::reading`]. The countdowns and the snooze's length:
//!   [`crate::settings`]. The requests: [`crate::serve`]. Sound and notifications: the shell.

use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use jiff::SignedDuration;
use jiff::Zoned;
use jiff::civil::Date;
use jiff::civil::Time;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;

use crate::reading;
use crate::reading::Days;
use crate::reading::Reading;
use crate::reading::Repeat;

/// The file's name in KubaOS's state folder.
pub const FILE: &str = "time-keeping.json";

/// The most laps the stopwatch keeps.
pub const MOST_LAPS: usize = 20;

/// How late a ring may still sound, in milliseconds: a shell restarting or the machine waking a
/// moment after one was due still rings it; one due longer ago was missed.
pub const LATE: i64 = 60_000;

/// How long a ring's sound plays unanswered, in milliseconds; the ring itself stays until it is
/// answered.
pub const SOUND_CAP: i64 = 3 * 60_000;

/// The stopwatch's key; a timer's is `timer:ID`, an alarm's `alarm:ID`, a countdown's
/// `countdown:NAME`.
pub const STOPWATCH: &str = "stopwatch";

/// A timer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timer {
    pub id: u64,
    pub name: String,
    /// Its length, in milliseconds.
    pub total: i64,
    #[serde(flatten)]
    pub state: TimerState,
}

/// Where a timer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum TimerState {
    /// Running: when it rings.
    Running { ends: i64 },
    /// Paused: what is left.
    Paused { left: i64 },
    /// Ended: when it rang, and whether that was while the machine was off or asleep.
    Ended {
        rang: i64,
        #[serde(default)]
        missed: bool,
    },
}

/// An alarm.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alarm {
    pub id: u64,
    /// A name typed with it; without one, its time is its name.
    #[serde(default)]
    pub name: Option<String>,
    /// Its time, in minutes of the day.
    pub at: i32,
    /// The weekdays it repeats on, Sunday 0; none for once.
    #[serde(default)]
    pub days: Vec<u8>,
    /// The day it rings once, `2026-12-09`; `None` while it repeats.
    #[serde(default)]
    pub day: Option<String>,
    pub on: bool,
    /// When it next rings; `None` while off, or while it rings once and hasn't been answered.
    #[serde(default)]
    pub next: Option<i64>,
    /// Snoozed: when it rings again.
    #[serde(default)]
    pub snoozed: Option<i64>,
    /// When it last came due while the machine was off or asleep, until it rings again or changes.
    #[serde(default)]
    pub missed: Option<i64>,
}

/// The stopwatch.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stopwatch {
    /// Running: the moment it would read 0 at.
    pub from: Option<i64>,
    /// Stopped: its time, in milliseconds.
    pub elapsed: i64,
    /// Each lap's length in milliseconds, oldest first.
    pub laps: Vec<i64>,
}

impl Stopwatch {
    /// Its time at `now`.
    #[must_use]
    pub fn time(&self, now: i64) -> i64 {
        self.from.map_or(self.elapsed, |from| now - from)
    }
}

/// What rings: a thing's key, and the moment it came due.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ringing {
    pub key: String,
    pub since: i64,
}

/// A countdown's end, as the settings give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountdownEnd {
    pub name: String,
    pub end: i64,
}

/// What came due at a tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    pub key: String,
    /// The name it is shown by.
    pub title: String,
    /// When it came due.
    pub at: i64,
    /// It came due while the machine was off or asleep: it doesn't ring.
    pub missed: bool,
}

/// Why a change was refused.
#[derive(Debug, thiserror::Error)]
pub enum KeepError {
    #[error("nothing called {0:?} is running or set")]
    NoThing(String),
    #[error("a name can't be empty")]
    EmptyName,
    #[error("a countdown is made in the clock settings")]
    Countdown,
}

/// Why the file couldn't be read or written.
#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error("reading the time-keeping file")]
    Read(#[source] io::Error),
    #[error("parsing the time-keeping file")]
    Parse(#[source] serde_json::Error),
    #[error("writing the time-keeping file")]
    Write(#[source] io::Error),
}

/// The timers, the alarms, the stopwatch and what rings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keeping {
    next_id: u64,
    pub timers: Vec<Timer>,
    pub alarms: Vec<Alarm>,
    pub stopwatch: Stopwatch,
    pub ringing: Option<Ringing>,
    /// The countdowns that have come due, as `NAME@END`, so each rings once.
    rung: Vec<String>,
}

/// The file in KubaOS's state folder: `$XDG_STATE_HOME/kubaos`, or `~/.local/state/kubaos`.
pub fn path() -> Option<PathBuf> {
    let var = |name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let state = var("XDG_STATE_HOME").or_else(|| Some(var("HOME")?.join(".local/state")))?;
    Some(state.join("kubaos").join(FILE))
}

fn ms(now: &Zoned) -> i64 {
    now.timestamp().as_millisecond()
}

fn timer_key(id: u64) -> String {
    format!("timer:{id}")
}

fn alarm_key(id: u64) -> String {
    format!("alarm:{id}")
}

/// A countdown's key, by its name.
#[must_use]
pub fn countdown_key(name: &str) -> String {
    format!("countdown:{name}")
}

fn time_of(minutes: i32) -> Time {
    let minutes = minutes.rem_euclid(24 * 60);
    Time::new(
        i8::try_from(minutes / 60).unwrap_or_default(),
        i8::try_from(minutes % 60).unwrap_or_default(),
        0,
        0,
    )
    .unwrap_or_default()
}

fn minutes_of(time: Time) -> i32 {
    i32::from(time.hour()) * 60 + i32::from(time.minute())
}

/// The moment `time` comes on `date` where `now` is.
fn moment(date: Date, time: Time, now: &Zoned) -> Option<i64> {
    date.to_datetime(time)
        .to_zoned(now.time_zone().clone())
        .ok()
        .map(|zoned| zoned.timestamp().as_millisecond())
}

impl Alarm {
    /// Its time.
    #[must_use]
    pub fn time(&self) -> Time {
        time_of(self.at)
    }

    fn repeats(&self) -> Option<Days> {
        Days::new(&self.days)
    }

    fn once(&self) -> Option<Date> {
        self.day.as_deref().and_then(|day| day.parse().ok())
    }

    /// When it next rings after `after`: its snooze, its day once, or the first of its weekdays.
    fn next_after(&self, after: &Zoned) -> Option<i64> {
        if !self.on {
            return None;
        }
        if let Some(snoozed) = self.snoozed {
            return Some(snoozed);
        }
        if let Some(days) = self.repeats() {
            let first = reading::first_day(&days, self.time(), after)?;
            return moment(first, self.time(), after);
        }
        moment(self.once()?, self.time(), after)
    }

    /// The name it rings by: its own, or its time.
    fn title(&self) -> String {
        self.name
            .clone()
            .unwrap_or_else(|| self.time().strftime("%-H:%M").to_string())
    }
}

impl Keeping {
    /// Reads the file; a missing one is nothing kept.
    ///
    /// # Errors
    ///
    /// When the file exists but can't be read or parsed.
    pub fn load(path: &Path) -> Result<Self, FileError> {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map_err(FileError::Parse),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Keeping::default()),
            Err(err) => Err(FileError::Read(err)),
        }
    }

    /// Writes the file through a temporary file and a rename, so a watcher never reads half of it.
    ///
    /// # Errors
    ///
    /// When the folder or the file can't be written.
    pub fn save(&self, path: &Path) -> Result<(), FileError> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(FileError::Write)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(FileError::Parse)?;
        let tmp = path.with_extension("json.new");
        fs::write(&tmp, text).map_err(FileError::Write)?;
        fs::rename(&tmp, path).map_err(FileError::Write)
    }

    fn fresh_id(&mut self) -> u64 {
        self.next_id += 1;
        let taken = |id: u64| self.timers.iter().any(|t| t.id == id) || self.alarms.iter().any(|a| a.id == id);
        while taken(self.next_id) {
            self.next_id += 1;
        }
        self.next_id
    }

    /// Makes what `reading` read, as of `now`, and gives back its key.
    ///
    /// # Errors
    ///
    /// [`KeepError::Countdown`] for a countdown, which the settings hold.
    pub fn make(&mut self, reading: &Reading, now: &Zoned) -> Result<String, KeepError> {
        match reading {
            Reading::Timer { name, length } => Ok(self.start_timer(name.clone(), *length, now)),
            Reading::Alarm { name, at, repeat } => Ok(self.set_alarm(name.clone(), *at, repeat, now)),
            Reading::Stopwatch => {
                self.stopwatch = Stopwatch {
                    from: Some(ms(now)),
                    ..Stopwatch::default()
                };
                Ok(STOPWATCH.to_owned())
            }
            Reading::Countdown { .. } => Err(KeepError::Countdown),
        }
    }

    /// Starts a timer `length` long, named `10 min timer` without a name.
    pub fn start_timer(&mut self, name: Option<String>, length: SignedDuration, now: &Zoned) -> String {
        let id = self.fresh_id();
        let total = length.as_millis().try_into().unwrap_or(i64::MAX);
        self.timers.push(Timer {
            id,
            name: name.unwrap_or_else(|| reading::timer_name(length)),
            total,
            state: TimerState::Running { ends: ms(now) + total },
        });
        timer_key(id)
    }

    fn set_alarm(&mut self, name: Option<String>, at: Time, repeat: &Repeat, now: &Zoned) -> String {
        let id = self.fresh_id();
        let (days, day) = match repeat {
            Repeat::Days(days) => (days.numbers().to_vec(), None),
            Repeat::Once(day) => (Vec::new(), Some(day.to_string())),
        };
        let mut alarm = Alarm {
            id,
            name,
            at: minutes_of(at),
            days,
            day,
            on: true,
            next: None,
            snoozed: None,
            missed: None,
        };
        alarm.next = alarm.next_after(now);
        self.alarms.push(alarm);
        alarm_key(id)
    }

    fn timer(&mut self, key: &str) -> Result<&mut Timer, KeepError> {
        self.timers
            .iter_mut()
            .find(|timer| timer_key(timer.id) == key)
            .ok_or_else(|| KeepError::NoThing(key.to_owned()))
    }

    fn alarm(&mut self, key: &str) -> Result<&mut Alarm, KeepError> {
        self.alarms
            .iter_mut()
            .find(|alarm| alarm_key(alarm.id) == key)
            .ok_or_else(|| KeepError::NoThing(key.to_owned()))
    }

    /// Takes the ring off `key` if it is ringing, as answering it does.
    fn quiet(&mut self, key: &str) {
        if self.ringing.as_ref().is_some_and(|ringing| ringing.key == key) {
            self.ringing = None;
        }
    }

    /// Pauses a running timer or the stopwatch.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoThing`] when there is no such thing.
    pub fn pause(&mut self, key: &str, now: &Zoned) -> Result<(), KeepError> {
        let now = ms(now);
        if key == STOPWATCH {
            if let Some(from) = self.stopwatch.from.take() {
                self.stopwatch.elapsed = now - from;
            }
            return Ok(());
        }
        let timer = self.timer(key)?;
        if let TimerState::Running { ends } = timer.state {
            timer.state = TimerState::Paused {
                left: (ends - now).max(0),
            };
        }
        Ok(())
    }

    /// Runs a paused timer or the stopwatch on from where it stopped.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoThing`] when there is no such thing.
    pub fn resume(&mut self, key: &str, now: &Zoned) -> Result<(), KeepError> {
        let now = ms(now);
        if key == STOPWATCH {
            if self.stopwatch.from.is_none() {
                self.stopwatch.from = Some(now - self.stopwatch.elapsed);
            }
            return Ok(());
        }
        let timer = self.timer(key)?;
        if let TimerState::Paused { left } = timer.state {
            timer.state = TimerState::Running { ends: now + left };
        }
        Ok(())
    }

    /// Starts a timer again from its whole length, answering it if it rings.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoThing`] when there is no such timer.
    pub fn restart(&mut self, key: &str, now: &Zoned) -> Result<(), KeepError> {
        let now = ms(now);
        let timer = self.timer(key)?;
        timer.state = TimerState::Running {
            ends: now + timer.total,
        };
        self.quiet(key);
        Ok(())
    }

    /// Runs a timer `more` milliseconds from now, answering it if it rings: +1 min, +5 min.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoThing`] when there is no such timer.
    pub fn add(&mut self, key: &str, more: i64, now: &Zoned) -> Result<(), KeepError> {
        let now = ms(now);
        let timer = self.timer(key)?;
        timer.state = match timer.state {
            TimerState::Running { ends } => TimerState::Running { ends: ends + more },
            TimerState::Paused { left } => TimerState::Paused { left: left + more },
            TimerState::Ended { .. } => TimerState::Running { ends: now + more },
        };
        self.quiet(key);
        Ok(())
    }

    /// Ends a timer at once, without a ring; ends the stopwatch's run.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoThing`] when there is no such thing.
    pub fn end(&mut self, key: &str, now: &Zoned) -> Result<(), KeepError> {
        if key == STOPWATCH {
            return self.pause(key, now);
        }
        let now = ms(now);
        let timer = self.timer(key)?;
        if !matches!(timer.state, TimerState::Ended { .. }) {
            timer.state = TimerState::Ended {
                rang: now,
                missed: false,
            };
        }
        self.quiet(key);
        Ok(())
    }

    /// Takes a timer or an alarm away, or sets the stopwatch back to nothing.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoThing`] when there is no such thing.
    pub fn remove(&mut self, key: &str) -> Result<(), KeepError> {
        if key == STOPWATCH {
            self.stopwatch = Stopwatch::default();
            self.quiet(key);
            return Ok(());
        }
        let before = self.timers.len() + self.alarms.len();
        self.timers.retain(|timer| timer_key(timer.id) != key);
        self.alarms.retain(|alarm| alarm_key(alarm.id) != key);
        if self.timers.len() + self.alarms.len() == before {
            return Err(KeepError::NoThing(key.to_owned()));
        }
        self.quiet(key);
        Ok(())
    }

    /// Turns an alarm on or off. One that rang once comes on at the next time its time comes round.
    ///
    /// # Errors
    ///
    /// [`KeepError::NoThing`] when there is no such alarm.
    pub fn switch(&mut self, key: &str, on: bool, now: &Zoned) -> Result<(), KeepError> {
        let alarm = self.alarm(key)?;
        alarm.on = on;
        alarm.snoozed = None;
        alarm.missed = None;
        if on && alarm.repeats().is_none() {
            let passed = alarm
                .once()
                .and_then(|day| moment(day, alarm.time(), now))
                .is_none_or(|at| at <= ms(now));
            if passed {
                let today = now.date();
                let later = today.to_datetime(alarm.time()) > now.datetime();
                let day = if later {
                    today
                } else {
                    today.tomorrow().unwrap_or(today)
                };
                alarm.day = Some(day.to_string());
            }
        }
        alarm.next = alarm.next_after(now);
        self.quiet(key);
        Ok(())
    }

    /// Names a timer or an alarm; an alarm's name may be empty, which leaves its time its name.
    ///
    /// # Errors
    ///
    /// [`KeepError::EmptyName`] for an empty timer's name, [`KeepError::NoThing`] when there is
    /// no such thing.
    pub fn rename(&mut self, key: &str, name: &str) -> Result<(), KeepError> {
        let name = name.trim();
        if let Ok(alarm) = self.alarm(key) {
            alarm.name = (!name.is_empty()).then(|| name.to_owned());
            return Ok(());
        }
        if name.is_empty() {
            return Err(KeepError::EmptyName);
        }
        name.clone_into(&mut self.timer(key)?.name);
        Ok(())
    }

    /// Stops the running stopwatch, or runs it on from where it stopped.
    pub fn toggle_stopwatch(&mut self, now: &Zoned) {
        let at = ms(now);
        let watch = &mut self.stopwatch;
        match watch.from.take() {
            Some(from) => watch.elapsed = at - from,
            None => watch.from = Some(at - watch.elapsed),
        }
    }

    /// A lap of the running stopwatch, while fewer than [`MOST_LAPS`] are kept.
    pub fn lap(&mut self, now: &Zoned) {
        let watch = &mut self.stopwatch;
        if watch.from.is_none() || watch.laps.len() >= MOST_LAPS {
            return;
        }
        let done: i64 = watch.laps.iter().sum();
        watch.laps.push(watch.time(ms(now)) - done);
    }

    /// Answers what rings: a timer stays ended, an alarm that rings once turns off.
    pub fn stop(&mut self) {
        let Some(ringing) = self.ringing.take() else {
            return;
        };
        if let Some(alarm) = self.alarms.iter_mut().find(|alarm| alarm_key(alarm.id) == ringing.key) {
            alarm.snoozed = None;
            if alarm.repeats().is_none() {
                alarm.on = false;
                alarm.next = None;
            }
        }
    }

    /// Rings the ringing alarm again `minutes` from now; anything else ringing is stopped.
    pub fn snooze(&mut self, minutes: i64, now: &Zoned) {
        let Some(ringing) = self.ringing.clone() else {
            return;
        };
        let Some(alarm) = self.alarms.iter_mut().find(|alarm| alarm_key(alarm.id) == ringing.key) else {
            self.stop();
            return;
        };
        let again = ms(now) + minutes * 60_000;
        alarm.snoozed = Some(again);
        alarm.on = true;
        alarm.next = Some(again);
        self.ringing = None;
    }

    /// The next moment something is due: a timer's end, an alarm's next ring, a countdown's end
    /// that hasn't rung.
    #[must_use]
    pub fn next_due(&self, countdowns: &[CountdownEnd]) -> Option<i64> {
        let timers = self.timers.iter().filter_map(|timer| match timer.state {
            TimerState::Running { ends } => Some(ends),
            _ => None,
        });
        let alarms = self.alarms.iter().filter_map(|alarm| alarm.next);
        let ends = countdowns
            .iter()
            .filter(|countdown| !self.rung.contains(&rung_key(countdown)))
            .map(|countdown| countdown.end);
        timers.chain(alarms).chain(ends).min()
    }

    /// Everything due by `now`, oldest first: what came due within [`LATE`] rings, the newest
    /// taking over from one ringing already, which is stopped; what came due before then is
    /// missed and doesn't ring.
    pub fn tick(&mut self, now: &Zoned, countdowns: &[CountdownEnd]) -> Vec<Due> {
        let at_now = ms(now);
        let mut due = Vec::new();
        for timer in &mut self.timers {
            if let TimerState::Running { ends } = timer.state
                && ends <= at_now
            {
                let missed = at_now - ends > LATE;
                timer.state = TimerState::Ended { rang: ends, missed };
                due.push(Due {
                    key: timer_key(timer.id),
                    title: timer.name.clone(),
                    at: ends,
                    missed,
                });
            }
        }
        for alarm in &mut self.alarms {
            let Some(next) = alarm.next.filter(|&next| next <= at_now) else {
                continue;
            };
            let missed = at_now - next > LATE;
            alarm.snoozed = None;
            alarm.missed = missed.then_some(next);
            alarm.next = if alarm.repeats().is_some() {
                alarm.next_after(now)
            } else {
                if missed {
                    alarm.on = false;
                }
                None
            };
            due.push(Due {
                key: alarm_key(alarm.id),
                title: alarm.title(),
                at: next,
                missed,
            });
        }
        for countdown in countdowns {
            let key = rung_key(countdown);
            if countdown.end > at_now || self.rung.contains(&key) {
                continue;
            }
            self.rung.push(key);
            due.push(Due {
                key: countdown_key(&countdown.name),
                title: countdown.name.clone(),
                at: countdown.end,
                missed: at_now - countdown.end > LATE,
            });
        }
        // Only the countdowns there are stay remembered, so the file doesn't grow.
        self.rung
            .retain(|key| countdowns.iter().any(|countdown| rung_key(countdown) == *key));
        due.sort_by_key(|due| due.at);
        for ringing in due.iter().filter(|due| !due.missed) {
            if self.ringing.as_ref().is_some_and(|old| old.key != ringing.key) {
                self.stop();
            }
            self.ringing = Some(Ringing {
                key: ringing.key.clone(),
                since: ringing.at,
            });
        }
        due
    }

    /// The things as the shell reads them, with the countdowns from the settings.
    #[must_use]
    pub fn view(&self, countdowns: &[CountdownView]) -> Value {
        let mut things: Vec<Value> = Vec::new();
        for timer in &self.timers {
            let mut thing =
                json!({ "key": timer_key(timer.id), "kind": "timer", "name": timer.name, "total": timer.total });
            match timer.state {
                TimerState::Running { ends } => {
                    thing["state"] = json!("running");
                    thing["ends"] = json!(ends);
                }
                TimerState::Paused { left } => {
                    thing["state"] = json!("paused");
                    thing["left"] = json!(left);
                }
                TimerState::Ended { rang, missed } => {
                    thing["state"] = json!("ended");
                    thing["rang"] = json!(rang);
                    thing["missed"] = json!(missed);
                }
            }
            things.push(thing);
        }
        for alarm in &self.alarms {
            things.push(json!({
                "key": alarm_key(alarm.id),
                "kind": "alarm",
                "name": alarm.name.clone().unwrap_or_default(),
                "at": alarm.at,
                "days": alarm.days,
                "repeat": alarm.repeats().map(|days| days.words()).unwrap_or_default(),
                "day": alarm.day.clone().unwrap_or_default(),
                "on": alarm.on,
                "next": alarm.next,
                "snoozed": alarm.snoozed,
                "missed": alarm.missed,
            }));
        }
        for countdown in countdowns {
            things.push(json!({
                "key": countdown_key(&countdown.name),
                "kind": "countdown",
                "name": countdown.name,
                "end": countdown.end,
                "date": countdown.date,
                "timed": countdown.timed,
                "pinned": countdown.pinned,
            }));
        }
        let watch = &self.stopwatch;
        if watch.from.is_some() || watch.elapsed > 0 {
            things.push(json!({
                "key": STOPWATCH,
                "kind": "stopwatch",
                "running": watch.from.is_some(),
                "from": watch.from,
                "elapsed": watch.elapsed,
                "laps": watch.laps,
            }));
        }
        let ringing = self.ringing.as_ref().map(
            |ringing| json!({ "key": ringing.key, "since": ringing.since, "soundUntil": ringing.since + SOUND_CAP }),
        );
        json!({ "things": things, "ringing": ringing })
    }
}

/// A countdown as the shell shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountdownView {
    pub name: String,
    /// When it reaches zero.
    pub end: i64,
    /// Its day, `2027-01-30`.
    pub date: String,
    /// Whether it counts to a time of that day, not the whole day.
    pub timed: bool,
    /// Whether it is the one pinned to the bar.
    pub pinned: bool,
}

fn rung_key(countdown: &CountdownEnd) -> String {
    format!("{}@{}", countdown.name, countdown.end)
}

#[cfg(test)]
mod tests;
