//! The city search: the places Open-Meteo's geocoding finds for typed words, for the Command menu's
//! "Home city…", and the one place an extra clock's zone stands for.
//!
//! # Owns
//!
//! - [`Found`], reading the search's answer ([`read`]), asking it ([`search`]) and picking a zone's
//!   city ([`in_zone`]).
//!
//! # Not here
//!
//! - The URL and the request: [`crate::fetch`]. Keeping what a zone found: [`crate::cache`].

use std::env;

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

use crate::fetch;
use crate::fetch::Fetch;
use crate::fetch::FetchError;
use crate::fetch::Point;
use crate::forecast::ApiError;
use crate::forecast::refusal;

/// How many places the menu's list offers.
pub const MENU_COUNT: usize = 10;

/// How many places a zone's city is picked from: enough that the city of that name in the zone is
/// among them when a bigger one elsewhere shares its name.
const ZONE_COUNT: usize = 10;

/// A place the search found.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Found {
    pub name: String,
    /// Its state or province, `""` where it has none.
    #[serde(default)]
    pub region: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    /// Its time zone's IANA name.
    pub zone: String,
}

impl Found {
    pub fn point(&self) -> Point {
        Point {
            latitude: self.latitude,
            longitude: self.longitude,
        }
    }
}

/// One result as the service writes it.
#[derive(Deserialize)]
struct Entry {
    name: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    timezone: String,
    #[serde(default)]
    country: String,
    #[serde(default)]
    admin1: String,
}

#[derive(Deserialize)]
struct Answer {
    /// Missing when nothing was found.
    #[serde(default)]
    results: Vec<Entry>,
}

/// Why the search found nothing to offer.
#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    #[error("asking the city search")]
    Fetch(#[source] FetchError),
    #[error("reading the city search's answer")]
    Answer(#[source] ApiError),
}

/// The places in the search's `body`, best first; none when it found nothing.
///
/// # Errors
///
/// [`ApiError`] when the service refused or the answer doesn't read.
pub fn read(body: &[u8]) -> Result<Vec<Found>, ApiError> {
    let value: Value = serde_json::from_slice(body).map_err(ApiError::Json)?;
    if let Some(reason) = refusal(&value) {
        return Err(ApiError::Refused(reason));
    }
    let answer: Answer = serde_json::from_value(value).map_err(ApiError::Shape)?;
    Ok(answer
        .results
        .into_iter()
        .map(|result| Found {
            name: result.name,
            region: result.admin1,
            country: result.country,
            latitude: result.latitude,
            longitude: result.longitude,
            zone: result.timezone,
        })
        .collect())
}

/// The places named like `words`, at most `count`, in the language of the locale.
///
/// # Errors
///
/// [`SearchError`] when the search couldn't be asked or its answer doesn't read.
pub fn search(fetch: &dyn Fetch, words: &str, count: usize) -> Result<Vec<Found>, SearchError> {
    let body = fetch
        .get(&fetch::search_url(words, count, &language()))
        .map_err(SearchError::Fetch)?;
    read(&body).map_err(SearchError::Answer)
}

/// The city the zone `zone` stands for, by its city's name `label`: the first place of that name
/// in the zone, else the first of that name at all; none when the search finds none.
///
/// # Errors
///
/// As [`search`].
pub fn in_zone(fetch: &dyn Fetch, label: &str, zone: &str) -> Result<Option<Found>, SearchError> {
    let found = search(fetch, label, ZONE_COUNT)?;
    Ok(pick_in_zone(found, zone))
}

/// The first of `found` in `zone`, else the first.
pub fn pick_in_zone(found: Vec<Found>, zone: &str) -> Option<Found> {
    let index = found.iter().position(|place| place.zone == zone).unwrap_or(0);
    found.into_iter().nth(index)
}

/// The language places are named in: the locale's (`pl_PL.UTF-8` is `pl`), else English.
pub(crate) fn language() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        .and_then(|locale| {
            let language = locale.split(['_', '.', '@']).next()?.to_lowercase();
            (language.len() == 2 && language.bytes().all(|b| b.is_ascii_lowercase())).then_some(language)
        })
        .unwrap_or_else(|| "en".to_owned())
}

#[cfg(test)]
mod tests;
