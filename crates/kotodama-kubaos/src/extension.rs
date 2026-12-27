//! What the Extension offers and does, apart from the protocol loop: its
//! Items, from the registry and the toggles, and what running each Action
//! comes to.
//!
//! # Owns
//!
//! - Which Items there are under the current config, `hide` and the states applied, and what the
//!   update check changes in the update actions.
//! - Sending a run to the registry, a toggle, an audio device, a keyboard Item, a wallpaper set, a
//!   user folder, a desk position, a drive, a Suite, an app of the Apps catalog, an idle setting or
//!   Keep awake, a shell setting, a setting of the Selected text or its Reading, a counter, the
//!   power stop's status, the CPU scheduler's or the Proxy's, an app's start on login, or the
//!   weather's home city.
//!
//! # Not here
//!
//! - Reading the config: [`crate::registry`]. Reading the states: [`crate::states`]. The toggles:
//!   [`crate::toggles`]. The keyboard layouts: [`crate::keyboard`]. The wallpaper sets:
//!   [`crate::wallpapers`]. The user folders: [`crate::files`]. The desk positions:
//!   [`crate::desk`]. The drives: [`crate::drives`]. The Suites: [`crate::suites`]. The apps and
//!   their Jobs: [`crate::apps`]. The idle settings: [`crate::idle`]. The counters:
//!   [`crate::counters`]. The shell's settings: [`crate::shell`]. The Selected text's:
//!   [`crate::selected_text`]. The power stop's status and the CPU scheduler's: [`crate::power`].
//!   The Proxy's status: [`crate::proxy`]. The startup apps: [`crate::startup`]. The home city:
//!   [`crate::weather`].
//! - The protocol loop and sending messages: `main.rs`.

use std::collections::BTreeMap;

use kotodama_extension::Chain;
use kotodama_protocol::Item;
use kotodama_protocol::ItemRef;
use kotodama_protocol::Job;
use kotodama_protocol::Table;
use kotodama_protocol::View;
use kubaos_power::live::Now;
use kubaos_power::machine::Machine;
use kubaos_power::report::Drain;
use kubaos_power::settings::Settings as PowerSettings;

use crate::apps;
use crate::apps::AppJobs;
use crate::apps::Apps;
use crate::apps::Heard;
use crate::apps::Reporter;
use crate::bus::Bus;
use crate::counters;
use crate::counters::CounterList;
use crate::desk;
use crate::desk::Desk;
use crate::drives;
use crate::drives::Drives;
use crate::files;
use crate::files::UserFolders;
use crate::idle;
use crate::keyboard;
use crate::keyboard::Keyboards;
use crate::power;
use crate::proxy;
use crate::registry;
use crate::registry::Registry;
use crate::run::Runner;
use crate::selected_text;
use crate::selected_text::show;
use crate::shell;
use crate::startup;
use crate::states;
use crate::states::States;
use crate::suites;
use crate::time_keeping;
use crate::time_keeping::Things;
use crate::toggles;
use crate::toggles::Ran;
use crate::toggles::Toggle;
use crate::updates::Pending;
use crate::wallpapers;
use crate::wallpapers::WallpaperSets;
use crate::weather;
use crate::weather::Answer;
use crate::weather::HomeCities;

/// The Extension's state: the registry its config holds, and what it runs
/// things with.
#[derive(Debug)]
pub struct Extension<B, R> {
    registry: Registry,
    pending: Pending,
    keyboards: Keyboards,
    wallpapers: WallpaperSets,
    folders: UserFolders,
    desk: Desk,
    drives: Drives,
    counters: CounterList,
    things: Things,
    states: States,
    apps: Apps,
    app_jobs: AppJobs,
    home_cities: HomeCities,
    bus: B,
    runner: R,
}

impl<B: Bus, R: Runner> Extension<B, R> {
    /// An Extension with no config yet: the toggles alone.
    pub fn new(bus: B, runner: R) -> Self {
        Extension {
            registry: Registry::default(),
            pending: Pending::default(),
            keyboards: Keyboards::default(),
            wallpapers: WallpaperSets::default(),
            folders: UserFolders::default(),
            desk: Desk::default(),
            drives: Drives::default(),
            counters: CounterList::default(),
            things: Things::default(),
            states: States::default(),
            apps: Apps::default(),
            app_jobs: AppJobs::default(),
            home_cities: HomeCities::default(),
            bus,
            runner,
        }
    }

    /// Takes the Extension's config table, as the Daemon sends it; what is
    /// wrong with it comes back, one problem a line.
    pub fn configure(&mut self, config: &Table) -> Vec<String> {
        let reserved: Vec<String> = toggles::ids()
            .into_iter()
            .chain(keyboard::ids())
            .chain(idle::ids())
            .chain(counters::ids())
            .chain(shell::ids())
            .chain(selected_text::ids())
            .chain(power::ids())
            .chain(proxy::ids())
            .chain(weather::ids())
            .map(str::to_owned)
            .chain(suites::ids())
            .chain(self.apps.ids())
            .collect();
        let reserved: Vec<&str> = reserved.iter().map(String::as_str).collect();
        let (registry, problems) = Registry::from_config(config, &reserved);
        self.registry = registry;
        problems
    }

    /// Takes what the update check found waiting.
    pub fn set_pending(&mut self, pending: Pending) {
        self.pending = pending;
    }

    /// Takes the keyboard layouts, as the user's settings or `/etc/default/keyboard` now have them.
    pub fn set_keyboards(&mut self, keyboards: Keyboards) {
        self.keyboards = keyboards;
    }

    /// Takes the wallpaper sets, as the sets file now shows them.
    pub fn set_wallpaper_sets(&mut self, wallpapers: WallpaperSets) {
        self.wallpapers = wallpapers;
    }

    /// Takes the user folders, as they are on disk now.
    pub fn set_user_folders(&mut self, folders: UserFolders) {
        self.folders = folders;
    }

    /// Takes the mounted drives, as the drives file now lists them.
    pub fn set_drives(&mut self, drives: Drives) {
        self.drives = drives;
    }

    /// Takes the counters, as their file now has them.
    pub fn set_counters(&mut self, counters: CounterList) {
        self.counters = counters;
    }

    /// Takes the things the clock keeps, as their file and its settings now have them.
    pub fn set_things(&mut self, things: Things) {
        self.things = things;
    }

    /// The self-filtering View `view` as `text` reads, when it is one of the Extension's.
    pub fn filter_view(&mut self, view: &str, text: &str) -> Option<View> {
        self.counters
            .filter(view, text)
            .or_else(|| self.home_cities.filter(view, text))
    }

    /// Takes the home cities' settings, time zone and searcher.
    pub fn set_home_cities(&mut self, home_cities: HomeCities) {
        self.home_cities = home_cities;
    }

    /// Takes the city search's `answer` for `words`: the home city list again, when it still
    /// reads them.
    pub fn found_cities(&mut self, words: &str, answer: Answer) -> Option<View> {
        self.home_cities.found(words, answer)
    }

    /// Takes the desk positions, as Hyprland's screens file now lists them.
    pub fn set_desk(&mut self, desk: Desk) {
        self.desk = desk;
    }

    /// Takes the apps of the Apps catalog, as the machine now has them.
    pub fn set_apps(&mut self, apps: Apps) {
        self.apps = apps;
    }

    /// Sends what the apps' Jobs' programs do to `reporter`, which hands it back to
    /// [`Extension::heard`].
    pub fn set_reporter(&mut self, reporter: Reporter) {
        self.app_jobs = AppJobs::new(reporter);
    }

    /// The app Job as `heard` leaves it, when that changes what it shows: always at its end.
    pub fn heard(&mut self, heard: Heard) -> Option<Job> {
        self.app_jobs.heard(heard)
    }

    /// Takes the states the actions are shown in, as their files now have them.
    pub fn set_states(&mut self, states: States) {
        self.states = states;
    }

    /// The Items to index: the actions the states show, the toggles, the idle settings, the
    /// counters, the shell's, the Selected text's as its state shows them, the home city, the power
    /// stop's, the
    /// CPU scheduler's and the Proxy's status, the Suites, the apps, the keyboard Items, the
    /// wallpaper sets, the user folders, the desk positions and the drives `hide` leaves in,
    /// the update actions as the update check has them.
    pub fn items(&self) -> impl Iterator<Item = Item> + '_ {
        let toggles = Toggle::ALL
            .into_iter()
            .filter(|toggle| !self.registry.hides(toggle.id()))
            .map(Toggle::item);
        let keyboards = self
            .keyboards
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let wallpapers = self
            .wallpapers
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let folders = self
            .folders
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let desk = self
            .desk
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let drives = self
            .drives
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let suites = self
            .states
            .suites()
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let apps = self
            .apps
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let idle = idle::items().into_iter().filter(|item| !self.registry.hides(&item.id));
        let counters = self
            .counters
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let things = self
            .things
            .items()
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let shell = shell::items().into_iter().filter(|item| !self.registry.hides(&item.id));
        let selected_text = selected_text::items(self.states.get(states::SELECTED_TEXT))
            .into_iter()
            .filter(|item| !self.registry.hides(&item.id));
        let home_city = std::iter::once(self.home_cities.item()).filter(|item| !self.registry.hides(&item.id));
        let power = [
            power::item(),
            power::scheduler_item(),
            power::drain_item(),
            proxy::item(),
        ]
        .into_iter()
        .filter(|item| !self.registry.hides(&item.id));
        self.registry
            .items(&self.states)
            .filter_map(|item| self.pending.apply(item))
            .chain(toggles)
            .chain(idle)
            .chain(counters)
            .chain(things)
            .chain(shell)
            .chain(selected_text)
            .chain(home_city)
            .chain(power)
            .chain(suites)
            .chain(apps)
            .chain(keyboards)
            .chain(wallpapers)
            .chain(folders)
            .chain(desk)
            .chain(drives)
    }

    /// Runs `action` on `item`; an error is what the user reads.
    ///
    /// # Errors
    ///
    /// When there is no such Item or Action, or running it failed.
    pub fn run(&mut self, action: &str, item: &ItemRef, arguments: &BTreeMap<String, String>) -> Result<Ran, String> {
        let unknown = || format!("`{}` has no Action `{action}`", item.id);
        match item.kind.name() {
            registry::KIND if action == registry::RUN => {
                let command = self.registry.command(&item.id, arguments).ok_or_else(unknown)?;
                self.runner
                    .launch(&command.argv, command.delay)
                    .map_err(|err| Chain(&err).to_string())?;
                Ok(Ran::Close)
            }
            toggles::KIND => {
                let toggle = Toggle::from_id(&item.id)
                    .filter(|toggle| !self.registry.hides(toggle.id()))
                    .ok_or_else(unknown)?;
                toggle.run(action, arguments, &mut self.bus, &self.runner)
            }
            toggles::DEVICE_KIND if action == toggles::USE => toggles::use_device(&item.id, &self.runner),
            keyboard::KIND if !self.registry.hides(&item.id) => {
                self.keyboards.run(&item.id, action, arguments, &self.runner)
            }
            wallpapers::KIND if !self.registry.hides(&item.id) => self.wallpapers.run(&item.id, action, &self.runner),
            files::KIND if !self.registry.hides(&item.id) => self.folders.run(&item.id, action, &self.runner),
            desk::KIND if !self.registry.hides(&item.id) => self.desk.run(&item.id, action, arguments, &self.runner),
            drives::KIND if !self.registry.hides(&item.id) => self.drives.run(&item.id, action, &self.runner),
            suites::KIND if !self.registry.hides(&item.id) => {
                self.states
                    .suites()
                    .run(&item.id, action, arguments, self.registry.terminal(), &self.runner)
            }
            apps::KIND if !self.registry.hides(&item.id) => self
                .app_jobs
                .start(&self.apps, &item.id, action, &self.runner)
                .map(Ran::Job),
            idle::KIND if action == idle::CHOOSE && !self.registry.hides(&item.id) => {
                idle::run(&item.id, arguments, &idle_settings(), &self.runner)
            }
            idle::CHOICE_KIND => idle::choose(&item.id, action, &self.runner),
            idle::KEEP_AWAKE_KIND if action == idle::KEEP && !self.registry.hides(&item.id) => {
                idle::keep_awake(&item.id, arguments, &self.runner)
            }
            counters::NEW_KIND if action == counters::CREATE && !self.registry.hides(&item.id) => {
                self.counters.create(arguments, &self.runner)
            }
            counters::KIND if !self.registry.hides(&item.id) => {
                self.counters.run(&item.id, action, arguments, &self.runner)
            }
            counters::RESET_KIND => self.counters.choose(&item.id, action, arguments, &self.runner),
            time_keeping::THING_KIND if !self.registry.hides(&item.id) => {
                self.things.run(&item.id, action, &self.runner)
            }
            shell::KIND if !self.registry.hides(&item.id) => {
                let file = shell::path().ok_or("There's no home folder to keep the setting in")?;
                shell::run(&item.id, action, &file)
            }
            selected_text::KIND if !self.registry.hides(&item.id) => {
                let file = selected_text::setting::path().ok_or("There's no home folder to keep the setting in")?;
                selected_text::run(
                    &item.id,
                    action,
                    arguments,
                    &file,
                    &selected_text::setting::daemon_dirs(),
                )
            }
            power::KIND if action == power::SHOW && !self.registry.hides(&item.id) => {
                Ok(Ran::Push(power::view(&power_now())))
            }
            power::SCHEDULER_KIND if action == power::SHOW && !self.registry.hides(&item.id) => {
                let (settings, _) = power_settings();
                Ok(Ran::Push(power::scheduler_view(&kubaos_power::live::scheduler(
                    &settings,
                    &Machine::real(),
                ))))
            }
            power::DRAIN_KIND if action == power::SHOW && !self.registry.hides(&item.id) => {
                Ok(Ran::Push(power::drain_view(&Drain::now(
                    &Machine::real(),
                    kubaos_power::live::stop().title(),
                    kubaos_power::history::path().as_deref(),
                    kubaos_power::history::now(),
                    &mut std::thread::sleep,
                ))))
            }
            proxy::KIND if action == proxy::SHOW && !self.registry.hides(&item.id) => {
                Ok(Ran::Push(proxy::view(&proxy::now())))
            }
            weather::KIND if action == weather::PICK && !self.registry.hides(&item.id) => Ok(self.home_cities.open()),
            weather::CHOICE_KIND => self.home_cities.choose(&item.id, action),
            "file" | "folder" if item.id == show::READING => show::run(action, &item.kind, &self.runner),
            _ if startup::is_action(action) => startup::run(action, &item.kind, &self.runner),
            _ => Err(unknown()),
        }
    }
}

/// The idle settings as the file has them now, which a choice list marks; read at each list, not
/// watched, as only the list shows them. A file that doesn't read marks KubaOS's defaults.
fn idle_settings() -> kubaos_idle::settings::Settings {
    kubaos_idle::settings::path()
        .and_then(|path| kubaos_idle::settings::Settings::load(&path).ok())
        .unwrap_or_default()
}

/// The power stop now, under the settings as the file has them; a file that doesn't read is
/// KubaOS's defaults, and the View's title says why.
fn power_now() -> Now {
    let (settings, problem) = power_settings();
    kubaos_power::live::read(&settings, problem.as_deref(), &Machine::real())
}

/// The power settings as the file has them, or KubaOS's defaults and why.
fn power_settings() -> (PowerSettings, Option<String>) {
    match kubaos_power::settings::path().map(|path| PowerSettings::load(&path)) {
        Some(Ok(settings)) => (settings, None),
        Some(Err(err)) => (PowerSettings::default(), Some(Chain(&err).to_string())),
        None => (PowerSettings::default(), None),
    }
}

#[cfg(test)]
mod tests;
