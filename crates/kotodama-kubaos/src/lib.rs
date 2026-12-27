//! The KubaOS Extension of the Command menu. KubaOS's actions come from the
//! registry in its config table, which the Defaults fill and the user layer
//! adds to; the system toggles (Wi-Fi, Bluetooth, audio, brightness) talk to
//! the services and programs directly, so they work with the shell down. The
//! audio default asks the shell first, so the panel's one default stays the
//! one picked, and goes to `dot-audio` itself when the shell doesn't answer.
//!
//! # Owns
//!
//! - The registry, the toggles, the keyboard layouts, the wallpaper sets, the user folders, the
//!   mounted drives, the workspace groups by desk position, the Suites of the catalog (install,
//!   configure, remove, and a "New <Suite> project…" a scaffolder of an installed one), the apps of
//!   the Apps catalog (install or remove, as a Job), and what each of their Actions runs.
//! - "Start on login" and "Don't start on login" on the apps' Results: `startup`.
//! - The states the registry's actions are shown in, read from their files: `states`.
//! - The idle settings' Items and their choice lists, and the typed Keep awakes.
//! - The counters' Items, their Auto reset lists and their History.
//! - The timers', alarms', countdowns' and the stopwatch's Items, and the readings of what is typed
//!   after `timer`, `alarm`, `countdown` or `stopwatch`.
//! - The shell's settings the menu changes: the neon flicker, always showing the bell.
//! - The Selected text's settings the menu changes: on or off, and how long a highlight is offered.
//! - "Show in Files", the Reading of highlighted text that names a file.
//! - "Power: what this stop does", the power stop's layers read live.
//! - "Proxy status", the work network's parts and its tunnel read live.
//! - The date answers, from the clock popup's engine.
//! - "Home city…", the weather's home picked from a city search as it is typed: `weather`.
//! - The monitor answers (`cpu`, `ram`, `battery`) and the process search, from the system monitor.
//! - Which events of the files it watches are changes: `watched`.
//!
//! # Not here
//!
//! - The protocol loop: `main.rs`, on `kotodama_extension`.
//! - Power and session: Kotodama's Bundled `system` Extension.
//! - Hyprland's binds, which reach the search through the Bundled `hyprland` Extension.

pub mod apps;
pub mod audio;
pub mod bus;
pub mod clock;
pub mod counters;
pub mod desk;
pub mod drives;
pub mod extension;
pub mod files;
pub mod idle;
pub mod keyboard;
pub mod layouts;
pub mod power;
pub mod proxy;
pub mod registry;
pub mod run;
pub mod selected_text;
pub mod shell;
pub mod startup;
pub mod states;
pub mod suites;
pub mod sysmon;
pub mod time_keeping;
pub mod toggles;
pub mod updates;
pub mod wallpapers;
pub mod watched;
pub mod weather;

#[cfg(test)]
mod fake;
