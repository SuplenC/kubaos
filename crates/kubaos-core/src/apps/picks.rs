//! The user's picks, `~/.config/kubaos/apps.toml`: the apps of the catalog they want on the
//! machine, and for an app with setups the one they picked. It is the source of truth `kubaos
//! update` reconciles to; `kubaos app add|remove` rewrite it whole, sorted, under the update lock.
//!
//! # Owns
//!
//! - [`Picks`] and the file's format, and [`Picking`], the picks a run of `kubaos app` asks for,
//!   written app by app.
//!
//! # Not here
//!
//! - What the picks mean for the machine: `plan.rs`. When an app stands or goes, which moves its
//!   pick: `engine`. Which nixpkgs names an app added: `added.rs`.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use serde::Deserialize;
use serde::Serialize;

use crate::state::write_atomic;

/// The picks, inside the user layer (`~/.config/kubaos`).
pub const PICKS: &str = "apps.toml";

/// The comment the file starts with.
const HEADER: &str = "\
# The apps of KubaOS's catalog you picked (`kubaos app list`), and under [setups] the setup you
# picked for an app that has them. kubaos update installs a picked app the machine lacks.
# `kubaos app add|remove` rewrite this file, comments too.
";

/// The picks file could not be read or written, or isn't one.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PicksError {
    #[error("reading {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{} is not a list of apps: apps = [\"id\", ...], and [setups] id = \"setup\"", path.display())]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("writing {}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    apps: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    setups: BTreeMap<String, String>,
}

/// The ids the user picked, and the setups. An id or a setup the catalog doesn't have (an app a
/// later release dropped) is kept, and passed over.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picks {
    apps: BTreeSet<String>,
    /// By app id; only a picked app's.
    setups: BTreeMap<String, String>,
}

impl Picks {
    /// Reads the picks at `path`; none when the file is missing.
    ///
    /// # Errors
    ///
    /// [`PicksError`] when it can't be read or isn't a list of apps.
    pub fn read(path: &Path) -> Result<Self, PicksError> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => {
                return Err(PicksError::Read {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };
        let file: File = toml::from_str(&text).map_err(|source| PicksError::Parse {
            path: path.to_path_buf(),
            source,
        })?;
        let apps: BTreeSet<String> = file.apps.into_iter().collect();
        let setups = file.setups.into_iter().filter(|(id, _)| apps.contains(id)).collect();
        Ok(Self { apps, setups })
    }

    /// Writes the picks to `path`, whole, through a temporary file, making its folder.
    ///
    /// # Errors
    ///
    /// [`PicksError::Write`] when the folder or the file can't be written.
    pub fn write(&self, path: &Path) -> Result<(), PicksError> {
        let write_err = |source| PicksError::Write {
            path: path.to_path_buf(),
            source,
        };
        let body = toml::to_string(&File {
            apps: self.apps.iter().cloned().collect(),
            setups: self.setups.clone(),
        })
        .map_err(|e| write_err(io::Error::other(e)))?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(write_err)?;
        }
        write_atomic(path, &format!("{HEADER}{body}")).map_err(write_err)
    }

    /// Whether `id` is picked.
    pub fn has(&self, id: &str) -> bool {
        self.apps.contains(id)
    }

    /// Picks `id`; whether it wasn't yet.
    pub fn add(&mut self, id: &str) -> bool {
        self.apps.insert(id.to_owned())
    }

    /// Picks `id` in its setup `setup`.
    pub fn add_setup(&mut self, id: &str, setup: &str) {
        self.apps.insert(id.to_owned());
        self.setups.insert(id.to_owned(), setup.to_owned());
    }

    /// The setup picked for `id`, when the picks name one.
    pub fn setup(&self, id: &str) -> Option<&str> {
        self.setups.get(id).map(String::as_str)
    }

    /// Drops `id` and its setup; whether it was picked.
    pub fn remove(&mut self, id: &str) -> bool {
        self.setups.remove(id);
        self.apps.remove(id)
    }

    /// The ids, sorted.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.apps.iter().map(String::as_str)
    }
}

/// The picks a run of `kubaos app` asks for, written to the file one app at a time as the engine
/// changes the app, each before the journal that follows it: a pick never claims more than the
/// journals show but where the app is going. An install is picked as it completes, a removal
/// drops its pick as it starts, and a setup switch takes the new setup as it starts; an app the
/// run hasn't changed keeps the pick it had.
#[derive(Debug)]
pub struct Picking {
    path: PathBuf,
    /// As they were before the run.
    before: Picks,
    /// As the run asks for them.
    asked: Picks,
    /// As the file has them.
    now: Picks,
    /// The apps this run installed or removed.
    handled: BTreeSet<String>,
}

impl Picking {
    /// The picks at `path`, `now` as they are, that a run asks to be `asked`.
    pub fn new(path: impl Into<PathBuf>, now: Picks, asked: Picks) -> Self {
        Self {
            path: path.into(),
            before: now.clone(),
            asked,
            now,
            handled: BTreeSet::new(),
        }
    }

    /// Whether the file picks `id` as the run starts it, before its own install or removal.
    pub fn had(&self, id: &str) -> bool {
        self.now.has(id)
    }

    /// The setup the file picks for `id`.
    pub fn had_setup(&self, id: &str) -> Option<&str> {
        self.now.setup(id)
    }

    /// Whether this run installed or removed `id` already.
    pub fn handled(&self, id: &str) -> bool {
        self.handled.contains(id)
    }

    /// This run installed or removed `id`.
    pub fn done(&mut self, id: &str) {
        self.handled.insert(id.to_owned());
    }

    /// The app `id` is going where the run asks for it: it has the pick the run asks for, when
    /// the run asks for one.
    ///
    /// # Errors
    ///
    /// [`PicksError::Write`] when the file can't be written.
    pub fn toward(&mut self, id: &str) -> Result<(), PicksError> {
        if !self.asked.has(id) {
            return Ok(());
        }
        let asked = self.asked.clone();
        self.give(id, &asked)
    }

    /// The app `id` is going away: a removal asked for drops its pick, and an install taken
    /// back, as the app that needed it failed, leaves it the pick it had before the run.
    ///
    /// # Errors
    ///
    /// [`PicksError::Write`] when the file can't be written.
    pub fn away(&mut self, id: &str) -> Result<(), PicksError> {
        let from = if self.asked.has(id) {
            self.before.clone()
        } else {
            Picks::default()
        };
        self.give(id, &from)
    }

    /// The app `id`'s change was taken back: it has the pick it had before the run.
    ///
    /// # Errors
    ///
    /// [`PicksError::Write`] when the file can't be written.
    pub fn back(&mut self, id: &str) -> Result<(), PicksError> {
        let before = self.before.clone();
        self.give(id, &before)
    }

    /// Gives the app `id` the pick `from` has for it, writing the file when that changes it.
    fn give(&mut self, id: &str, from: &Picks) -> Result<(), PicksError> {
        let mut now = self.now.clone();
        now.remove(id);
        match from.setup(id) {
            Some(setup) => now.add_setup(id, setup),
            None if from.has(id) => {
                now.add(id);
            }
            None => {}
        }
        if now != self.now {
            now.write(&self.path)?;
            self.now = now;
        }
        Ok(())
    }
}
