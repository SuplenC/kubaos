//! When the warnings are read, and what is kept of them: the city a card shows the weather of is
//! watched, its warnings read at once and every [`EVERY`] after, again a minute after a read that
//! failed, and nothing at all while no city is watched.
//!
//! A read runs on a thread of its own ([`Job`]), as a forecast does, one at a time for each city;
//! its [`Outcome`] is kept by the city's point, stamped with when its source was asked. What the
//! card says of a city's warnings ([`Told`]) comes from what is kept and how old it is: a read
//! older than [`STALE`], or one stamped later than now (the clock stepped back), isn't told, and a
//! warning past its end leaves the card then, with a read due at once.
//!
//! MeteoAlarm's areas ([`Areas`]) are shared by the reads: one at a time fetches them, so the file
//! is never fetched twice at once. While areas are kept, the other reads are placed with them at
//! once, and only a read with none kept waits for the fetch. They are held in memory only when the
//! cache can't keep them, and a fetch that failed with none kept is tried again a minute after it
//! failed, then longer, up to an hour.
//!
//! Every time is ms since the epoch, handed in, so the tests drive it with a clock of their own; a
//! read counts the time that passes while it runs with [`Ticks`].
//!
//! # Owns
//!
//! - [`Watcher`], [`Target`], [`Job`] and [`Outcome`]: what is watched, when a read is due, the
//!   read itself and what it found.
//!
//! # Not here
//!
//! - Reading the answers: [`super::meteoalarm`], [`super::nws`], [`super::areas`]. Picking the
//!   warning: [`super::matching`]. The loop that runs the jobs: [`crate::serve`].

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::OnceLock;
use std::sync::PoisonError;
use std::sync::TryLockError;
use std::time::Instant;

use super::Told;
use super::Warning;
use super::areas;
use super::matching;
use super::matching::Placed;
use super::meteoalarm;
use super::meteoalarm::Alert;
use super::nws;
use super::sources;
use super::sources::Country;
use super::sources::Source;
use crate::cache;
use crate::cache::AreasKept;
use crate::fetch::Fetch;
use crate::fetch::Limits;
use crate::fetch::Point;
use crate::places::Place;
use crate::serve::chain;

/// The wait between reads while a city's warnings show: 5 minutes, in ms, so a warning shown is at
/// most that behind its source, and on average half that.
pub const EVERY: i64 = 5 * MINUTE;
/// A read older than this isn't shown: 10 minutes, in ms, the most MeteoAlarm's terms allow a
/// warning shown to be behind.
pub const STALE: i64 = 10 * MINUTE;
/// The wait after a read that failed, in ms.
pub const RETRY: i64 = MINUTE;
/// How often the hub is asked whether its areas changed: a week, in ms; they change a few times a
/// year.
pub const HUB_EVERY: i64 = 7 * DAY;
/// The wait after the hub couldn't be asked while the areas are kept, and the longest wait after
/// the areas couldn't be fetched with none kept: an hour, in ms.
pub const HUB_RETRY: i64 = 60 * MINUTE;

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

/// What a read found for a city.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    /// No warning in force covers it that can be told, and one in force can't be placed: it gives
    /// no area, or only areas MeteoAlarm's file has no shape for.
    Unmatched,
    /// The warning in force there, or none.
    Found(Option<Warning>),
}

/// The city watched.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    /// Its point, as [`key`] writes it.
    pub key: String,
    pub point: Point,
    pub source: Source,
}

impl Target {
    /// `place`'s, when its warnings have a source.
    pub fn of(place: &Place) -> Option<Target> {
        Some(Target {
            key: key(place.point),
            point: place.point,
            source: sources::of_zone(&place.zone)?,
        })
    }
}

/// A city's point as what is kept is keyed by.
pub fn key(point: Point) -> String {
    format!("{:.5},{:.5}", point.latitude, point.longitude)
}

/// A read kept, and when its source was asked.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    read: Read,
    at: i64,
}

impl Kept {
    /// Whether it may be told at `now`: asked at most [`STALE`] ago, and not after `now`.
    fn fresh(&self, now: i64) -> bool {
        (0..=STALE).contains(&(now - self.at))
    }

    /// The end of the warning it found, if it found one.
    fn ends(&self) -> Option<i64> {
        match &self.read {
            Read::Found(Some(warning)) => Some(warning.ends),
            _ => None,
        }
    }
}

/// MeteoAlarm's areas between reads, shared by the reads that run.
#[derive(Debug, Default)]
pub struct Areas {
    state: Mutex<AreasState>,
    /// Held by the read that fetches the areas, so the file is never fetched twice at once.
    fetching: Mutex<()>,
}

#[derive(Debug, Default)]
struct AreasState {
    /// The areas and what they were made from, held only when the cache couldn't keep them, so the
    /// file isn't fetched again at every read.
    held: Option<(Arc<Vec<u8>>, AreasKept)>,
    /// When a fetch with no areas kept last failed, and the wait from then before the next.
    failed: Option<(i64, i64)>,
}

/// Areas that read: their small form, what they were made from, and the codes they hold.
type KeptAreas = (Arc<Vec<u8>>, AreasKept, BTreeSet<String>);

/// What a look at the areas found.
enum Looked {
    /// Areas to place the city with, none due to be fetched.
    Ready(Arc<Vec<u8>>, BTreeSet<String>),
    /// The hub is due to be asked, with the areas kept, if any.
    Due(Option<KeptAreas>),
}

/// How long the service has run, in ms, which a read counts the time that passes while it runs
/// with: [`Instant`]'s, so a step of the wall clock doesn't count. The tests step one of their own.
#[derive(Clone)]
pub struct Ticks(Arc<dyn Fn() -> i64 + Send + Sync>);

impl Ticks {
    pub fn new(read: impl Fn() -> i64 + Send + Sync + 'static) -> Ticks {
        Ticks(Arc::new(read))
    }

    fn now(&self) -> i64 {
        (self.0)()
    }
}

impl Default for Ticks {
    fn default() -> Ticks {
        static START: OnceLock<Instant> = OnceLock::new();
        let start = *START.get_or_init(Instant::now);
        Ticks::new(move || i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX))
    }
}

impl std::fmt::Debug for Ticks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Ticks")
    }
}

/// The warnings' state between the shell's lines.
#[derive(Debug, Default)]
pub struct Watcher {
    /// Whether the warnings are on; off, nothing is read or said.
    on: bool,
    /// The city watched, none while no card shows a city's weather.
    target: Option<Target>,
    kept: BTreeMap<String, Kept>,
    /// The cities whose last read failed, by when.
    failed: BTreeMap<String, i64>,
    /// The cities a read runs for.
    running: BTreeSet<String>,
    /// The CAP documents of the warnings last found for each city, by URL: a document never
    /// changes, so each is read once.
    documents: BTreeMap<String, BTreeMap<String, Alert>>,
    areas: Arc<Areas>,
    ticks: Ticks,
}

impl Watcher {
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
    }

    /// Counts the time that passes while a read runs with `ticks`.
    pub fn set_ticks(&mut self, ticks: Ticks) {
        self.ticks = ticks;
    }

    /// Watches `target`, none to watch nothing. A city watched anew forgets its failed read, so
    /// the card waits for the read it starts rather than saying it can't reach the warnings.
    pub fn watch(&mut self, target: Option<Target>) {
        if let Some(target) = &target
            && self.target.as_ref().is_none_or(|watched| watched.key != target.key)
        {
            self.failed.remove(&target.key);
        }
        self.target = target;
    }

    pub fn target(&self) -> Option<&Target> {
        self.target.as_ref()
    }

    /// What `place`'s weather says of its warnings, as of `now`.
    pub fn told(&self, place: &Place, now: i64) -> Told {
        if !self.on {
            return Told::Off;
        }
        if sources::of_zone(&place.zone).is_none() {
            return Told::NoSource;
        }
        let key = key(place.point);
        // A warning that has ended says nothing of what is in force now: the read due at its end
        // does, and until it is back the card waits, or says the warnings can't be reached.
        if let Some(kept) = self
            .kept
            .get(&key)
            .filter(|kept| kept.fresh(now) && kept.ends().is_none_or(|ends| ends > now))
        {
            return match &kept.read {
                Read::Unmatched => Told::NoSource,
                Read::Found(warning) => Told::Read(warning.clone()),
            };
        }
        if self.failed.contains_key(&key) {
            Told::Unreachable
        } else {
            Told::Checking
        }
    }

    /// When the next read is due, none while nothing is watched, the warnings are off or the
    /// watched city's read runs: [`EVERY`] after the last, or the end of the warning it found if
    /// that is sooner, so another still in force takes its place. A time stamped later than `at`
    /// counts as none. `at` or earlier means now.
    pub fn due(&self, at: i64) -> Option<i64> {
        if !self.on {
            return None;
        }
        let target = self.target.as_ref()?;
        if self.running.contains(&target.key) {
            return None;
        }
        if let Some(failed) = self.failed.get(&target.key).filter(|failed| **failed <= at) {
            return Some(failed + RETRY);
        }
        let kept = self.kept.get(&target.key).filter(|kept| kept.at <= at);
        Some(kept.map_or(at, |kept| {
            let next = kept.at + EVERY;
            kept.ends()
                .filter(|ends| *ends > kept.at)
                .map_or(next, |ends| next.min(ends))
        }))
    }

    /// When what the card says of the watched city next changes by itself, after `now`: its read
    /// turns stale, its warning ends, or a read stamped ahead of the clock comes due.
    pub fn next_change(&self, now: i64) -> Option<i64> {
        let target = self.target.as_ref()?;
        let kept = self.kept.get(&target.key)?;
        [Some(kept.at), Some(kept.at + STALE + 1), kept.ends()]
            .into_iter()
            .flatten()
            .filter(|at| *at > now)
            .min()
    }

    /// The read due as of `now`, started, for the cache in `cache`; none while none is due.
    pub fn job(&mut self, now: i64, cache: Option<PathBuf>, language: &str) -> Option<Job> {
        if self.due(now)? > now {
            return None;
        }
        let target = self.target.clone()?;
        self.running.insert(target.key.clone());
        Some(Job {
            documents: self.documents.get(&target.key).cloned().unwrap_or_default(),
            target,
            cache,
            now,
            language: language.to_owned(),
            areas: Arc::clone(&self.areas),
            started: self.ticks.now(),
            ticks: self.ticks.clone(),
        })
    }

    /// Takes a finished read's `outcome` at `now`: one that found something is kept as of when its
    /// source was asked, one that failed is tried again a minute after now. The documents it read
    /// are kept either way.
    pub fn finished(&mut self, outcome: Outcome, now: i64) {
        self.running.remove(&outcome.key);
        if let Ok(read) = outcome.read {
            self.failed.remove(&outcome.key);
            self.kept.insert(
                outcome.key.clone(),
                Kept {
                    read,
                    at: outcome.asked_at,
                },
            );
            self.documents.insert(outcome.key, outcome.documents);
        } else {
            self.failed.insert(outcome.key.clone(), now);
            self.documents.entry(outcome.key).or_default().extend(outcome.documents);
        }
    }
}

/// One read of a city's warnings.
#[derive(Clone, Debug)]
pub struct Job {
    target: Target,
    cache: Option<PathBuf>,
    /// When it started, which is when its source is asked.
    now: i64,
    /// The person's language, which a warning's words are picked in.
    language: String,
    documents: BTreeMap<String, Alert>,
    areas: Arc<Areas>,
    /// [`Ticks`] when it started, so it knows the time as it runs.
    started: i64,
    ticks: Ticks,
}

/// What a read came back with.
#[derive(Debug)]
pub struct Outcome {
    key: String,
    /// What it found, or why it found nothing.
    pub read: Result<Read, String>,
    /// The CAP documents of the warnings it found.
    documents: BTreeMap<String, Alert>,
    /// When its source was asked.
    asked_at: i64,
}

impl Job {
    /// Reads the city's warnings through `fetch`: the National Weather Service's alerts at its
    /// point, or its country's MeteoAlarm feed matched to its point, with the documents of the
    /// warnings that hold there.
    pub fn run(self, fetch: &dyn Fetch) -> Outcome {
        let mut documents = BTreeMap::new();
        let read = match self.target.source {
            Source::Nws => self.nws(fetch),
            Source::MeteoAlarm(country) => self.meteoalarm(fetch, &country, &mut documents),
        };
        Outcome {
            key: self.target.key,
            read,
            documents,
            asked_at: self.now,
        }
    }

    fn nws(&self, fetch: &dyn Fetch) -> Result<Read, String> {
        let body = fetch
            .get(&sources::nws_url(self.target.point))
            .map_err(|err| chain(&err))?;
        let alerts = nws::alerts(&body).map_err(|err| chain(&err))?;
        Ok(Read::Found(matching::pick_nws(&alerts, self.now)))
    }

    /// The feed's warnings over the city. One whose document can't be read is left out, and read
    /// again next time; without the areas, the warnings that carry polygons still hold. The read
    /// fails only when nothing can be shown and something may have been missed: a document that
    /// didn't read, or a warning that needed the areas when they couldn't be had.
    fn meteoalarm(
        &self,
        fetch: &dyn Fetch,
        country: &Country,
        documents: &mut BTreeMap<String, Alert>,
    ) -> Result<Read, String> {
        let body = fetch
            .get_within(&sources::feed_url(country), Limits::FEED)
            .map_err(|err| chain(&err))?;
        let entries = meteoalarm::feed(&body).map_err(|err| chain(&err))?;
        let (placed, areas_failed) = if matching::needs_areas(&entries, self.now) {
            match self.placed(fetch, country) {
                Ok(placed) => (Some(placed), None),
                Err(why) => (None, Some(why)),
            }
        } else {
            (None, None)
        };
        let matched = matching::matched(&entries, self.target.point, placed.as_ref(), self.now);
        let mut unread = None;
        let mut unreadable = BTreeSet::new();
        for entry in &matched.held {
            if documents.contains_key(&entry.document) || unreadable.contains(&entry.document) {
                continue;
            }
            let alert = match self.documents.get(&entry.document) {
                Some(alert) => Ok(alert.clone()),
                None => fetch
                    .get(&entry.document)
                    .map_err(|err| chain(&err))
                    .and_then(|body| meteoalarm::alert(&body).map_err(|err| chain(&err))),
            };
            match alert {
                Ok(alert) => {
                    documents.insert(entry.document.clone(), alert);
                }
                Err(why) => {
                    unreadable.insert(entry.document.clone());
                    unread = Some(why);
                }
            }
        }
        let found: Vec<_> = matched
            .held
            .iter()
            .filter_map(|entry| Some((*entry, documents.get(&entry.document)?)))
            .collect();
        let shown = matching::pick_meteoalarm(&found, country, &self.language);
        if shown.is_none() {
            if let Some(why) = unread {
                return Err(why);
            }
            if matched.unplaced {
                return areas_failed.map_or(Ok(Read::Unmatched), Err);
            }
        }
        Ok(Read::Found(shown))
    }

    /// Where MeteoAlarm's areas put the city: its country's areas that hold it, and every area the
    /// file has. Areas that turn out damaged are dropped, to be fetched again.
    fn placed(&self, fetch: &dyn Fetch, country: &Country) -> Result<Placed, String> {
        let (kept, held) = self.areas(fetch)?;
        match areas::containing(&kept, self.target.point) {
            Ok(inside) => Ok(Placed {
                inside: inside
                    .into_iter()
                    .filter(|area| area.country == country.code)
                    .map(|area| area.code)
                    .collect(),
                held,
            }),
            Err(err) => {
                self.lock_areas().held = None;
                if let Some(dir) = self.cache.as_deref() {
                    cache::drop_areas(dir);
                }
                Err(chain(&err))
            }
        }
    }

    fn lock_areas(&self) -> MutexGuard<'_, AreasState> {
        self.areas.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The time now, as of when the read started and the time it has run since.
    fn clock(&self) -> i64 {
        self.now + (self.ticks.now() - self.started)
    }

    /// MeteoAlarm's areas in their small form, and the codes they hold: those held in memory, else
    /// the cache's if they read, unless the hub is due to be asked and names a newer file, which
    /// is fetched and kept in their place. One read at a time fetches; while it does, a read with
    /// areas kept is placed with them, and one with none waits for its fetch.
    fn areas(&self, fetch: &dyn Fetch) -> Result<(Arc<Vec<u8>>, BTreeSet<String>), String> {
        let kept = match self.look()? {
            Looked::Ready(bytes, held) => return Ok((bytes, held)),
            Looked::Due(kept) => kept,
        };
        let _fetching = match &kept {
            Some((bytes, _, held)) => match self.areas.fetching.try_lock() {
                Ok(fetching) => fetching,
                Err(TryLockError::WouldBlock) => return Ok((Arc::clone(bytes), held.clone())),
                Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            },
            None => self.areas.fetching.lock().unwrap_or_else(PoisonError::into_inner),
        };
        // Another read may have fetched them, or failed to, while this one waited.
        let kept = match self.look()? {
            Looked::Ready(bytes, held) => return Ok((bytes, held)),
            Looked::Due(kept) => kept,
        };
        let newest = self.newest_areas(fetch, kept.as_ref().map(|(bytes, kept, _)| (bytes.as_slice(), kept)));
        let mut shared = self.lock_areas();
        let dir = self.cache.as_deref();
        let now = self.clock();
        match (newest, kept) {
            (Ok((bytes, checked)), _) => {
                shared.failed = None;
                let held = areas::codes(&bytes).map_err(|err| chain(&err))?;
                let bytes = Arc::new(bytes);
                let saved = dir.is_some_and(|dir| cache::save_areas(dir, &bytes, &checked).is_ok());
                shared.held = (!saved).then(|| (Arc::clone(&bytes), checked));
                Ok((bytes, held))
            }
            // The hub or its file couldn't be read: the areas kept stand, and the hub is asked
            // again in an hour.
            (Err(_), Some((bytes, kept, held))) => {
                let retry = AreasKept {
                    checked_at: now - HUB_EVERY + HUB_RETRY,
                    ..kept
                };
                let saved = shared.held.is_none() && dir.is_some_and(|dir| cache::save_areas_kept(dir, &retry).is_ok());
                if !saved {
                    shared.held = Some((Arc::clone(&bytes), retry));
                }
                Ok((bytes, held))
            }
            (Err(why), None) => {
                let wait = shared.failed.map_or(RETRY, |(_, wait)| (wait * 2).min(HUB_RETRY));
                shared.failed = Some((now, wait));
                Err(why)
            }
        }
    }

    /// The areas as they stand now: kept ones that read, dropping any that don't; ready when the
    /// hub was asked within [`HUB_EVERY`], else due to be asked, unless none are kept and the last
    /// fetch failed less than its wait ago.
    fn look(&self) -> Result<Looked, String> {
        let mut shared = self.lock_areas();
        let dir = self.cache.as_deref();
        let now = self.clock();
        let kept = shared.held.clone().or_else(|| {
            let (bytes, kept) = dir.and_then(cache::areas)?;
            Some((Arc::new(bytes), kept))
        });
        let kept = kept.and_then(|(bytes, kept)| {
            if let Ok(held) = areas::codes(&bytes) {
                return Some((bytes, kept, held));
            }
            shared.held = None;
            if let Some(dir) = dir {
                cache::drop_areas(dir);
            }
            None
        });
        if let Some((bytes, kept, held)) = &kept
            && kept.checked_at <= now
            && now - kept.checked_at < HUB_EVERY
        {
            return Ok(Looked::Ready(Arc::clone(bytes), held.clone()));
        }
        if kept.is_none()
            && let Some((failed, wait)) = shared.failed
            && failed <= now
            && now < failed + wait
        {
            return Err("MeteoAlarm's areas couldn't be fetched; they are asked for again later".to_owned());
        }
        Ok(Looked::Due(kept))
    }

    /// The newest areas the hub names, and what they were made from: the `kept` ones when the hub
    /// names the file they were made from, else its file, read and made small.
    fn newest_areas(
        &self,
        fetch: &dyn Fetch,
        kept: Option<(&[u8], &AreasKept)>,
    ) -> Result<(Vec<u8>, AreasKept), String> {
        let hub = fetch.get(sources::HUB).map_err(|err| chain(&err))?;
        let (url, name) =
            areas::newest(&hub).ok_or_else(|| "MeteoAlarm's hub names no file of its areas".to_owned())?;
        let checked = AreasKept {
            name,
            checked_at: self.clock(),
        };
        if let Some((bytes, kept)) = kept
            && kept.name == checked.name
        {
            return Ok((bytes.to_vec(), checked));
        }
        let body = fetch.get_within(&url, Limits::FILE).map_err(|err| chain(&err))?;
        let bytes = areas::compact(&body).map_err(|err| chain(&err))?;
        Ok((bytes, checked))
    }
}

#[cfg(test)]
mod tests;
