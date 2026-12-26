//! `kubaos-weather serve`: the shell's weather, for as long as the shell runs. It reads the clock's
//! settings and the cache, tells the shell the state at once, reads the weather when the
//! [`Schedule`] says, and tells the shell again whenever what it would show changes: a new reading,
//! a setting, the hour, or the reading's age. A fetch runs on a thread of its own, so the shell's
//! lines are answered while it waits on the network.
//!
//! ```text
//! {"op":"pace","pace":"watched"|"quiet"|"paused"}   how often to read; the shell starts it
//! {"op":"online"}                                   the network came back
//! {"op":"reload"}                                   the clock settings changed
//! {"op":"watch","whose":"home"|ZONE|""}             a card shows home's or a clock's weather, or none
//! {"op":"state"}                                    the state, again
//! ```
//!
//! The official warnings of the city watched are read on a thread of their own too, while it is
//! watched and no longer ([`crate::warnings::watch`]).
//!
//! Every line out is the whole state (`docs/CONTRACTS.md`, "The weather"). A line that doesn't
//! read is answered with `{"error": …}`.
//!
//! # Owns
//!
//! - [`Server`], what it holds between lines, [`Job`], one fetch, and the loop ([`run`]).
//!
//! # Not here
//!
//! - When to fetch: [`crate::schedule`]. What a fetch asks: [`crate::fetch`], [`crate::search`].
//!   What the state says: [`crate::present`].

use std::io;
use std::io::BufRead;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::RecvTimeoutError;
use std::thread;
use std::time::Duration;
use std::time::SystemTime;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use kubaos_clock::settings;
use kubaos_clock::settings::Settings;
use kubaos_clock::zones::Zones;
use serde_json::Value;
use serde_json::json;

use crate::cache;
use crate::cache::Entry;
use crate::cache::Reading;
use crate::fetch;
use crate::fetch::Fetch;
use crate::fetch::Point;
use crate::forecast;
use crate::places;
use crate::places::Lookup;
use crate::places::Lookups;
use crate::places::Wanted;
use crate::present;
use crate::present::Age;
use crate::present::Inputs;
use crate::schedule::Pace;
use crate::schedule::Schedule;
use crate::search;
use crate::search::Found;
use crate::units::Units;
use crate::warnings::watch;
use crate::warnings::watch::Target;
use crate::warnings::watch::Watcher;

/// The longest the loop sleeps: a suspend stops the clock its waits run on, so a wait set before
/// it would run long after.
const LONGEST_WAIT: i64 = 5 * 60_000;
/// The rows of hours move on each half hour: a clock half an hour off UTC's turns its hour then.
const HALF_HOUR: i64 = 30 * 60_000;

/// What a fetch reads: the places' points known so far, and the zones whose city it looks up first.
#[derive(Clone, Debug)]
pub struct Job {
    generation: u64,
    points: Vec<Point>,
    lookups: Vec<Lookup>,
}

/// What a fetch came back with.
#[derive(Debug)]
pub struct Outcome {
    generation: u64,
    /// The zones looked up, and what each found.
    found: Vec<(String, Option<Found>)>,
    /// The forecasts by point, or why there are none.
    forecasts: Result<Vec<Entry>, String>,
    /// Why a lookup failed, when one did: the places it owes are tried again.
    unfound: Option<String>,
}

impl Outcome {
    /// Why the fetch brought no reading, or not every place's; none when it read them all.
    pub fn problem(&self) -> Option<String> {
        self.forecasts.as_ref().err().or(self.unfound.as_ref()).cloned()
    }
}

impl Job {
    /// Looks up the zones' cities, then asks the forecast and the air quality for every point in
    /// one request each. The first lookup that fails stops the rest, which are tried again with
    /// it, and the places known are read all the same; with none, the fetch failed. The air
    /// quality failing leaves the forecast without it.
    pub fn run(self, fetch: &dyn Fetch) -> Outcome {
        let mut points = self.points;
        let mut found = Vec::new();
        let mut unfound = None;
        for lookup in &self.lookups {
            match search::in_zone(fetch, &lookup.label, &lookup.zone) {
                Ok(city) => {
                    if let Some(city) = &city {
                        points.push(city.point());
                    }
                    found.push((lookup.zone.clone(), city));
                }
                Err(err) => {
                    unfound = Some(chain(&err));
                    break;
                }
            }
        }
        let forecasts = match (&unfound, points.is_empty()) {
            (Some(why), true) => Err(why.clone()),
            (None, true) => Ok(Vec::new()),
            (_, false) => read(fetch, &points),
        };
        Outcome {
            generation: self.generation,
            found,
            forecasts,
            unfound,
        }
    }
}

/// The forecasts for `points`, with their air quality where it could be read.
fn read(fetch: &dyn Fetch, points: &[Point]) -> Result<Vec<Entry>, String> {
    let failed = |err: &dyn std::error::Error| chain(err);
    let body = fetch.get(&fetch::forecast_url(points)).map_err(|err| failed(&err))?;
    let mut forecasts = forecast::forecasts(&body, points.len()).map_err(|err| failed(&err))?;
    if let Ok(body) = fetch.get(&fetch::air_url(points)) {
        let _ = forecast::air(&body, &mut forecasts);
    }
    Ok(points
        .iter()
        .zip(forecasts)
        .map(|(point, forecast)| Entry {
            latitude: point.latitude,
            longitude: point.longitude,
            forecast,
        })
        .collect())
}

/// An error and each of its sources, joined by `: `.
pub fn chain(err: &dyn std::error::Error) -> String {
    let mut text = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// The weather's state between the shell's lines.
#[derive(Debug)]
pub struct Server {
    /// The clock settings' file, if there is a home for it.
    settings_path: Option<PathBuf>,
    settings: Settings,
    /// When the settings file was last read changed.
    modified: Option<SystemTime>,
    zones: Zones,
    /// The system's time zone, whose city is home's while the settings pick none.
    system: Option<String>,
    /// The cache's folder, if there is a home for it.
    cache: Option<PathBuf>,
    lookups: Lookups,
    reading: Option<Reading>,
    wanted: Wanted,
    schedule: Schedule,
    /// The official warnings, and whose weather a card shows: `home`, a clock's zone, or empty.
    warnings: Watcher,
    watching: String,
    /// The state last sent, so an unchanged one isn't sent again.
    sent: Option<Value>,
}

impl Server {
    /// A server on the clock settings in `settings_dir` and the cache in `cache`, with the
    /// system's time zone `system`.
    #[must_use]
    pub fn new(settings_dir: Option<PathBuf>, cache: Option<PathBuf>, system: Option<String>) -> Self {
        let reading = cache.as_deref().and_then(cache::reading);
        let lookups = cache.as_deref().map(cache::lookups).unwrap_or_default();
        let mut server = Server {
            settings_path: settings_dir.map(|dir| dir.join(settings::FILE)),
            settings: Settings::default(),
            modified: None,
            zones: Zones::new(),
            system,
            cache,
            lookups,
            schedule: Schedule::new(reading.as_ref().map(|reading| reading.read_at)),
            reading,
            wanted: Wanted::default(),
            warnings: Watcher::default(),
            watching: String::new(),
            sent: None,
        };
        server.load_settings();
        server.wanted = server.wanted_now();
        let unread = server.wanted.places.iter().any(|place| {
            server
                .reading
                .as_ref()
                .is_none_or(|reading| reading.at(place.point).is_none())
        });
        if unread || !server.wanted.lookups.is_empty() {
            server.schedule.places_changed();
        }
        server
    }

    /// The system's time zone by its IANA name, as `/etc/localtime` has it now.
    pub fn system_zone() -> Option<String> {
        TimeZone::try_system()
            .ok()
            .and_then(|zone| zone.iana_name().map(str::to_owned))
    }

    /// Reads the settings again; a change of places makes the schedule read them at once. A file
    /// that doesn't read is the defaults.
    fn reload(&mut self) {
        self.load_settings();
        let now = self.wanted_now();
        let before = std::mem::replace(&mut self.wanted, now);
        if self.wanted.points() != before.points() || self.wanted.lookups != before.lookups {
            self.schedule.places_changed();
        }
        self.retarget();
    }

    /// Watches the warnings of the city a card shows the weather of, while the session is open.
    fn retarget(&mut self) {
        let target = match self.watching.as_str() {
            _ if self.schedule.pace() == Pace::Paused => None,
            "" => None,
            "home" => self.wanted.home().and_then(Target::of),
            zone => self
                .wanted
                .places
                .iter()
                .find(|place| place.role == places::Role::Clock(zone.to_owned()))
                .and_then(Target::of),
        };
        self.warnings.watch(target);
    }

    fn load_settings(&mut self) {
        self.modified = self.settings_path.as_deref().and_then(modified);
        self.settings = self
            .settings_path
            .as_deref()
            .map_or_else(|| Ok(Settings::default()), Settings::load)
            .unwrap_or_default();
        self.warnings.set_on(self.settings.weather && self.settings.warnings);
    }

    /// The places the settings want, with the cities found so far.
    fn wanted_now(&self) -> Wanted {
        places::wanted(&self.settings, &self.zones, self.system.as_deref(), &self.lookups)
    }

    /// Reads the settings again if their file changed since.
    fn refresh(&mut self) {
        if self.settings_path.as_deref().and_then(modified) != self.modified {
            self.reload();
        }
    }

    /// Makes a fetch due now, whatever the pace and the last reading: `kubaos-weather fetch`.
    pub fn force(&mut self) {
        self.schedule.set_pace(Pace::Watched);
        self.schedule.places_changed();
    }

    /// Takes the system's time zone, which may have moved.
    pub fn set_system(&mut self, system: Option<String>) {
        if system != self.system {
            self.system = system;
            self.reload();
        }
    }

    /// Answers one line from the shell, as of `now`: the state, sent whatever it was before.
    pub fn handle(&mut self, line: &str, now: i64) -> String {
        let request: Value = match serde_json::from_str(line) {
            Ok(request) => request,
            Err(err) => return json!({ "error": format!("not JSON: {err}") }).to_string(),
        };
        match request.get("op").and_then(Value::as_str).unwrap_or_default() {
            "pace" => {
                let name = request.get("pace").and_then(Value::as_str).unwrap_or_default();
                let Some(pace) = Pace::parse(name) else {
                    return json!({ "error": format!("no pace {name:?}") }).to_string();
                };
                self.schedule.set_pace(pace);
                self.retarget();
            }
            "online" => self.schedule.online(now),
            "reload" => self.reload(),
            "watch" => {
                request
                    .get("whose")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .clone_into(&mut self.watching);
                self.retarget();
            }
            "state" => {}
            other => return json!({ "error": format!("no op {other:?}") }).to_string(),
        }
        self.refresh();
        let state = self.state(now);
        self.sent = Some(state.clone());
        state.to_string()
    }

    /// The state as of `now`.
    pub fn state(&self, now: i64) -> Value {
        present::state(
            &Inputs {
                on: self.settings.weather,
                bar: self.settings.weather && self.settings.bar_weather,
                units: Units::of(&self.settings),
                wanted: &self.wanted,
                reading: self.reading.as_ref(),
                failed: self.schedule.failing(),
                warnings: &self.warnings,
            },
            now,
        )
    }

    /// The state as of `now` when it differs from the one last sent.
    fn changed(&mut self, now: i64) -> Option<String> {
        let state = self.state(now);
        if self.sent.as_ref() == Some(&state) {
            return None;
        }
        let line = state.to_string();
        self.sent = Some(state);
        Some(line)
    }

    /// The fetch due as of `now`, started; none while nothing is due or there's nothing to read.
    pub fn job(&mut self, now: i64) -> Option<Job> {
        if self.wanted.places.is_empty() && self.wanted.lookups.is_empty() {
            return None;
        }
        if self.schedule.due(now)? > now {
            return None;
        }
        Some(Job {
            generation: self.schedule.start(),
            points: self.wanted.points(),
            lookups: self.wanted.lookups.clone(),
        })
    }

    /// The read of the warnings due as of `now`, started; none while none is due.
    pub fn warnings_job(&mut self, now: i64) -> Option<watch::Job> {
        self.warnings.job(now, self.cache.clone(), &search::language())
    }

    /// Takes a finished read of the warnings at `now`; the state comes back if it changed.
    pub fn warned(&mut self, outcome: watch::Outcome, now: i64) -> Option<String> {
        self.warnings.finished(outcome, now);
        self.changed(now)
    }

    /// Takes a finished fetch's `outcome` at `now`: the cities it found and, when it is for the
    /// places as they are, its reading, both kept in the cache. The state comes back if it changed.
    pub fn finished(&mut self, outcome: Outcome, now: i64) -> Option<String> {
        let found_any = !outcome.found.is_empty();
        self.lookups.extend(outcome.found);
        if found_any && let Some(dir) = &self.cache {
            let _ = cache::save_lookups(dir, &self.lookups);
        }
        let ok = outcome.forecasts.is_ok();
        let current = self.schedule.finished(outcome.generation, ok, now);
        if current && let Ok(entries) = outcome.forecasts {
            if outcome.unfound.is_some() {
                self.schedule.partly_failed(now);
            }
            let reading = Reading { read_at: now, entries };
            if let Some(dir) = &self.cache {
                let _ = cache::save_reading(dir, &reading);
            }
            self.reading = Some(reading);
        }
        self.wanted = self.wanted_now();
        self.retarget();
        self.changed(now)
    }

    /// The state, if `now` changed it: a new hour, the reading's age, or the settings.
    pub fn tick(&mut self, now: i64) -> Option<String> {
        self.refresh();
        self.changed(now)
    }

    /// When the loop should next wake, as of `now`: the next fetch, the reading's next age, the
    /// next half hour, and no later than [`LONGEST_WAIT`].
    pub fn wake(&self, now: i64) -> i64 {
        let half_hour = (now / HALF_HOUR + 1) * HALF_HOUR;
        let age = self
            .reading
            .as_ref()
            .and_then(|reading| Age::next_change(reading.read_at, now));
        let due = if self.wanted.places.is_empty() && self.wanted.lookups.is_empty() {
            None
        } else {
            self.schedule.due(now)
        };
        let warnings = self.warnings.due(now);
        let stale = self.warnings.next_change(now);
        [Some(now + LONGEST_WAIT), Some(half_hour), age, due, warnings, stale]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(now + LONGEST_WAIT)
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// Now, in ms since the epoch.
pub fn now_ms() -> i64 {
    Timestamp::now().as_millisecond()
}

enum Event {
    Line(String),
    Done(Outcome),
    Warned(watch::Outcome),
    End,
}

/// Serves the shell: its lines from `input`, the state on `output`, the fetches through `fetch`,
/// until `input` ends.
///
/// # Errors
///
/// When writing to `output` fails.
pub fn run(
    server: &mut Server,
    fetch: &Arc<dyn Fetch>,
    input: impl BufRead + Send + 'static,
    mut output: impl Write,
) -> io::Result<()> {
    let (events, received) = mpsc::channel::<Event>();
    let lines = events.clone();
    thread::spawn(move || {
        for line in input.lines() {
            let Ok(line) = line else {
                break;
            };
            if lines.send(Event::Line(line)).is_err() {
                return;
            }
        }
        let _ = lines.send(Event::End);
    });
    if let Some(line) = server.changed(now_ms()) {
        writeln!(output, "{line}")?;
        output.flush()?;
    }
    loop {
        let now = now_ms();
        if let Some(job) = server.job(now) {
            let fetch = Arc::clone(fetch);
            let done = events.clone();
            thread::spawn(move || {
                let _ = done.send(Event::Done(job.run(fetch.as_ref())));
            });
        }
        if let Some(job) = server.warnings_job(now) {
            let fetch = Arc::clone(fetch);
            let done = events.clone();
            thread::spawn(move || {
                let mut outcome = job.run(fetch.as_ref());
                let areas_due = outcome.areas_due.take();
                let _ = done.send(Event::Warned(outcome));
                if let Some(areas) = areas_due {
                    areas.refresh(fetch.as_ref());
                }
            });
        }
        let wait = Duration::from_millis(u64::try_from(server.wake(now) - now).unwrap_or(0).max(1));
        let line = match received.recv_timeout(wait) {
            Ok(Event::Line(line)) if line.trim().is_empty() => None,
            Ok(Event::Line(line)) => {
                server.set_system(Server::system_zone());
                Some(server.handle(&line, now_ms()))
            }
            Ok(Event::Done(outcome)) => server.finished(outcome, now_ms()),
            Ok(Event::Warned(outcome)) => server.warned(outcome, now_ms()),
            Err(RecvTimeoutError::Timeout) => {
                server.set_system(Server::system_zone());
                server.tick(now_ms())
            }
            Ok(Event::End) | Err(RecvTimeoutError::Disconnected) => break,
        };
        if let Some(line) = line {
            writeln!(output, "{line}")?;
            output.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
