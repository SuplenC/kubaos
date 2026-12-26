//! When the warnings are read, and what is kept of them: the city a card shows the weather of is
//! watched, its warnings read at once and every [`EVERY`] after, again a minute after a read that
//! failed, and nothing at all while no city is watched.
//!
//! A read runs on a thread of its own ([`Job`]), as a forecast does; its [`Outcome`] is kept by
//! the city's point. What the card says of a city's warnings ([`Told`]) comes from what is kept
//! and how old it is.
//!
//! Every time is ms since the epoch, handed in, so the tests drive it with a clock of their own.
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
use std::path::PathBuf;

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
/// The wait after the hub couldn't be asked while the areas are kept: an hour, in ms.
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

/// A read kept, and when it was read.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    read: Read,
    at: i64,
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
    /// The city a running read is for.
    running: Option<String>,
    /// The CAP documents of the warnings last found, by URL: a document never changes, so each is
    /// read once.
    documents: BTreeMap<String, Alert>,
}

impl Watcher {
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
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
        match self.kept.get(&key) {
            Some(Kept {
                read: Read::Unmatched, ..
            }) => return Told::NoSource,
            Some(Kept {
                read: Read::Found(warning),
                at,
            }) if now - at <= STALE => return Told::Read(warning.clone()),
            _ => {}
        }
        if self.failed.contains_key(&key) {
            Told::Unreachable
        } else {
            Told::Checking
        }
    }

    /// When the next read is due, none while nothing is watched, the warnings are off or one runs.
    /// `at` or earlier means now.
    pub fn due(&self, at: i64) -> Option<i64> {
        if !self.on || self.running.is_some() {
            return None;
        }
        let target = self.target.as_ref()?;
        if let Some(failed) = self.failed.get(&target.key) {
            return Some(failed + RETRY);
        }
        Some(self.kept.get(&target.key).map_or(at, |kept| kept.at + EVERY))
    }

    /// When what the card says next changes by itself, after `now`: the watched city's read turns
    /// stale.
    pub fn next_change(&self, now: i64) -> Option<i64> {
        let target = self.target.as_ref()?;
        let stale = self.kept.get(&target.key)?.at + STALE + 1;
        (stale > now).then_some(stale)
    }

    /// The read due as of `now`, started, for the cache in `cache`; none while none is due.
    pub fn job(&mut self, now: i64, cache: Option<PathBuf>, language: &str) -> Option<Job> {
        if self.due(now)? > now {
            return None;
        }
        let target = self.target.clone()?;
        self.running = Some(target.key.clone());
        Some(Job {
            target,
            cache,
            now,
            language: language.to_owned(),
            documents: self.documents.clone(),
        })
    }

    /// Takes a finished read's `outcome` at `now`.
    pub fn finished(&mut self, outcome: Outcome, now: i64) {
        self.running = None;
        match outcome.read {
            Ok(read) => {
                self.failed.remove(&outcome.key);
                self.kept.insert(outcome.key, Kept { read, at: now });
                self.documents = outcome.documents;
            }
            Err(_) => {
                self.failed.insert(outcome.key, now);
            }
        }
    }
}

/// One read of a city's warnings.
#[derive(Clone, Debug)]
pub struct Job {
    target: Target,
    cache: Option<PathBuf>,
    now: i64,
    /// The person's language, which a warning's words are picked in.
    language: String,
    documents: BTreeMap<String, Alert>,
}

/// What a read came back with.
#[derive(Debug)]
pub struct Outcome {
    key: String,
    /// What it found, or why it found nothing.
    pub read: Result<Read, String>,
    /// The CAP documents of the warnings it found.
    documents: BTreeMap<String, Alert>,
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
        }
    }

    fn nws(&self, fetch: &dyn Fetch) -> Result<Read, String> {
        let body = fetch
            .get(&sources::nws_url(self.target.point))
            .map_err(|err| chain(&err))?;
        let alerts = nws::alerts(&body).map_err(|err| chain(&err))?;
        Ok(Read::Found(matching::pick_nws(&alerts, self.now)))
    }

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
        let placed = if matching::needs_areas(&entries, self.now) {
            let kept = self.areas(fetch)?;
            let inside = areas::containing(&kept, self.target.point)
                .map_err(|err| chain(&err))?
                .into_iter()
                .filter(|area| area.country == country.code)
                .map(|area| area.code)
                .collect();
            let held = areas::codes(&kept).map_err(|err| chain(&err))?;
            Some(Placed { inside, held })
        } else {
            None
        };
        let matched = matching::matched(&entries, self.target.point, placed.as_ref(), self.now);
        let held = matched.held;
        for entry in &held {
            if documents.contains_key(&entry.document) {
                continue;
            }
            let alert = if let Some(alert) = self.documents.get(&entry.document) {
                alert.clone()
            } else {
                let body = fetch.get(&entry.document).map_err(|err| chain(&err))?;
                meteoalarm::alert(&body).map_err(|err| chain(&err))?
            };
            documents.insert(entry.document.clone(), alert);
        }
        if held.is_empty() && matched.unplaced {
            return Ok(Read::Unmatched);
        }
        let found: Vec<_> = held
            .iter()
            .filter_map(|entry| Some((*entry, documents.get(&entry.document)?)))
            .collect();
        Ok(Read::Found(matching::pick_meteoalarm(&found, country, &self.language)))
    }

    /// MeteoAlarm's areas in their small form: the cache's, unless the hub is due to be asked
    /// and names a newer file, which is read and kept in their place.
    fn areas(&self, fetch: &dyn Fetch) -> Result<Vec<u8>, String> {
        let dir = self.cache.as_deref();
        let kept = dir.and_then(cache::areas);
        if let Some((bytes, kept)) = &kept
            && self.now - kept.checked_at < HUB_EVERY
            && kept.checked_at <= self.now
        {
            return Ok(bytes.clone());
        }
        match (self.newest_areas(fetch, kept.as_ref()), kept) {
            (Ok((bytes, checked)), _) => {
                if let Some(dir) = dir {
                    let _ = cache::save_areas(dir, &bytes, &checked);
                }
                Ok(bytes)
            }
            // The hub or its file couldn't be read: the areas kept stand, and the hub is asked
            // again in an hour.
            (Err(_), Some((bytes, kept))) => {
                if let Some(dir) = dir {
                    let retry = AreasKept {
                        checked_at: self.now - HUB_EVERY + HUB_RETRY,
                        ..kept
                    };
                    let _ = cache::save_areas_kept(dir, &retry);
                }
                Ok(bytes)
            }
            (Err(why), None) => Err(why),
        }
    }

    /// The newest areas the hub names, and what they were made from: the `kept` ones when the hub
    /// names the file they were made from, else its file, read and made small.
    fn newest_areas(
        &self,
        fetch: &dyn Fetch,
        kept: Option<&(Vec<u8>, AreasKept)>,
    ) -> Result<(Vec<u8>, AreasKept), String> {
        let hub = fetch.get(sources::HUB).map_err(|err| chain(&err))?;
        let (url, name) =
            areas::newest(&hub).ok_or_else(|| "MeteoAlarm's hub names no file of its areas".to_owned())?;
        let checked = AreasKept {
            name,
            checked_at: self.now,
        };
        if let Some((bytes, kept)) = kept
            && kept.name == checked.name
        {
            return Ok((bytes.clone(), checked));
        }
        let body = fetch.get_within(&url, Limits::FILE).map_err(|err| chain(&err))?;
        let bytes = areas::compact(&body).map_err(|err| chain(&err))?;
        Ok((bytes, checked))
    }
}

#[cfg(test)]
mod tests;
