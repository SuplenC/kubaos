//! The states an action of the registry may be shown in, as its `shown_when` names them, read
//! from the files that hold them: each state's source of truth, never a command run for it.
//!
//! | State | Reads | From |
//! | --- | --- | --- |
//! | `packages.<group>` | on: the optional group is on | `/etc/kubaos/apt-groups`, else the manifest's default |
//! | `files.tidy-daily` | on: the daily Downloads tidy | `U/desktop/files/tidy-downloads` exists |
//! | `files.automount` | on: drives mount when plugged in | `U/desktop/files/no-automount` doesn't exist |
//! | `files.folder-sizes` | on: Files' Total Size column adds up folders | `U/desktop/files/no-folder-sizes` doesn't exist |
//! | `workspaces.open-where-launched` | on: apps open on the workspace they were launched from | `U/desktop/workspaces/no-open-where-launched` doesn't exist |
//! | `terminal.greeting` | on: the terminal greeting | `U/terminal/zsh/no-greeting` doesn't exist |
//! | `keyboard.mac-accents` | on: the accents on Left Alt | `U/desktop/keyboard/keyboard.toml` |
//! | `idle.keep-awake` | on: kept awake | `$XDG_RUNTIME_DIR/kubaos-keep-awake.json` |
//! | `phone.link` | on: the phone link | `U/desktop/phone/phone-link` exists |
//! | `proxy` | on: the user wants the Proxy | `$XDG_RUNTIME_DIR/kubaos-proxy.json` |
//! | `proxy.local-network` | on: the kill switch lets the local network through | `U/desktop/network/proxy.toml`, on without it |
//! | `notifications.dnd` | on: Do not disturb is on | `$XDG_RUNTIME_DIR/kubaos-dnd.json` |
//! | `power.panel-power-saving` | on: panel power saving | `U/desktop/power/power.toml` |
//! | `power.battery-notes` | on: the toasts when a sleep or a night went wrong | the same |
//! | `power.scheduler` | `kernel` or `lavd` | the same |
//! | `power.background-yields` | on: build tools and Nix's builds run at a lower priority | the same |
//! | `power.low-battery` | `power-saver`, `super-saver` or `off` | the same |
//! | `power.critical-warning` | on: the critical-battery warning | the same |
//! | `nix.unfree` | on: the user's nixpkgs takes unfree packages | `U/home/kubaos.d/nixpkgs.toml` |
//! | `kubaos.preview` | on: the home is a live preview of a KubaOS checkout | `S/kubaos/preview.json` names one |
//! | `kubaos.held` | on: a package of the user's own list is held at the version the home had | `U/home/kubaos.d/held.toml` holds one |
//! | `kubaos.suites.<name>` | on: the catalog's Suite `<name>` is installed | `U/home/kubaos.d/suites/<name>.toml` exists |
//! | `bluetooth.unnamed` | on: Bluetooth lists the devices that send no name | `S/quickshell/kubaos.json` |
//! | `wallpapers.depth` | on: the wallpaper-depth Suite cuts out the user's own pictures | `U/desktop/wallpapers/depth.toml` |
//! | `wallpapers.depth-skipped` | on: the current wallpaper is in depth's skip list | the same, and `~/.local/state/theme/wallpaper` |
//! | `wallpapers.has-depth` | on: the current wallpaper has a cut-out to turn off or on, as the lock decides it: one of KubaOS's sets whose `<name>.depth/` kept one, or a still of the user's own while the wallpaper-depth Suite is installed and depth is on, unless its run ended keeping none | `~/.local/state/theme/wallpaper`, `<name>.depth/depth.toml` beside a set's picture, the Suite's file, `U/desktop/wallpapers/depth.toml`, `depth.toml` and `source` in `~/.cache/kubaos/wallpapers/<md5 of the path>/` |
//! | `update.firmware` | on: `kubaos update` updates firmware | `U/desktop/update/no-firmware` doesn't exist |
//! | `update.bitwarden` | on: `kubaos update` moves Bitwarden desktop on within its series | `U/desktop/update/no-bitwarden` doesn't exist |
//! | `update.nix` | on: `kubaos update` moves Nix on within its minor | `U/desktop/update/no-nix` doesn't exist |
//! | `audio.noise-suppression` | on: noise suppression on the microphone | `U/desktop/audio/noise-suppression` exists |
//! | `audio.echo-cancellation` | on: echo cancellation | `U/desktop/audio/echo-cancellation` exists |
//! | `audio.takeover` | on: a headset you connect becomes the default | `U/desktop/audio/takeover` exists |
//! | `clock.weather` | on: the clock card and the bar show the weather | `U/desktop/clock/clock.toml` |
//! | `clock.bar-weather` | on: the bar's clock shows it | the same |
//! | `clock.warnings` | on: a city's weather shows its official warnings | the same |
//! | `menu.selected-text` | on: the menu offers the text highlighted in any window | the Daemon's config files merged, `U/menu/kotodama/user.toml` last; on without them |
//!
//! `U` is the user layer, `~/.config/kubaos`; `S` is `XDG_STATE_HOME`, `~/.local/state`. A state
//! whose file can't be read has no reading, and an action that names it shows whatever it declares.
//!
//! # Owns
//!
//! - The state names and what each reads as ([`values`]), reading them all ([`States::read`]), and
//!   the files they come from ([`Places::files`]).
//! - Holding the installed Suites' options, read with the states, for the Suite Items.
//!
//! # Not here
//!
//! - Which action shows in which state: `shown_when` in [`crate::registry`].
//! - Watching the files: `main.rs`.
//! - The files' formats: the crates that write them.
//! - Reading a Suite's file, and the Suite Items: [`crate::suites`].

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use kubaos_core::apt::Choices;
use kubaos_core::apt::Manifest;
use kubaos_core::apt::Switch;
use kubaos_core::held;
use kubaos_core::keyboard::settings as keyboard_settings;
use kubaos_core::preview::PreviewFile;
use kubaos_core::state::DIR_NAME as STATE_DIR;
use kubaos_core::state::HELD_FILE;
use kubaos_core::state::NIXPKGS_FILE;
use kubaos_core::state::Paths;
use kubaos_core::state::StateDir;
use kubaos_core::state::user_flake;
use kubaos_core::suites::catalog;
use kubaos_core::unfree::Setting as UnfreeSetting;
use kubaos_core::unfree::Unfree;
use kubaos_core::update::programs::Part;
use kubaos_core::update::programs::Switches;
use kubaos_core::update::record::SystemPaths;
use kubaos_core::wallpaper_depth;
use kubaos_core::wallpaper_depth::Sidecar;
use kubaos_user_layer::App;

use crate::selected_text;
use crate::suites::Installed;

/// Whether the daily Downloads tidy is on.
pub const TIDY_DAILY: &str = "files.tidy-daily";
/// Whether drives mount when plugged in.
pub const AUTOMOUNT: &str = "files.automount";
/// Whether Files' Total Size column adds up each folder.
pub const FOLDER_SIZES: &str = "files.folder-sizes";
/// Whether apps open on the workspace they were launched from.
pub const OPEN_WHERE_LAUNCHED: &str = "workspaces.open-where-launched";
/// Whether a new Ghostty window greets with fastfetch.
pub const GREETING: &str = "terminal.greeting";
/// Whether the Mac-style accents are on Left Alt.
pub const MAC_ACCENTS: &str = "keyboard.mac-accents";
/// Whether the machine is kept awake.
pub const KEEP_AWAKE: &str = "idle.keep-awake";
/// Whether the phone link is on.
pub const PHONE_LINK: &str = "phone.link";
/// Whether the user wants the Proxy on in this session.
pub const PROXY: &str = "proxy";
/// Whether the Proxy's kill switch lets the local network through.
pub const PROXY_LOCAL_NETWORK: &str = "proxy.local-network";
/// Whether Do not disturb is on, by hand or by itself.
pub const DND: &str = "notifications.dnd";
/// Whether the saver stops dim the panel.
pub const PANEL_POWER_SAVING: &str = "power.panel-power-saving";
/// Whether a toast says when a sleep or a night on battery went wrong.
pub const BATTERY_NOTES: &str = "power.battery-notes";
/// The CPU scheduler's name in the power settings.
pub const SCHEDULER: &str = "power.scheduler";
/// Whether build tools and Nix's builds yield to the desktop.
pub const BACKGROUND_YIELDS: &str = "power.background-yields";
/// Where the low-battery drop goes, or `off`.
pub const LOW_BATTERY: &str = "power.low-battery";
/// Whether the critical-battery warning is on.
pub const CRITICAL_WARNING: &str = "power.critical-warning";
/// Whether the user's nixpkgs takes unfree packages.
pub const UNFREE: &str = "nix.unfree";
/// Whether the home is a live preview of a KubaOS checkout rather than the release.
pub const PREVIEW: &str = "kubaos.preview";
/// Whether a package the state directory lists is held at the version the home had, since it
/// couldn't be built.
pub const HELD: &str = "kubaos.held";
/// Whether the control center's Bluetooth tab lists the devices in range that send no name.
pub const BLUETOOTH_UNNAMED: &str = "bluetooth.unnamed";
/// The Suite that cuts out the user's own pictures.
const DEPTH_SUITE: &str = "wallpaper-depth";
/// Whether the wallpaper-depth Suite cuts out the user's own pictures.
pub const DEPTH: &str = "wallpapers.depth";
/// Whether the current wallpaper is in wallpaper depth's skip list.
pub const DEPTH_SKIPPED: &str = "wallpapers.depth-skipped";
/// Whether the current wallpaper has a cut-out to turn off or on, as the lock decides it: one of
/// KubaOS's sets whose depth files beside it kept one, or a still of the user's own while the
/// wallpaper-depth Suite is installed and depth is on, unless the Suite's run ended keeping none.
pub const HAS_DEPTH: &str = "wallpapers.has-depth";
/// Whether `kubaos update` updates firmware through fwupd.
pub const FIRMWARE: &str = "update.firmware";
/// Whether `kubaos update` moves Bitwarden desktop to the newest release of its series.
pub const UPDATE_BITWARDEN: &str = "update.bitwarden";
/// Whether `kubaos update` moves Nix to the newest patch release of its minor.
pub const UPDATE_NIX: &str = "update.nix";

/// Whether noise suppression cleans the microphone.
pub const NOISE_SUPPRESSION: &str = "audio.noise-suppression";
/// Whether echo cancellation keeps the speakers out of the microphone.
pub const ECHO_CANCELLATION: &str = "audio.echo-cancellation";
/// Whether a headset you connect becomes the default output and input.
pub const TAKEOVER: &str = "audio.takeover";

/// Whether the clock card and the bar show the weather.
pub const WEATHER: &str = "clock.weather";
/// Whether the bar's clock shows home's weather beside the time.
pub const BAR_WEATHER: &str = "clock.bar-weather";
/// Whether a city's weather shows its official weather warnings.
pub const WARNINGS: &str = "clock.warnings";

/// Whether the Command menu offers the text highlighted in any window as it opens.
pub const SELECTED_TEXT: &str = "menu.selected-text";

/// What starts the state of an optional package group, `packages.piv`.
const PACKAGES: &str = "packages.";
/// What starts the state of a Suite of the catalog, `kubaos.suites.go`.
const SUITES: &str = "kubaos.suites.";

/// The CPU schedulers' names in the power settings, `kubaos_power::settings::CpuScheduler::ALL`'s.
const SCHEDULERS: &[&str] = &["kernel", "lavd"];
/// Where the low-battery drop may go, `kubaos_power::settings::Settings::LOW_BATTERY_STOPS`' ids,
/// then `off`.
const LOW_BATTERY_STOPS: &[&str] = &["power-saver", "super-saver", "off"];

/// What a state reads as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Values {
    /// True or false.
    Bool,
    /// One of these words.
    Words(&'static [&'static str]),
}

impl Values {
    /// Whether a state of these values may read as `reading`.
    pub fn allow(self, reading: &Reading) -> bool {
        match (self, reading) {
            (Values::Bool, Reading::Bool(_)) => true,
            (Values::Words(words), Reading::Word(word)) => words.contains(&word.as_str()),
            _ => false,
        }
    }
}

/// Do not disturb's state file in the runtime dir: `config/quickshell/services/Notifs.qml`
/// writes it.
const DND_FILE: &str = "kubaos-dnd.json";

/// The key of [`BLUETOOTH_UNNAMED`] in the shell's remembered settings.
const BLUETOOTH_UNNAMED_KEY: &str = "bluetoothUnnamed";

/// The audio switches' flag files, in the audio folder of the user layer, each on while it exists.
/// `scripts/dot-audio` owns them.
const AUDIO_FLAGS: [(&str, &str); 3] = [
    (NOISE_SUPPRESSION, "noise-suppression"),
    (ECHO_CANCELLATION, "echo-cancellation"),
    (TAKEOVER, "takeover"),
];

/// The file that turns the greeting off, in the zsh folder of the user layer.
/// `scripts/dot-greeting` owns it.
const NO_GREETING: &str = "no-greeting";

/// A state, as its file has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// On or off.
    Bool(bool),
    /// One of a few named choices.
    Word(String),
}

/// The states that could be read, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct States {
    readings: BTreeMap<String, Reading>,
    suites: Installed,
}

impl States {
    /// Every state the files at `places` hold. A few small files, read whole: cheap enough for
    /// each change to one of them, never for a keystroke.
    pub fn read(places: &Places) -> States {
        let mut states = States::default();
        states.read_packages(places);
        if let Some(config) = &places.config_home {
            states.read_user_layer(config);
            states.read_depth(&wallpaper_depth::path(config), places);
        }
        if let Some(active) = places.keep_awake.as_deref().and_then(kept_awake) {
            states.set(KEEP_AWAKE, Reading::Bool(active));
        }
        if let Some(dnd) = places.dnd.as_deref().and_then(dnd_on) {
            states.set(DND, Reading::Bool(dnd));
        }
        if let Some(wanted) = places.proxy.as_deref().and_then(proxy_wanted) {
            states.set(PROXY, Reading::Bool(wanted));
        }
        if let Some(previewing) = places.preview.as_deref().and_then(previewing) {
            states.set(PREVIEW, Reading::Bool(previewing));
        }
        if let Some(shown) = places.shell_state.as_deref().and_then(unnamed_shown) {
            states.set(BLUETOOTH_UNNAMED, Reading::Bool(shown));
        }
        if let Some(on) = selected_text::setting::read_merged(&places.menu_config) {
            states.set(SELECTED_TEXT, Reading::Bool(on));
        }
        states
    }

    /// The state `name`, `None` when it couldn't be read.
    pub fn get(&self, name: &str) -> Option<&Reading> {
        self.readings.get(name)
    }

    /// The Suites of the catalog that are installed, with their options.
    pub fn suites(&self) -> &Installed {
        &self.suites
    }

    /// These states with `suites` installed, and each Suite's state read from them.
    #[must_use]
    pub fn with_suites(mut self, suites: Installed) -> Self {
        self.set_suites(suites);
        self
    }

    /// These states with `name` read as `reading`.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, reading: Reading) -> Self {
        self.readings.insert(name.into(), reading);
        self
    }

    fn set(&mut self, name: impl Into<String>, reading: Reading) {
        self.readings.insert(name.into(), reading);
    }

    /// Holds `suites` and reads each catalog Suite's state from them; a Suite whose file doesn't
    /// read has no reading.
    fn set_suites(&mut self, suites: Installed) {
        for suite in catalog::all() {
            let name = format!("{SUITES}{}", suite.name);
            match suites.is_installed(suite.name) {
                Some(installed) => self.set(name, Reading::Bool(installed)),
                None => {
                    self.readings.remove(&name);
                }
            }
        }
        self.suites = suites;
    }

    /// Depth's switch from its `settings`, and whether they skip the current wallpaper, as the
    /// theme records it, and whether it has a cut-out at all. None reads while the settings don't,
    /// and the last two not while the record doesn't.
    fn read_depth(&mut self, settings: &Path, places: &Places) {
        let Ok(depth) = wallpaper_depth::Settings::load(settings) else {
            return;
        };
        self.set(DEPTH, Reading::Bool(depth.enabled));
        if let Some(Ok(current)) = places.wallpaper.as_deref().map(wallpaper_depth::current_wallpaper) {
            let skipped = current.as_deref().is_some_and(|picture| depth.skips(picture));
            self.set(DEPTH_SKIPPED, Reading::Bool(skipped));
            let has = current
                .as_deref()
                .is_some_and(|picture| self.has_depth(picture, &depth, places));
            self.set(HAS_DEPTH, Reading::Bool(has));
        }
    }

    /// Whether `picture` has a cut-out to turn off or on, as `HAS_DEPTH` says and the lock decides
    /// it (`depth.js`, `layers`). One of KubaOS's sets has only the depth files beside it, and one
    /// of the user's own only the Suite's folder: a run not ended yet counts, its cut-out on its
    /// way, and one that ended with no `depth.toml`, its `source` alone, kept nothing.
    fn has_depth(&self, picture: &Path, depth: &wallpaper_depth::Settings, places: &Places) -> bool {
        if picture.starts_with(&places.wallpaper_sets) {
            return wallpaper_depth::sidecar(&wallpaper_depth::shipped_folder(picture)) == Sidecar::CutOut;
        }
        self.suites.is_installed(DEPTH_SUITE) == Some(true)
            && depth.enabled
            && !wallpaper_depth::is_video(picture)
            && places.home.as_deref().is_none_or(|home| {
                let own = wallpaper_depth::own_folder(home, picture);
                match wallpaper_depth::sidecar(&own) {
                    Sidecar::CutOut => true,
                    Sidecar::NoCutOut => false,
                    Sidecar::Missing => !own.join(wallpaper_depth::SOURCE_FILE).exists(),
                }
            })
    }

    /// Each optional group the manifest lists, on or off by the user's choice or its default, and
    /// each group the user chose that the manifest can't tell about.
    fn read_packages(&mut self, places: &Places) {
        let choices = match fs::read_to_string(&places.apt_choices) {
            Ok(text) => Choices::parse(&text),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Choices::default(),
            Err(_) => return,
        };
        for (group, switch) in choices.iter() {
            self.set(format!("{PACKAGES}{group}"), Reading::Bool(switch == Switch::On));
        }
        let Ok(Some(manifest)) = Manifest::read(&places.apt_manifest) else {
            return;
        };
        for group in manifest.groups().iter().filter(|group| group.optional.is_some()) {
            self.set(
                format!("{PACKAGES}{}", group.name),
                Reading::Bool(group.enabled(&choices)),
            );
        }
    }

    fn read_user_layer(&mut self, config: &Path) {
        let files = Files::new(config);
        self.set(TIDY_DAILY, Reading::Bool(files.tidy.daily()));
        self.set(AUTOMOUNT, Reading::Bool(files.automount.automount()));
        self.set(FOLDER_SIZES, Reading::Bool(files.folder_sizes.is_on()));
        self.set(OPEN_WHERE_LAUNCHED, Reading::Bool(files.launches.open_where_launched()));
        self.set(GREETING, Reading::Bool(!files.no_greeting.exists()));
        self.set(PHONE_LINK, Reading::Bool(files.phone.is_on()));
        self.set(FIRMWARE, Reading::Bool(files.updates.is_on(Part::Firmware)));
        self.set(UPDATE_BITWARDEN, Reading::Bool(files.updates.is_on(Part::Bitwarden)));
        self.set(UPDATE_NIX, Reading::Bool(files.updates.is_on(Part::Nix)));
        for (state, flag) in AUDIO_FLAGS {
            self.set(state, Reading::Bool(files.audio.join(flag).exists()));
        }
        if let Ok(keyboard) = keyboard_settings::Settings::load(&files.keyboard) {
            self.set(MAC_ACCENTS, Reading::Bool(keyboard.mac_accents));
        }
        if let Ok(clock) = kubaos_clock::settings::Settings::load(&files.clock) {
            self.set(WEATHER, Reading::Bool(clock.weather));
            self.set(BAR_WEATHER, Reading::Bool(clock.bar_weather));
            self.set(WARNINGS, Reading::Bool(clock.warnings));
        }
        if let Ok(power) = kubaos_power::settings::Settings::load(&files.power) {
            self.set(PANEL_POWER_SAVING, Reading::Bool(power.panel_power_saving));
            self.set(BATTERY_NOTES, Reading::Bool(power.battery_notes));
            self.set(SCHEDULER, Reading::Word(power.scheduler.name().to_owned()));
            self.set(BACKGROUND_YIELDS, Reading::Bool(power.background_yields));
            let low_battery = power.low_battery_stop.map_or("off", |stop| stop.id());
            self.set(LOW_BATTERY, Reading::Word(low_battery.to_owned()));
            self.set(CRITICAL_WARNING, Reading::Bool(power.critical_warning.is_some()));
        }
        self.set_suites(Installed::read(&StateDir::new(&files.state_dir)));
        if let Ok(unfree) = UnfreeSetting::read(&files.state_dir) {
            self.set(UNFREE, Reading::Bool(unfree == Unfree::Allowed));
        }
        if let Ok(holds) = held::read(&StateDir::new(&files.state_dir)) {
            self.set(HELD, Reading::Bool(!holds.is_empty()));
        }
        if let Ok(allowed) = kubaos_proxy::profile::local_network_allowed(&files.network) {
            self.set(PROXY_LOCAL_NETWORK, Reading::Bool(allowed));
        }
    }
}

/// What the state `name` reads as; `None` for a name that is no state.
pub fn values(name: &str) -> Option<Values> {
    match name {
        SCHEDULER => Some(Values::Words(SCHEDULERS)),
        LOW_BATTERY => Some(Values::Words(LOW_BATTERY_STOPS)),
        TIDY_DAILY | AUTOMOUNT | FOLDER_SIZES | OPEN_WHERE_LAUNCHED | GREETING | MAC_ACCENTS | KEEP_AWAKE
        | PHONE_LINK | PROXY | PROXY_LOCAL_NETWORK | DND | PANEL_POWER_SAVING | CRITICAL_WARNING | BATTERY_NOTES
        | BACKGROUND_YIELDS | UNFREE | PREVIEW | HELD | BLUETOOTH_UNNAMED | DEPTH | DEPTH_SKIPPED | HAS_DEPTH
        | FIRMWARE | UPDATE_BITWARDEN | UPDATE_NIX | NOISE_SUPPRESSION | ECHO_CANCELLATION | TAKEOVER
        | SELECTED_TEXT | WEATHER | BAR_WEATHER | WARNINGS => Some(Values::Bool),
        _ if name.strip_prefix(PACKAGES).is_some_and(|group| !group.is_empty()) => Some(Values::Bool),
        _ if name.strip_prefix(SUITES).and_then(catalog::find).is_some() => Some(Values::Bool),
        _ => None,
    }
}

/// Where the states are read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// `/etc/kubaos/apt-groups`, the user's choices of optional package groups.
    pub apt_choices: PathBuf,
    /// The installed release's package manifest, with each optional group's default.
    pub apt_manifest: PathBuf,
    /// `XDG_CONFIG_HOME`, else `~/.config`: the user layer's settings.
    pub config_home: Option<PathBuf>,
    /// Keep awake's state file in the runtime dir.
    pub keep_awake: Option<PathBuf>,
    /// The Proxy's state file in the runtime dir.
    pub proxy: Option<PathBuf>,
    /// Do not disturb's state file in the runtime dir, which the shell writes.
    pub dnd: Option<PathBuf>,
    /// The live preview's record, `~/.local/state/kubaos/preview.json`.
    pub preview: Option<PathBuf>,
    /// What the shell's panels remember, `~/.local/state/quickshell/kubaos.json`.
    pub shell_state: Option<PathBuf>,
    /// The theme's record of the current wallpaper, `~/.local/state/theme/wallpaper`.
    pub wallpaper: Option<PathBuf>,
    /// The home, under which the wallpaper-depth Suite makes the depth of the user's own pictures.
    pub home: Option<PathBuf>,
    /// The folder of KubaOS's sets, whose pictures carry their depth beside them.
    pub wallpaper_sets: PathBuf,
    /// The Command menu Daemon's config folders, least important first, whose files merge into
    /// what the menu does with the Selected text; the user layer's `user.toml` is linked into the
    /// last.
    pub menu_config: Vec<PathBuf>,
}

impl Places {
    /// The places of this machine and session.
    pub fn from_env() -> Places {
        let machine = SystemPaths::from_env();
        let home = std::env::var_os("HOME")
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        Places {
            apt_choices: machine.apt_choices(),
            apt_manifest: machine.manifest(),
            config_home: kubaos_user_layer::config_home(),
            keep_awake: kubaos_idle::runtime_dir().map(|runtime| kubaos_idle::awake::path(&runtime)),
            proxy: kubaos_proxy::paths::Paths::from_env().map(|paths| paths.shell()),
            dnd: kubaos_idle::runtime_dir().map(|runtime| runtime.join(DND_FILE)),
            preview: Paths::from_env().ok().map(|paths| paths.preview()),
            shell_state: Paths::from_env().ok().map(|paths| paths.shell_state()),
            wallpaper: home.as_deref().map(wallpaper_depth::wallpaper_file),
            home,
            wallpaper_sets: wallpaper_depth::sets_dir(),
            menu_config: selected_text::setting::daemon_dirs(),
        }
    }

    /// The folders whose `*.toml` files a state is read from, any of them, so one made after the
    /// watch starts reads the states again too: the Daemon's config folders.
    pub fn folders(&self) -> Vec<PathBuf> {
        self.menu_config.clone()
    }

    /// The folder of the depth the wallpaper-depth Suite makes, a folder for each of the user's
    /// own pictures, whose `depth.toml` and `source` say whether the current one has a cut-out:
    /// none without a home.
    pub fn own_depth(&self) -> Option<PathBuf> {
        self.home.as_deref().map(wallpaper_depth::own_depth_dir)
    }

    /// Every file a state is read from, so a change to any of them reads the states again.
    pub fn files(&self) -> Vec<PathBuf> {
        let mut files = vec![self.apt_choices.clone(), self.apt_manifest.clone()];
        if let Some(config) = &self.config_home {
            let user_layer = Files::new(config);
            files.extend([
                user_layer.tidy.path().to_path_buf(),
                user_layer.automount.path().to_path_buf(),
                user_layer.folder_sizes.path().to_path_buf(),
                user_layer.launches.path().to_path_buf(),
                user_layer.no_greeting,
                user_layer.phone.path().to_path_buf(),
                user_layer.updates.path(Part::Firmware),
                user_layer.updates.path(Part::Bitwarden),
                user_layer.updates.path(Part::Nix),
                user_layer.keyboard,
                user_layer.clock,
                user_layer.power,
                user_layer.state_dir.join(NIXPKGS_FILE),
                user_layer.state_dir.join(HELD_FILE),
                user_layer.network.join(kubaos_proxy::paths::PROFILE),
                user_layer.menu,
                wallpaper_depth::path(config),
            ]);
            files.extend(AUDIO_FLAGS.map(|(_, flag)| user_layer.audio.join(flag)));
            let state_dir = StateDir::new(&user_layer.state_dir);
            files.extend(catalog::all().map(|suite| state_dir.suite_file(suite.name)));
        }
        files.extend(
            self.keep_awake
                .iter()
                .chain(&self.proxy)
                .chain(&self.dnd)
                .chain(&self.preview)
                .chain(&self.shell_state)
                .chain(&self.wallpaper)
                .cloned(),
        );
        files
    }
}

/// The user layer's files the states come from.
struct Files {
    tidy: kubaos_files::tidy::Setting,
    automount: kubaos_automount::settings::Settings,
    folder_sizes: kubaos_files::folder_sizes::Setting,
    launches: kubaos_launches::settings::Settings,
    no_greeting: PathBuf,
    phone: kubaos_phone::setting::Setting,
    /// The switches of the update's parts: Bitwarden, Nix and firmware, `U/desktop/update`.
    updates: Switches,
    keyboard: PathBuf,
    /// The clock's settings, with the weather's.
    clock: PathBuf,
    power: PathBuf,
    /// The user flake's state directory, `U/home/kubaos.d`.
    state_dir: PathBuf,
    /// The network folder, `U/desktop/network`, with the Proxy's profile.
    network: PathBuf,
    /// The audio folder, `U/desktop/audio`, with the audio switches' flag files.
    audio: PathBuf,
    /// The Command menu's settings, `U/menu/kotodama/user.toml`.
    menu: PathBuf,
}

impl Files {
    fn new(config: &Path) -> Files {
        Files {
            tidy: kubaos_files::tidy::Setting::new(config),
            automount: kubaos_automount::settings::Settings::new(config),
            folder_sizes: kubaos_files::folder_sizes::Setting::new(config),
            launches: kubaos_launches::settings::Settings::new(config),
            no_greeting: kubaos_user_layer::dir(config, App::Zsh).join(NO_GREETING),
            phone: kubaos_phone::setting::Setting::new(config),
            updates: Switches::new(config),
            keyboard: keyboard_settings::path(config),
            clock: kubaos_user_layer::dir(config, App::Clock).join(kubaos_clock::settings::FILE),
            power: kubaos_user_layer::dir(config, App::Power).join(kubaos_power::settings::FILE),
            state_dir: user_flake(config).join(STATE_DIR),
            network: kubaos_user_layer::dir(config, App::Network),
            audio: kubaos_user_layer::dir(config, App::Audio),
            menu: selected_text::setting::path_in(config),
        }
    }
}

/// Whether keep awake's state file says it holds: not without the file, as `kubaos-idle` writes it
/// only once kept awake; `None` when it doesn't read.
fn kept_awake(file: &Path) -> Option<bool> {
    match fs::read_to_string(file) {
        Ok(text) => serde_json::from_str::<kubaos_idle::awake::State>(&text)
            .ok()
            .map(|state| state.active),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Some(false),
        Err(_) => None,
    }
}

/// Whether Do not disturb's state file says it is on; `None` when it doesn't read, as while the
/// shell isn't running, which writes it at its start.
fn dnd_on(file: &Path) -> Option<bool> {
    let text = fs::read_to_string(file).ok()?;
    let state: serde_json::Value = serde_json::from_str(&text).ok()?;
    state.get("on")?.as_bool()
}

/// Whether the Proxy's state file says the user wants it on; `None` when it doesn't read.
fn proxy_wanted(file: &Path) -> Option<bool> {
    let text = fs::read_to_string(file).ok()?;
    let status: serde_json::Value = serde_json::from_str(&text).ok()?;
    status.get("wanted")?.as_bool()
}

/// Whether the preview file names a live preview: not while it is empty or missing, as on the
/// release; `None` when it doesn't read.
fn previewing(file: &Path) -> Option<bool> {
    PreviewFile::new(file).read().ok().map(|preview| preview.is_some())
}

/// Whether the shell's remembered settings list the unnamed Bluetooth devices: not without the
/// file or the key, the shell's default, as the shell writes the file at its first start and the
/// key at its first change; `None` when it doesn't read.
fn unnamed_shown(file: &Path) -> Option<bool> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Some(false),
        Err(_) => return None,
    };
    let state: serde_json::Value = serde_json::from_str(&text).ok()?;
    match state.get(BLUETOOTH_UNNAMED_KEY) {
        None => Some(false),
        Some(value) => value.as_bool(),
    }
}

#[cfg(test)]
mod tests;
