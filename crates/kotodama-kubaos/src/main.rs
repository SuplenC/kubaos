//! The KubaOS Extension's protocol loop, and with `layouts` the "Add a keyboard layout" app's: each
//! config the Daemon sends makes the Items over, sending only the ones that changed, and so does
//! each change the update check writes, each change to the keyboard layouts, to the wallpaper sets
//! file, to Hyprland's screens file, to the drives file and to a file a state of the actions is
//! read from, to the counters' file and to the time-keeping file; each config also reads the user
//! folders, the states and the clock's things again; each run is answered with its outcome, after
//! the View it pushes or pops. Each keystroke in a View that filters itself is answered with the
//! View again, and the home city list again when the city search answers. Each Live query is
//! answered at once, with a monitor answer, processes to stop, a timer, alarm or countdown read
//! from it, a date answer, or nothing. Each Selected text is answered
//! with "Show in Files" once the disk shows its path is there, or with nothing. The apps the
//! startup Actions are offered on are sent at the start, at each config and at each change to an
//! autostart entry or an app's desktop file. An app Job is sent as it starts, at each step and at
//! its end. The apps of the Apps catalog are read off the loop at the start, at each config and at
//! each change to their files, or at a Job's end when those can't be watched.
//!
//! # Owns
//!
//! - The loop, logging the config's problems, and turning what a run came to into messages.
//! - Watching the update check's file, the counters' file, the time-keeping file, the keyboard
//!   settings and `/etc/default/keyboard`, the wallpaper sets file, Hyprland's screens file, the
//!   drives file and the states' files, the autostart folders and the apps' folders, and dpkg's
//!   database, the picks and `packages.toml` for the Apps catalog.
//!
//! # Not here
//!
//! - The Items and the runs: the library's modules.

use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

use jiff::Zoned;
use kotodama_extension::Connection;
use kotodama_extension::Event;
use kotodama_extension::SentItems;
use kotodama_extension::SentStatus;
use kotodama_extension::Writer;
use kotodama_extension::config;
use kotodama_extension::watch::RecursiveMode;
use kotodama_extension::watch::Watcher;
use kotodama_kubaos::apps::AppFiles;
use kotodama_kubaos::apps::Apps;
use kotodama_kubaos::apps::AppsReader;
use kotodama_kubaos::apps::Heard;
use kotodama_kubaos::apps::Reporter;
use kotodama_kubaos::bus::SystemBus;
use kotodama_kubaos::clock;
use kotodama_kubaos::clock::Dates;
use kotodama_kubaos::counters;
use kotodama_kubaos::counters::CounterList;
use kotodama_kubaos::desk;
use kotodama_kubaos::desk::Desk;
use kotodama_kubaos::drives;
use kotodama_kubaos::drives::Drives;
use kotodama_kubaos::extension::Extension;
use kotodama_kubaos::files::UserFolders;
use kotodama_kubaos::keyboard::Keyboards;
use kotodama_kubaos::layouts::LayoutsApp;
use kotodama_kubaos::run::Programs;
use kotodama_kubaos::selected_text::show;
use kotodama_kubaos::selected_text::show::Checks;
use kotodama_kubaos::startup::StartupApps;
use kotodama_kubaos::states::Places;
use kotodama_kubaos::states::States;
use kotodama_kubaos::sysmon;
use kotodama_kubaos::sysmon::Monitor;
use kotodama_kubaos::time_keeping;
use kotodama_kubaos::time_keeping::Readings;
use kotodama_kubaos::time_keeping::Things;
use kotodama_kubaos::toggles::Ran;
use kotodama_kubaos::updates;
use kotodama_kubaos::updates::Pending;
use kotodama_kubaos::wallpapers;
use kotodama_kubaos::wallpapers::WallpaperSets;
use kotodama_kubaos::watched;
use kotodama_kubaos::weather::Answer;
use kotodama_kubaos::weather::HomeCities;
use kotodama_kubaos::weather::Searcher;
use kotodama_protocol::Clipboard;
use kotodama_protocol::Error;
use kotodama_protocol::FromExtension;
use kotodama_protocol::JobState;
use kotodama_protocol::LiveResult;
use kotodama_protocol::Outcome;
use kotodama_protocol::Reading;
use kotodama_protocol::ToExtension;
use kubaos_clock::settings as clock_settings;
use kubaos_core::autostart::Dirs as AutostartDirs;
use kubaos_core::keyboard;
use kubaos_core::keyboard::settings as keyboard_settings;
use kubaos_core::wallpaper_depth;
use kubaos_sysmon::processes;
use kubaos_sysmon::serve;
use kubaos_weather::fetch::Curl;
use kubaos_weather::fetch::Fetch;

/// How long the update check's folder stays quiet before its file is read:
/// the check writes it through a temporary file and a rename.
const SETTLE: Duration = Duration::from_millis(200);
/// How long the Apps catalog's files stay quiet before the apps are read: apt rewrites dpkg's
/// database at each package, and the read runs `dpkg-query`, so it waits for the run's end.
const APPS_SETTLE: Duration = Duration::from_secs(1);

/// What the watches send the loop.
enum Own {
    /// The update check's file changed.
    Pending(Pending),
    /// The keyboard settings or `/etc/default/keyboard` changed.
    Keyboards(Keyboards),
    /// The wallpaper sets file changed.
    WallpaperSets(WallpaperSets),
    /// The drives file changed.
    Drives(Drives),
    /// Hyprland's screens file changed.
    Desk(Desk),
    /// A file a state is read from changed.
    States(States),
    /// The counters' file changed.
    Counters(CounterList),
    /// The time-keeping file or the clock's settings changed.
    Things(Things),
    /// An autostart entry or an app's desktop file changed.
    Startup(StartupApps),
    /// dpkg's database, the picks or `packages.toml` changed: the apps of the Apps catalog.
    Apps(Apps),
    /// An app Job's program wrote a line, or ended.
    AppJob(Heard),
    /// What the disk showed of the Selected text of this id: the Reading, if anything was there.
    Reading(u64, Option<Reading>),
    /// What the city search found for these words.
    Cities(String, Answer),
}

/// What answers Live queries: the system monitor, then a time-keeping reading, then the dates.
struct Answers {
    dates: Dates,
    readings: Readings,
    monitor: Monitor,
}

impl Answers {
    /// The kinds of the Items they answer with, whose Actions they run.
    const KINDS: [&str; 4] = [clock::KIND, time_keeping::KIND, sysmon::KIND, sysmon::PROCESS_KIND];

    fn live(&mut self, query: &str) -> Vec<LiveResult> {
        let mut results = self.monitor.live(query, serve::now_ms());
        if results.is_empty() {
            results.extend(self.readings.live(query, &Zoned::now()));
        }
        if results.is_empty() {
            results.extend(self.dates.live(query, &Zoned::now()));
        }
        results
    }

    fn run(&mut self, kind: &str, action: &str, id: &str) -> Outcome {
        let ran = if kind == clock::KIND {
            self.dates.run(action, id, &Zoned::now(), &Programs)
        } else if kind == time_keeping::KIND {
            self.readings.run(action, id, &Programs).map(|()| None)
        } else {
            self.monitor.run(kind, action, id, &Programs, processes::signal)
        };
        match ran {
            Ok(Some(text)) => Outcome::Copy(Clipboard::Text(text)),
            Ok(None) => Outcome::Close,
            Err(message) => Outcome::Failed { message },
        }
    }
}

fn main() -> ExitCode {
    // The "Add a keyboard layout" app is an Extension of its own, as Kotodama has one app an
    // Extension; its manifest runs this binary with `layouts`.
    if std::env::args().nth(1).as_deref() == Some("layouts") {
        return kotodama_extension::main("kotodama-kubaos-layouts", run_layouts);
    }
    kotodama_extension::main("kotodama-kubaos", run)
}

/// The "Add a keyboard layout" app's loop: its Items follow the user's layouts, and each run is
/// answered with what `kubaos keyboard add` came to.
fn run_layouts() -> Result<(), Error> {
    let Connection {
        mut writer,
        events,
        received,
    } = kotodama_extension::connect::<Own>()?;
    let lst = std::fs::read_to_string(keyboard::RULES_LST).unwrap_or_default();
    let keyboard_files = KeyboardFiles::new();
    let layouts = keyboard_files
        .as_ref()
        .map(|files| files.read().layouts().to_vec())
        .unwrap_or_default();
    let mut app = LayoutsApp::new(layouts, &lst);
    let _keyboard_watcher = keyboard_files.and_then(|files| watch_keyboards(files, events));
    let mut sent = SentItems::default();
    SentStatus::default().usable(&mut writer)?;
    let mut configured = false;

    for event in received {
        match event {
            Event::Message(ToExtension::Config(_)) => {
                configured = true;
                sent.publish(&mut writer, app.items())?;
            }
            Event::Own(Own::Keyboards(keyboards)) => {
                app.set_layouts(keyboards.layouts().to_vec());
                if configured {
                    sent.publish(&mut writer, app.items())?;
                }
            }
            Event::Message(ToExtension::RunAction {
                invocation,
                action,
                item,
                ..
            }) => {
                let outcome = match app.run(&item.id, &action, &Programs) {
                    Ok(_) => Outcome::Close,
                    Err(message) => Outcome::Failed { message },
                };
                writer.send(&FromExtension::ActionDone { invocation, outcome })?;
            }
            Event::Own(_) | Event::Message(_) => {}
            Event::Hangup => break,
        }
    }
    Ok(())
}

/// Takes in what a watcher read again, which changes the Items.
fn take(extension: &mut Extension<SystemBus, Programs>, own: Own) {
    match own {
        Own::Pending(pending) => extension.set_pending(pending),
        Own::Keyboards(keyboards) => extension.set_keyboards(keyboards),
        Own::WallpaperSets(sets) => extension.set_wallpaper_sets(sets),
        Own::Drives(drives) => extension.set_drives(drives),
        Own::Desk(desk) => extension.set_desk(desk),
        Own::States(states) => extension.set_states(states),
        Own::Counters(counters) => extension.set_counters(counters),
        Own::Things(things) => extension.set_things(things),
        Own::Apps(apps) => extension.set_apps(apps),
        Own::Startup(_) | Own::AppJob(_) | Own::Reading(..) | Own::Cities(..) => {}
    }
}

fn run() -> Result<(), Error> {
    let Connection {
        mut writer,
        events,
        received,
    } = kotodama_extension::connect::<Own>()?;
    let mut extension = Extension::new(SystemBus, Programs);
    let mut answers = Answers {
        dates: Dates::new(clock_settings::dir()),
        readings: Readings::new(clock_settings::dir(), kubaos_clock::keeping::path()),
        monitor: Monitor::new("/", serve::stream_file()),
    };
    let mut sent = SentItems::default();
    // The toggles work on any machine, and the actions need only their programs.
    SentStatus::default().usable(&mut writer)?;
    let reporting = events.clone();
    let selected = SelectedTexts::new(events.clone());
    extension.set_reporter(Reporter::new(move |heard| {
        let _ = reporting.send(Event::Own(Own::AppJob(heard)));
    }));
    let Sources {
        places,
        autostart,
        apps,
        unwatched_apps,
        mut startup,
        _watchers,
    } = read_sources(&mut extension, &mut writer, events)?;
    let mut configured = false;

    for event in received {
        match event {
            Event::Message(ToExtension::Config(table)) => {
                for problem in extension.configure(&table) {
                    config::warn(problem);
                }
                read_again(&mut extension, &places, apps.as_ref());
                startup.read(&mut writer, autostart.as_ref())?;
                configured = true;
                sent.publish(&mut writer, extension.items())?;
            }
            Event::Own(Own::Startup(apps)) => startup.send(&mut writer, apps)?,
            Event::Own(Own::AppJob(heard)) => job_heard(&mut extension, &mut writer, heard, unwatched_apps.as_ref())?,
            Event::Own(Own::Reading(id, reading)) => answer(&mut writer, id, reading)?,
            Event::Own(Own::Cities(words, found)) => {
                if let Some(view) = extension.found_cities(&words, found) {
                    writer.send(&FromExtension::UpdateView(view))?;
                }
            }
            Event::Message(ToExtension::SelectedText { id, text }) => selected.read(&mut writer, id, text)?,
            Event::Own(own) => {
                take(&mut extension, own);
                if configured {
                    sent.publish(&mut writer, extension.items())?;
                }
            }
            Event::Message(ToExtension::FilterView { view, text }) => {
                if let Some(view) = extension.filter_view(&view, &text) {
                    writer.send(&FromExtension::UpdateView(view))?;
                }
            }
            Event::Message(ToExtension::LiveQuery { id, query, .. }) => {
                writer.send(&FromExtension::LiveResults {
                    live_query: id,
                    results: answers.live(&query),
                    done: true,
                })?;
            }
            Event::Message(ToExtension::RunAction {
                invocation,
                action,
                item,
                ..
            }) if Answers::KINDS.contains(&item.kind.name()) => {
                let outcome = answers.run(item.kind.name(), &action, &item.id);
                writer.send(&FromExtension::ActionDone { invocation, outcome })?;
            }
            Event::Message(ToExtension::RunAction {
                invocation,
                action,
                item,
                arguments,
            }) => {
                let outcome = match extension.run(&action, &item, &arguments) {
                    Ok(ran) => outcome_of(ran, &mut writer)?,
                    Err(message) => Outcome::Failed { message },
                };
                writer.send(&FromExtension::ActionDone { invocation, outcome })?;
            }
            Event::Message(_) => {}
            Event::Hangup => break,
        }
    }
    Ok(())
}

/// What answers the Selected text: the home `~` and `$HOME` stand for, and the looks at the disk,
/// which hand their Readings back to the loop; without them every Selected text is answered with
/// nothing.
struct SelectedTexts {
    home: Option<PathBuf>,
    checks: Option<Checks>,
}

impl SelectedTexts {
    fn new(events: Sender<Event<Own>>) -> Self {
        let checks = Checks::start(show::Candidate::check, move |id, reading| {
            let _ = events.send(Event::Own(Own::Reading(id, reading)));
        })
        .map_err(|err| kotodama_extension::log!("not reading paths in the Selected text: {err}"))
        .ok();
        SelectedTexts {
            home: std::env::var_os("HOME")
                .filter(|home| !home.is_empty())
                .map(PathBuf::from),
            checks,
        }
    }

    /// Hands the path the Selected text `id` names to the looks, whose Reading comes back to the
    /// loop as [`Own::Reading`], or answers with nothing at once; a path it replaces in the wait is
    /// answered with nothing too. The text is dropped here, unkept.
    fn read(&self, writer: &mut Writer, id: u64, text: String) -> Result<(), Error> {
        let candidate = show::candidate(&text, self.home.as_deref());
        drop(text);
        let (Some(candidate), Some(checks)) = (candidate, &self.checks) else {
            return answer(writer, id, None);
        };
        match checks.check(id, candidate) {
            Some(replaced) => answer(writer, replaced, None),
            None => Ok(()),
        }
    }
}

/// Answers the Selected text `id` with `reading`, or with nothing, and says that is all.
fn answer(writer: &mut Writer, id: u64, reading: Option<Reading>) -> Result<(), Error> {
    writer.send(&FromExtension::Readings {
        selected_text: id,
        readings: reading.into_iter().collect(),
        done: true,
    })
}

/// What the Extension reads its Items and the startup apps from, and the watches that read them
/// again; each watch lasts as long as this.
struct Sources {
    places: Places,
    autostart: Option<AutostartDirs>,
    apps: Option<AppsReader>,
    /// The apps' reader while their files aren't watched, so a Job's end reads them again.
    unwatched_apps: Option<AppsReader>,
    startup: SentStartup,
    _watchers: Vec<Watcher>,
}

/// Gives `extension` what each of its files says, sends the startup apps, and watches them all.
fn read_sources(
    extension: &mut Extension<SystemBus, Programs>,
    writer: &mut Writer,
    events: Sender<Event<Own>>,
) -> Result<Sources, Error> {
    let state = updates::state_dir();
    if let Some(dir) = &state {
        extension.set_pending(Pending::read(&dir.join(updates::FILE)));
    }
    let keyboard_files = KeyboardFiles::new();
    if let Some(files) = &keyboard_files {
        extension.set_keyboards(files.read());
    }
    let keyboard_watcher = keyboard_files.and_then(|files| watch_keyboards(files, events.clone()));
    let sets_file = wallpapers::sets_file();
    if let Some(file) = &sets_file {
        extension.set_wallpaper_sets(WallpaperSets::read(&wallpaper_depth::sets_dir(), file));
    }
    let sets_watcher = sets_file.and_then(|file| watch_wallpaper_sets(file, events.clone()));
    let drives_file = drives::file();
    if let Some(file) = &drives_file {
        extension.set_drives(Drives::read(file));
    }
    let drives_watcher = drives_file.and_then(|file| watch_drives(file, events.clone()));
    let desk_watcher = read_desk(extension, events.clone());
    let (places, states_watcher) = read_states(extension, events.clone());
    let depth_watcher = watch_own_depth(places.clone(), events.clone());
    extension.set_counters(CounterList::read());
    let searching = events.clone();
    let fetch: Arc<dyn Fetch> = Arc::new(Curl::system());
    extension.set_home_cities(HomeCities::new(
        clock_settings::dir().map(|dir| dir.join(clock_settings::FILE)),
        HomeCities::system_zone(),
        Some(Searcher::start(fetch, move |words, found| {
            let _ = searching.send(Event::Own(Own::Cities(words, found)));
        })),
    ));
    extension.set_things(Things::read());
    let app_files = AppFiles::from_env();
    let apps = app_files.clone().and_then(|files| read_apps(files, events.clone()));
    let apps_watcher = app_files
        .zip(apps.clone())
        .and_then(|(files, apps)| watch_apps(&files, apps));
    let unwatched_apps = apps.clone().filter(|_| apps_watcher.is_none());
    let autostart = AutostartDirs::from_env();
    let mut startup = SentStartup::default();
    startup.read(writer, autostart.as_ref())?;
    let startup_watcher = autostart.clone().and_then(|dirs| watch_startup(dirs, events.clone()));
    let update_watcher = state.and_then(|dir| watch(dir, events));
    let watchers = [
        keyboard_watcher,
        sets_watcher,
        drives_watcher,
        desk_watcher,
        states_watcher,
        depth_watcher,
        startup_watcher,
        apps_watcher,
        update_watcher,
    ];
    Ok(Sources {
        places,
        autostart,
        apps,
        unwatched_apps,
        startup,
        _watchers: watchers.into_iter().flatten().collect(),
    })
}

/// Sends the app Job as `heard` leaves it. At its end, `unwatched` reads the apps again; a watch
/// does that itself once the run's changes settle.
fn job_heard(
    extension: &mut Extension<SystemBus, Programs>,
    writer: &mut Writer,
    heard: Heard,
    unwatched: Option<&AppsReader>,
) -> Result<(), Error> {
    let Some(job) = extension.heard(heard) else {
        return Ok(());
    };
    if job.state != JobState::Running
        && let Some(apps) = unwatched
    {
        apps.read();
    }
    writer.send(&FromExtension::JobProgress(job))
}

/// What a run came to, sending the View it pushes or pops first.
fn outcome_of(ran: Ran, writer: &mut Writer) -> Result<Outcome, Error> {
    Ok(match ran {
        Ran::Close => Outcome::Close,
        Ran::KeepOpen => Outcome::KeepOpen,
        Ran::Push(view) => {
            writer.send(&FromExtension::PushView(view))?;
            Outcome::KeepOpen
        }
        Ran::Pop(view) => {
            writer.send(&FromExtension::PopView { view })?;
            Outcome::Close
        }
        Ran::Job(job) => {
            writer.send(&FromExtension::JobProgress(job))?;
            Outcome::Close
        }
    })
}

/// The startup apps last sent, so a change to an app's folder that changes neither set sends
/// nothing.
#[derive(Default)]
struct SentStartup(Option<StartupApps>);

impl SentStartup {
    /// Reads the startup apps in `dirs` and sends them; nothing without a home.
    fn read(&mut self, writer: &mut Writer, dirs: Option<&AutostartDirs>) -> Result<(), Error> {
        dirs.map_or(Ok(()), |dirs| self.send(writer, StartupApps::read(dirs)))
    }

    /// Sends the apps each startup Action is offered on, each set whole, unless they are the ones
    /// sent last.
    fn send(&mut self, writer: &mut Writer, apps: StartupApps) -> Result<(), Error> {
        if self.0.as_ref() == Some(&apps) {
            return Ok(());
        }
        for (action, identities) in apps.targets() {
            writer.send(&FromExtension::TargetAction {
                action: action.to_owned(),
                identities,
            })?;
        }
        self.0 = Some(apps);
        Ok(())
    }
}

/// Watches the autostart folders and the apps' folders, sending the startup apps on each change
/// to a desktop file in one. The user's autostart folder is made, so its first entry is seen.
/// Without a watch the Actions keep the apps of the start, until the next config.
fn watch_startup(dirs: AutostartDirs, events: Sender<Event<Own>>) -> Option<Watcher> {
    let _ = std::fs::create_dir_all(&dirs.user);
    let folders: Vec<PathBuf> = std::iter::once(&dirs.user)
        .chain(&dirs.system)
        .chain(&dirs.applications)
        // The events name the real path, behind any symlink on the way, as the Nix profile's.
        .filter_map(|dir| dir.canonicalize().ok())
        .collect();
    let watcher = Watcher::start(
        "startup",
        RecursiveMode::NonRecursive,
        SETTLE,
        // `kubaos autostart` writes an entry through a temporary file and a rename onto its name.
        |event, _| {
            !event.kind.is_access()
                && event
                    .paths
                    .iter()
                    .any(|path| path.extension().is_some_and(|ext| ext == "desktop"))
        },
        move |_| {
            let _ = events.send(Event::Own(Own::Startup(StartupApps::read(&dirs))));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the startup apps: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(folders);
    Some(watcher)
}

/// Watches KubaOS's state folder `dir` for the update check's file, the counters' file and the
/// time-keeping file, sending what each says on each change to any. Without a watch the update
/// actions keep what the file said at start, and the counters' and the clock's things' Items those
/// of the start.
fn watch(dir: PathBuf, events: Sender<Event<Own>>) -> Option<Watcher> {
    // `kubaos-counters` makes the folder with its first counter; made here, it waits for that.
    let _ = std::fs::create_dir_all(&dir);
    // The events name the real path, behind any symlink on the way.
    let dir = dir.canonicalize().unwrap_or(dir);
    let file = dir.join(updates::FILE);
    let changed = [
        file.clone(),
        dir.join(counters::FILE_NAME),
        dir.join(kubaos_clock::keeping::FILE),
    ];
    let watcher = Watcher::start(
        "watch",
        RecursiveMode::NonRecursive,
        SETTLE,
        // The check and `kubaos-counters` write through a temporary file and a rename onto theirs.
        move |event, _| changed.iter().any(|file| watched::changes(event, file)),
        move |_| {
            let _ = events.send(Event::Own(Own::Pending(Pending::read(&file))));
            let _ = events.send(Event::Own(Own::Counters(CounterList::read())));
            let _ = events.send(Event::Own(Own::Things(Things::read())));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the state folder: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(vec![dir]);
    Some(watcher)
}

/// Where the keyboard layouts come from: the user's keyboard settings, then the system's file.
#[derive(Clone)]
struct KeyboardFiles {
    mine: PathBuf,
}

impl KeyboardFiles {
    /// The files under `XDG_CONFIG_HOME`, else `~/.config`; none without either.
    fn new() -> Option<Self> {
        let config_home = kubaos_user_layer::config_home()?;
        Some(KeyboardFiles {
            mine: keyboard_settings::path(&config_home),
        })
    }

    fn system() -> &'static Path {
        Path::new(keyboard::DEFAULT_KEYBOARD)
    }

    fn read(&self) -> Keyboards {
        Keyboards::read(&self.mine, Self::system(), Path::new(keyboard::RULES_LST))
    }
}

/// Watches the folders of the keyboard settings and of `/etc/default/keyboard`, sending the
/// layouts on each change to either. Without a watch the keyboard Items keep the layouts of the
/// start.
fn watch_keyboards(files: KeyboardFiles, events: Sender<Event<Own>>) -> Option<Watcher> {
    let mine_dir = files.mine.parent()?.to_path_buf();
    // `dot-config apply` makes the folder with its seed; one made here waits for the first change.
    let _ = std::fs::create_dir_all(&mine_dir);
    // The events name the real path, behind any symlink on the way.
    let mine_dir = mine_dir.canonicalize().unwrap_or(mine_dir);
    let mine = mine_dir.join(files.mine.file_name()?);
    let system = KeyboardFiles::system().to_path_buf();
    let system_dir = system.parent()?.to_path_buf();
    let watcher = Watcher::start(
        "keyboard",
        RecursiveMode::NonRecursive,
        SETTLE,
        // `kubaos keyboard` writes the settings, and its helper the system's file, through a
        // temporary file and a rename, as the update check does.
        move |event, _| watched::changes(event, &mine) || watched::changes(event, &system),
        move |_| {
            let _ = events.send(Event::Own(Own::Keyboards(files.read())));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the keyboard layouts: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(vec![mine_dir, system_dir]);
    Some(watcher)
}

/// Watches the folder of the wallpaper sets `file`, sending the sets on each change to it. The
/// folder may not be there yet; it is watched once it is. Without a watch the set Items keep the
/// sets of the start.
fn watch_wallpaper_sets(file: PathBuf, events: Sender<Event<Own>>) -> Option<Watcher> {
    let dir = file.parent()?.to_path_buf();
    // The events name the real path, behind any symlink on the way.
    let dir = dir.canonicalize().unwrap_or(dir);
    let changed = dir.join(file.file_name()?);
    let watcher = Watcher::start(
        "wallpaper-sets",
        RecursiveMode::NonRecursive,
        SETTLE,
        // `dot-theme` writes the file through a temporary one and a rename.
        move |event, _| watched::changes(event, &changed),
        move |_| {
            let sets = WallpaperSets::read(&wallpaper_depth::sets_dir(), &file);
            let _ = events.send(Event::Own(Own::WallpaperSets(sets)));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the wallpaper sets: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(vec![dir]);
    Some(watcher)
}

/// Watches the drives `file` in `$XDG_RUNTIME_DIR`, sending the drives on each change to it.
/// Without a watch the Eject Items keep the drives of the start.
fn watch_drives(file: PathBuf, events: Sender<Event<Own>>) -> Option<Watcher> {
    let dir = file.parent()?.to_path_buf();
    let changed = file.clone();
    let watcher = Watcher::start(
        "drives",
        RecursiveMode::NonRecursive,
        SETTLE,
        // The automount service writes the file through a temporary one and a rename.
        move |event, _| watched::changes(event, &changed),
        move |_| {
            let _ = events.send(Event::Own(Own::Drives(Drives::read(&file))));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the mounted drives: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(vec![dir]);
    Some(watcher)
}

/// Gives `extension` the desk positions in Hyprland's screens file and the user's workspace
/// groups, and watches both.
fn read_desk(extension: &mut Extension<SystemBus, Programs>, events: Sender<Event<Own>>) -> Option<Watcher> {
    let files = DeskFiles {
        screens: desk::file()?,
        groups: kubaos_core::workspace_groups::path(),
    };
    extension.set_desk(files.read());
    watch_desk(files, events)
}

/// Where the desk Items come from: Hyprland's screens file and the user's workspace groups.
#[derive(Clone)]
struct DeskFiles {
    screens: PathBuf,
    groups: Option<PathBuf>,
}

impl DeskFiles {
    fn read(&self) -> Desk {
        let desk = Desk::read(&self.screens);
        match &self.groups {
            Some(groups) => desk.with_groups_file(groups.clone()),
            None => desk,
        }
    }
}

/// Watches the folders of the screens file and of the groups file, sending the desk on each change
/// to either. Without a watch the desk Items keep what the files said at the start.
fn watch_desk(files: DeskFiles, events: Sender<Event<Own>>) -> Option<Watcher> {
    let mut dirs = Vec::new();
    let mut changed = Vec::new();
    for file in std::iter::once(&files.screens).chain(&files.groups) {
        let dir = file.parent()?.to_path_buf();
        // Hyprland writes the screens file on its first monitor change, and `dot-config apply`
        // seeds the groups file; each folder waits for its file till then.
        let _ = std::fs::create_dir_all(&dir);
        // The events name the real path, behind any symlink on the way.
        let dir = dir.canonicalize().unwrap_or(dir);
        changed.push(dir.join(file.file_name()?));
        dirs.push(dir);
    }
    let watcher = Watcher::start(
        "desk",
        RecursiveMode::NonRecursive,
        SETTLE,
        // `config/hypr/workspaces.lua` and the menu's own edits write through a temporary file and
        // a rename onto the file.
        move |event, _| changed.iter().any(|file| watched::changes(event, file)),
        move |_| {
            let _ = events.send(Event::Own(Own::Desk(files.read())));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the desk positions: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(dirs);
    Some(watcher)
}

/// Reads again what each config does: the user folders, which aren't watched, as they change
/// rarely and a folder made since shows up at the next reload; and the states and the apps, so a
/// reload brings them back in step when their watch couldn't start.
fn read_again(extension: &mut Extension<SystemBus, Programs>, places: &Places, apps: Option<&AppsReader>) {
    extension.set_user_folders(UserFolders::from_env());
    extension.set_states(States::read(places));
    extension.set_things(Things::read());
    if let Some(apps) = apps {
        apps.read();
    }
}

/// Starts reading the apps of the Apps catalog off the loop, which gets each reading, and asks
/// for the first. Without the thread the app Items stay out.
fn read_apps(files: AppFiles, events: Sender<Event<Own>>) -> Option<AppsReader> {
    let reader = AppsReader::start(files, Programs, move |apps| {
        let _ = events.send(Event::Own(Own::Apps(apps)));
    })
    .map_err(|err| kotodama_extension::log!("not reading the apps: {err}"))
    .ok()?;
    reader.read();
    Some(reader)
}

/// Watches dpkg's database, the picks, the apps' journals and the User flake's state directory
/// (its `nixpkgs.toml` says whether an unfree app can install), asking `apps` for a reading on
/// each change to one of them, and the journals' folders again after it, for an app's folder made
/// since. Without a watch the app Items keep what was read last, until the next config or app Job.
fn watch_apps(files: &AppFiles, apps: AppsReader) -> Option<Watcher> {
    // The engine makes the folder with an app's first journal; made here, the watch waits in it.
    let _ = std::fs::create_dir_all(files.journals());
    let files = files.canonical();
    let matters = files.clone();
    let dirs = files.watched_dirs();
    let watcher = Watcher::start(
        "apps",
        RecursiveMode::NonRecursive,
        APPS_SETTLE,
        // dpkg writes `status-new` and renames it onto `status`; `kubaos app` and `kubaos package`
        // write theirs through a temporary file and a rename too.
        move |event, _| !event.kind.is_access() && event.paths.iter().any(|path| matters.changes(path)),
        move |watcher| {
            watcher.watch(files.watched_dirs());
            apps.read();
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the apps: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(dirs);
    Some(watcher)
}

/// Gives `extension` the states of this machine and session, and watches their files.
fn read_states(
    extension: &mut Extension<SystemBus, Programs>,
    events: Sender<Event<Own>>,
) -> (Places, Option<Watcher>) {
    let places = Places::from_env();
    extension.set_states(States::read(&places));
    let watcher = watch_states(places.clone(), events);
    (places, watcher)
}

/// Watches the folders of every file a state is read from, sending the states on each change to
/// one. A folder that isn't there yet is watched once it is. Without a watch the actions keep the
/// states of the start, until the next config.
fn watch_states(places: Places, events: Sender<Event<Own>>) -> Option<Watcher> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut changed = Vec::new();
    // A folder that doesn't exist yet is watched for by the watcher, and its files once it does.
    let folders: Vec<PathBuf> = places
        .folders()
        .into_iter()
        .map(|dir| dir.canonicalize().unwrap_or(dir))
        .collect();
    for file in places.files() {
        let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else {
            continue;
        };
        // The events name the real path, behind any symlink on the way.
        let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        changed.push(dir.join(name));
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    for dir in &folders {
        if !dirs.contains(dir) {
            dirs.push(dir.clone());
        }
    }
    let watcher = Watcher::start(
        "states",
        RecursiveMode::NonRecursive,
        SETTLE,
        // Most of the files are written through a temporary one and a rename, and the flag files
        // are made and removed: each is a change of the file itself.
        move |event, _| {
            changed.iter().any(|file| watched::changes(event, file))
                || folders.iter().any(|dir| watched::changes_in(event, dir, "toml"))
        },
        move |_| {
            let _ = events.send(Event::Own(Own::States(States::read(&places))));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the states of the actions: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(dirs);
    Some(watcher)
}

/// Watches the folders the wallpaper-depth Suite makes the depth of the user's own pictures in,
/// sending the states as a run ends or a redo empties one, so `wallpapers.has-depth` follows the
/// cut-out it waits for. A watch of its own, as it looks into every picture's folder, the whole
/// folder made only once the Suite runs.
fn watch_own_depth(places: Places, events: Sender<Event<Own>>) -> Option<Watcher> {
    let dir = places.own_depth()?;
    // The events name the real path, behind any symlink on the way.
    let dir = dir.canonicalize().unwrap_or(dir);
    let below = dir.clone();
    let watcher = Watcher::start(
        "depth",
        RecursiveMode::Recursive,
        SETTLE,
        move |event, _| watched::changes_below(event, &below, &[wallpaper_depth::FILE, wallpaper_depth::SOURCE_FILE]),
        move |_| {
            let _ = events.send(Event::Own(Own::States(States::read(&places))));
        },
    )
    .map_err(|err| kotodama_extension::log!("not watching the wallpapers' depth: {}", watched::why(&err)))
    .ok()?;
    watcher.watch(vec![dir]);
    Some(watcher)
}
