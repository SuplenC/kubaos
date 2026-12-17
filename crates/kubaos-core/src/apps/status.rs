//! Where each app of the catalog stands on the machine and in the user's picks: what `kubaos app
//! status` and the Command menu show, and which picked apps an update installs.
//!
//! An app is installed when its user journal says its install is complete, in the setup that
//! journal names, and its journals own something; one they own nothing of is found: on the
//! machine, KubaOS's to leave. An app with no journal whose own packages dpkg has, at a version
//! its action takes as the app's (installed by hand, or before KubaOS kept journals), is
//! installed when it is picked, as taking it in will make it KubaOS's, and found when not. An app
//! whose journals record a step though its install isn't complete was stopped part way through
//! an install or a removal: the next update finishes it when it is picked or a picked app brought
//! it, and otherwise it is unfinished, for the user to finish or remove. That is the user journal
//! of each app, root's folder of journals read once, and the one dpkg query the caller made, with
//! no check run, so a status read stays cheap; a version is its first package's.
//!
//! # Owns
//!
//! - [`AppState`], [`Status`], [`AppStatus`], [`Listed`] and [`listing`], and the setup an app is
//!   picked in ([`picked_setup`]).
//!
//! # Not here
//!
//! - Installing and removing: `engine.rs`. The journal's format: `journal.rs`.

use std::collections::BTreeSet;
use std::path::Path;

use serde::Serialize;

use super::action::version_matches;
use super::catalog::Catalog;
use super::folder::Category;
use super::folder::Folder;
use super::folder::FolderSetup;
use super::folder::Requirement;
use super::folder::Source;
use super::journal::Journal;
use super::journal::JournalError;
use super::picks::Picks;
use crate::apps::Platform;
use crate::apt::Dpkg;

/// Where one app stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppState {
    /// Its install is complete, and KubaOS put it there: a removal undoes it.
    Installed,
    /// On the machine, put there by other means: KubaOS owns nothing of it and leaves it.
    Found,
    /// Picked, or left part done where a picked app brought it, and not installed: the next update
    /// installs it.
    Missing,
    /// Neither picked nor installed.
    Available,
    /// A step of it has nothing for this machine's architecture, and it isn't installed.
    Unavailable,
    /// Part done, as a stopped install or removal left it, and neither picked nor brought by a
    /// picked app, so no update finishes it: `kubaos app add` does, and `kubaos app remove` takes
    /// what it left.
    Unfinished,
}

impl AppState {
    /// The state's word, as the table shows it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::Found => "found",
            Self::Missing => "missing",
            Self::Available => "available",
            Self::Unavailable => "unavailable",
            Self::Unfinished => "unfinished",
        }
    }

    /// Whether the app is on the machine, KubaOS's or found.
    pub fn is_installed(self) -> bool {
        matches!(self, Self::Installed | Self::Found)
    }

    /// Whether a removal would undo something: the app is KubaOS's, whole or part done.
    pub fn is_removable(self) -> bool {
        matches!(self, Self::Installed | Self::Unfinished)
    }
}

/// One way an app can be set up, as lists show it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SetupInfo {
    pub id: String,
    pub name: String,
    pub summary: String,
    /// The apps it requires besides the app's own, by id.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// Where an install in it takes the app from, the app's own actions included.
    pub sources: Vec<Source>,
}

impl SetupInfo {
    /// `setup` of `app`.
    pub fn of(app: &Folder, setup: &FolderSetup) -> Self {
        Self {
            id: setup.id.clone(),
            name: setup.name.clone(),
            summary: setup.summary.clone(),
            requires: setup.requires.iter().map(|r| r.id().to_owned()).collect(),
            sources: app.sources(Some(setup)),
        }
    }
}

/// One app of the status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AppStatus {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub category: Category,
    pub tags: Vec<String>,
    /// The icon theme's name for its icon, or its picture's path in the catalog.
    pub icon: String,
    pub picked: bool,
    pub state: AppState,
    /// The installed version of its first apt or `.deb` package, when dpkg was asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The setup it is installed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup: Option<String>,
    /// The setups it offers, by id; none for an app with one way only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub setups: Vec<SetupInfo>,
    /// It is installed, KubaOS's, with a configure stage in its setup, which `kubaos app
    /// configure` runs alone again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub configurable: bool,
    /// Its last removal couldn't undo a step and was rolled back: that step and why, and
    /// whether the rollback put everything back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removal_rolled_back: Option<super::journal::RolledBack>,
    /// Whether each setup, or the app without setups, has something for this machine: by
    /// `setups`' order, or one value for an app without setups.
    #[serde(skip)]
    pub available: Vec<bool>,
}

impl AppStatus {
    /// Its setup `id`.
    pub fn setup_info(&self, id: &str) -> Option<&SetupInfo> {
        self.setups.iter().find(|s| s.id == id)
    }

    /// Whether `setup` (by id), or the app without setups, has something for this machine.
    pub fn offers(&self, setup: Option<&str>) -> bool {
        match setup {
            None => self.available.first().copied().unwrap_or(false),
            Some(id) => self
                .setups
                .iter()
                .position(|s| s.id == id)
                .and_then(|i| self.available.get(i).copied())
                .unwrap_or(false),
        }
    }
}

/// How the machine compares with the picks: `kubaos app status`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Status {
    pub arch: String,
    /// Every app of the catalog, by id.
    pub apps: Vec<AppStatus>,
    /// Picked ids the catalog doesn't have, such as an app a later release dropped.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown: Vec<String>,
}

impl Status {
    /// The status of the apps of `catalog` with `picks`, installed as the user journals in
    /// `journals` and root's in `root_journals` say, on `platform`, with the packages
    /// and versions `dpkg` has when given.
    ///
    /// # Errors
    ///
    /// [`JournalError`] for a journal that is there and can't be read.
    pub fn read(
        catalog: &Catalog,
        picks: &Picks,
        journals: &Path,
        root_journals: &Path,
        platform: Platform<'_>,
        dpkg: Option<&Dpkg>,
    ) -> Result<Self, JournalError> {
        let arch = platform.arch;
        let root_recorded = recorded(root_journals)?;
        let mut apps = Vec::new();
        for app in catalog.apps() {
            let journal = Journal::read(journals, &app.id)?;
            let installed = journal.as_ref().filter(|j| j.complete);
            let available: Vec<bool> = if app.has_setups() {
                app.setups
                    .iter()
                    .map(|s| catalog.available(app, Some(s), platform))
                    .collect()
            } else {
                vec![catalog.available(app, None, platform)]
            };
            let picked = picks.has(&app.id);
            let owns = match installed {
                Some(j) if j.owns_anything() => true,
                Some(_) => Journal::read(root_journals, &app.id)?.is_some_and(|root| root.owns_anything()),
                None => false,
            };
            let part = part_done(journal.as_ref(), root_recorded.contains(&app.id));
            let state = match installed {
                Some(_) if owns => AppState::Installed,
                Some(_) => AppState::Found,
                None if part && finished_by_update(journal.as_ref(), picks, &app.id) => AppState::Missing,
                None if part => AppState::Unfinished,
                None if journal.is_none() && dpkg.is_some_and(|dpkg| has_packages(app, arch, dpkg)) => {
                    if picked {
                        AppState::Installed
                    } else {
                        AppState::Found
                    }
                }
                None if !available.iter().any(|a| *a) => AppState::Unavailable,
                None if picked => AppState::Missing,
                None => AppState::Available,
            };
            let version = dpkg.and_then(|dpkg| {
                let package = app.packages().into_iter().next()?;
                dpkg.get(package).map(|i| i.version.clone())
            });
            let configurable = state == AppState::Installed
                && app.configurable(installed.and_then(|j| j.setup.as_deref()).and_then(|s| app.setup(s)));
            apps.push(AppStatus {
                id: app.id.clone(),
                name: app.name.clone(),
                summary: app.summary.clone(),
                category: app.category,
                tags: app.tags.clone(),
                icon: app.icon_shown(),
                picked,
                state,
                version: version.filter(|_| state.is_installed()),
                setup: installed.and_then(|j| j.setup.clone()),
                setups: app.setups.iter().map(|s| SetupInfo::of(app, s)).collect(),
                configurable,
                removal_rolled_back: super::journal::rolled_back(journals, &app.id),
                available,
            });
        }
        Ok(Self {
            arch: arch.to_owned(),
            apps,
            unknown: unknown(catalog, picks),
        })
    }

    /// The app `id`.
    pub fn get(&self, id: &str) -> Option<&AppStatus> {
        self.apps.iter().find(|a| a.id == id)
    }
}

/// Whether dpkg has every package of `app`'s own actions for `arch`, at a version that is the
/// app's, and it has any.
fn has_packages(app: &Folder, arch: &str, dpkg: &Dpkg) -> bool {
    let packages = app.own_packages(arch);
    !packages.is_empty()
        && packages.iter().all(|(package, versions)| {
            dpkg.get(package)
                .is_some_and(|i| versions.is_none_or(|v| version_matches(v, &i.version)))
        })
}

/// One app of the catalog as `kubaos app list` shows it, with no fact of the machine, so the list
/// runs no program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listed<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub summary: &'a str,
    pub category: Category,
    pub tags: &'a [String],
    pub picked: bool,
    /// The setup the picks name for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup: Option<&'a str>,
    /// The setups it offers, by id; none for an app with one way only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub setups: Vec<SetupInfo>,
    /// The apps it requires in every setup, by id; a setup's own are its [`SetupInfo`]'s.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<&'a str>,
    /// Where its install takes it from, in the catalog's order of sources; an app with setups
    /// says it in each [`SetupInfo`] instead.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Source>,
    /// The architectures it installs on, in one setup at least.
    pub arches: Vec<&'static str>,
}

/// Every app of `catalog` by category, in [`Category`]'s order, then by id, and whether it is
/// picked.
pub fn listing<'a>(catalog: &'a Catalog, picks: &'a Picks) -> Vec<Listed<'a>> {
    let mut apps: Vec<&Folder> = catalog.apps().iter().collect();
    apps.sort_by_key(|app| app.category);
    apps.into_iter()
        .map(|app| Listed {
            id: &app.id,
            name: &app.name,
            summary: &app.summary,
            category: app.category,
            tags: &app.tags,
            picked: picks.has(&app.id),
            setup: picks.setup(&app.id),
            setups: app.setups.iter().map(|s| SetupInfo::of(app, s)).collect(),
            requires: app.requires.iter().map(Requirement::id).collect(),
            sources: if app.has_setups() {
                Vec::new()
            } else {
                app.sources(None)
            },
            arches: catalog.arches(app),
        })
        .collect()
}

/// The apps a stopped install or removal left part done that no update finishes, by id, sorted:
/// [`AppState::Unfinished`]'s, read from the journals in `journals` and root's in
/// `root_journals` with `picks`.
///
/// # Errors
///
/// [`JournalError`] for a folder or a journal that is there and can't be read.
pub fn unfinished(journals: &Path, root_journals: &Path, picks: &Picks) -> Result<Vec<String>, JournalError> {
    let users = Journal::all(journals)?;
    let root_recorded = recorded(root_journals)?;
    let mut ids: BTreeSet<&str> = users.iter().map(|j| j.app.as_str()).collect();
    ids.extend(root_recorded.iter().map(String::as_str));
    Ok(ids
        .into_iter()
        .filter(|id| {
            let journal = users.iter().find(|j| j.app == *id);
            part_done(journal, root_recorded.contains(*id)) && !finished_by_update(journal, picks, id)
        })
        .map(str::to_owned)
        .collect())
}

/// The apps whose journal in `root_journals` records a step.
fn recorded(root_journals: &Path) -> Result<BTreeSet<String>, JournalError> {
    Ok(Journal::all(root_journals)?
        .into_iter()
        .filter(|j| !j.entries.is_empty())
        .map(|j| j.app)
        .collect())
}

/// Whether an app with the user journal `journal`, whose root journal records a step when
/// `root_recorded`, is part done: a journal records a step, and the install isn't complete.
fn part_done(journal: Option<&Journal>, root_recorded: bool) -> bool {
    journal.is_none_or(|j| !j.complete) && (root_recorded || journal.is_some_and(|j| !j.entries.is_empty()))
}

/// Whether the next update finishes the app `id`, with the user journal `journal`: it is picked,
/// or a picked app brought it, and so installs it on its way.
fn finished_by_update(journal: Option<&Journal>, picks: &Picks, id: &str) -> bool {
    picks.has(id) || journal.is_some_and(|j| j.brought_by.iter().any(|by| picks.has(by)))
}

/// The picked ids `catalog` doesn't have, sorted.
pub fn unknown(catalog: &Catalog, picks: &Picks) -> Vec<String> {
    picks
        .iter()
        .filter(|id| catalog.get(id).is_none())
        .map(str::to_owned)
        .collect()
}

/// The setup a picked `app` is installed in: the one the picks name, else the one its journal
/// says the machine has. None for an app without setups, and for one with setups that neither
/// names, which nothing installs until one is picked.
pub fn picked_setup<'a>(app: &'a Folder, picks: &Picks, journal: Option<&Journal>) -> Option<&'a FolderSetup> {
    picks
        .setup(&app.id)
        .or_else(|| journal.and_then(|j| j.setup.as_deref()))
        .and_then(|id| app.setup(id))
}
