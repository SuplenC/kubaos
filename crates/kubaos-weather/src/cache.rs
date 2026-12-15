//! The weather's cache, `~/.cache/kubaos/weather/` (`$XDG_CACHE_HOME/kubaos/weather/` when set):
//! the last reading (`forecast.json`), so a login shows it at once, and what the city search found
//! for each zone (`places.json`), so a zone is looked up once. Each file is replaced whole, through
//! a temporary file and a rename; one that doesn't read, or was written in another shape, is
//! dropped and read again from the service.
//!
//! # Owns
//!
//! - [`Reading`], the files' places and shapes, and reading and writing them.
//!
//! # Not here
//!
//! - What a forecast holds: [`crate::forecast`].

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use serde::Deserialize;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::fetch::Point;
use crate::forecast::Forecast;
use crate::places::Lookups;

/// The last reading's file.
pub const FORECAST_FILE: &str = "forecast.json";
/// The zones' cities' file.
pub const PLACES_FILE: &str = "places.json";

/// The files' shape; a file of another is dropped.
const VERSION: u32 = 1;

/// The cache's folder: `$XDG_CACHE_HOME/kubaos/weather`, else `~/.cache/kubaos/weather`.
pub fn dir() -> Option<PathBuf> {
    let cache = env::var_os("XDG_CACHE_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .filter(|home| !home.is_empty())
                .map(|home| Path::new(&home).join(".cache"))
        })?;
    Some(cache.join("kubaos").join("weather"))
}

/// A reading: when it was read, and each place's forecast by its point.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// When it was read, ms since the epoch.
    pub read_at: i64,
    pub entries: Vec<Entry>,
}

/// One place's forecast in a reading.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub latitude: f64,
    pub longitude: f64,
    pub forecast: Forecast,
}

impl Reading {
    /// The forecast read for `point`.
    pub fn at(&self, point: Point) -> Option<&Forecast> {
        self.entries
            .iter()
            .find(|entry| {
                point.same(Point {
                    latitude: entry.latitude,
                    longitude: entry.longitude,
                })
            })
            .map(|entry| &entry.forecast)
    }
}

#[derive(Serialize, Deserialize)]
struct File<T> {
    version: u32,
    body: T,
}

/// The last reading in `dir`, none without one.
pub fn reading(dir: &Path) -> Option<Reading> {
    load(&dir.join(FORECAST_FILE))
}

/// The zones' cities found so far in `dir`.
pub fn lookups(dir: &Path) -> Lookups {
    load(&dir.join(PLACES_FILE)).unwrap_or_default()
}

/// Writes `reading` over the last one in `dir`.
///
/// # Errors
///
/// When the folder or the file can't be written.
pub fn save_reading(dir: &Path, reading: &Reading) -> io::Result<()> {
    save(&dir.join(FORECAST_FILE), reading)
}

/// Writes `lookups` over the zones' cities in `dir`.
///
/// # Errors
///
/// When the folder or the file can't be written.
pub fn save_lookups(dir: &Path, lookups: &Lookups) -> io::Result<()> {
    save(&dir.join(PLACES_FILE), lookups)
}

/// The file at `path`, none when missing; a file that doesn't read is removed.
fn load<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = fs::read(path).ok()?;
    match serde_json::from_slice::<File<T>>(&text) {
        Ok(file) if file.version == VERSION => Some(file.body),
        _ => {
            let _ = fs::remove_file(path);
            None
        }
    }
}

fn save<T: Serialize>(path: &Path, body: &T) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_vec(&File { version: VERSION, body }).map_err(io::Error::other)?;
    let tmp = path.with_extension("json.new");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests;
