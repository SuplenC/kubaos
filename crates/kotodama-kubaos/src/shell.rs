//! The shell's settings the Command menu changes: the neon flicker, "Always show the bell", the
//! bar's layout and its workspaces' marks, keys of the user layer's
//! `desktop/quickshell/settings.json`. The Extension writes
//! the file itself, keeping the user's comments and other keys, so the Items work with the shell
//! down; the shell reads the file again as soon as it changes
//! (`config/quickshell/settings/Settings.qml`).
//!
//! # Owns
//!
//! - The "Neon flicker", "Always show the bell", "Bar layout", "Workspace marks" and "Only the
//!   current workspace's number" Items and their Actions.
//! - Reading and setting one key of the file, in place.
//!
//! # Not here
//!
//! - What the flicker does: the power change's stutter in `KubaOS.Components`' `Motion` and
//!   `kubaos-ui`'s `motion`. The bell, the layouts and the marks: `config/quickshell/modules/bar`.

use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use kotodama_extension::Chain;
use kotodama_protocol::Action;
use kotodama_protocol::Item;
use kotodama_protocol::ItemKind;
use kotodama_protocol::NamespacedKind;
use kubaos_user_layer::App;

use crate::toggles::Ran;

/// The Item kind of every shell setting.
pub const KIND: &str = "kubaos.shell-setting";
/// The neon flicker's Item.
pub const FLICKER: &str = "neon-flicker";
/// The neon flicker's key in the file.
pub const FLICKER_KEY: &str = "neonFlicker";

/// The primary Action: on if off, off if on.
pub const TOGGLE: &str = "toggle";
pub const ON: &str = "on";
pub const OFF: &str = "off";

/// The flicker when the file doesn't set it: on, as `Settings.qml` has it.
const DEFAULT_FLICKER: bool = true;

/// "Always show the bell"'s Item.
pub const BELL: &str = "always-show-bell";
/// "Always show the bell"'s key in the file.
pub const BELL_KEY: &str = "alwaysShowBell";
/// The bell when the file doesn't set it: only while there is a notification, as `Settings.qml`
/// has it, so the bar shows nothing that has nothing to say.
const DEFAULT_BELL: bool = false;

/// The bar's layout's Item.
pub const BAR: &str = "bar-layout";
/// The bar's layout's key in the file.
pub const BAR_KEY: &str = "barLayout";
/// The primary Action of a setting with more than two values: the one after today's.
pub const NEXT: &str = "next";
/// The bar's layouts, the default first, as `Settings.qml` has them: each one's value in the file,
/// which is its Action's id too, and the Action's words.
const BAR_LAYOUTS: &[(&str, &str)] = &[
    ("bar", "Bar: a band along the top edge"),
    ("floating", "Floating: one strip off the edges"),
    ("islands", "Islands: a strip for each group"),
];

/// The workspaces' marks' Item.
pub const MARKS: &str = "workspace-marks";
/// The workspaces' marks' key in the file.
pub const MARKS_KEY: &str = "workspaceMarks";
/// The workspaces' marks, the default first, as `Settings.qml` has them.
const WORKSPACE_MARKS: &[(&str, &str)] = &[
    ("dotdash", "Dot and dash: the current one a dash"),
    ("numbers", "Numbers: 1 2 3"),
    ("kanji", "Kanji: 一 二 三"),
    ("dots", "Dots"),
    ("dashes", "Dashes"),
];

/// "Only the current workspace's number"'s Item.
pub const ONLY_CURRENT: &str = "workspace-only-current";
/// "Only the current workspace's number"'s key in the file.
pub const ONLY_CURRENT_KEY: &str = "workspaceOnlyCurrent";
/// Every workspace's number shows when the file doesn't say, as `Settings.qml` has it.
const DEFAULT_ONLY_CURRENT: bool = false;

/// Why the settings file couldn't be changed.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("reading the shell's settings")]
    Read(#[source] io::Error),
    #[error("the shell's settings aren't JSON, so they were left as they are")]
    Invalid(#[source] serde_json::Error),
    #[error("the shell's settings put more than one key on a line, so they were left as they are")]
    Crowded,
    #[error("writing the shell's settings")]
    Write(#[source] io::Error),
}

/// The file in the user layer, `~/.config/kubaos/desktop/quickshell/settings.json`.
pub fn path() -> Option<PathBuf> {
    kubaos_user_layer::config_home().map(|home| kubaos_user_layer::dir(&home, App::Quickshell).join("settings.json"))
}

/// What a setting may be.
enum Values {
    /// On or off.
    Switch {
        /// What the shell does while the file doesn't set it, as `Settings.qml` has it.
        default: bool,
    },
    /// One of these words, each with its Action's words; the first while the file sets none.
    Choice(&'static [(&'static str, &'static str)]),
}

impl Values {
    /// Every Action after the primary one: its id and its words.
    fn actions(&self) -> &'static [(&'static str, &'static str)] {
        match self {
            Values::Switch { .. } => &[(ON, "Turn on"), (OFF, "Turn off")],
            Values::Choice(choices) => choices,
        }
    }

    fn primary(&self) -> &'static str {
        match self {
            Values::Switch { .. } => TOGGLE,
            Values::Choice(_) => NEXT,
        }
    }

    /// What `action` sets `key` to over `text`, or `None` for an Action there isn't.
    fn set(&self, action: &str, text: &str, key: &str) -> Option<serde_json::Value> {
        match self {
            Values::Switch { default } => match action {
                ON => Some(true.into()),
                OFF => Some(false.into()),
                TOGGLE => Some((!value(text, key).unwrap_or(*default)).into()),
                _ => None,
            },
            Values::Choice(choices) => {
                let at = |word: &str| choices.iter().position(|(choice, _)| *choice == word);
                let to = if action == NEXT {
                    (word(text, key).and_then(|now| at(&now)).unwrap_or(0) + 1) % choices.len()
                } else {
                    at(action)?
                };
                Some(choices.get(to)?.0.into())
            }
        }
    }
}

/// A setting the file holds, and its Item.
struct Setting {
    id: &'static str,
    key: &'static str,
    values: Values,
    title: &'static str,
    subtitle: &'static str,
    icon: &'static str,
    keywords: &'static [&'static str],
    /// The primary Action's words.
    primary: &'static str,
}

const SETTINGS: [Setting; 5] = [
    Setting {
        id: FLICKER,
        key: FLICKER_KEY,
        values: Values::Switch {
            default: DEFAULT_FLICKER,
        },
        title: "Neon flicker: on/off",
        subtitle: "The lights flicker on and off like a neon sign as the power changes, or simply fade",
        icon: "preferences-desktop-accessibility",
        keywords: &["stutter", "flash", "lights", "animation", "motion", "glow"],
        primary: "Turn the neon flicker on or off",
    },
    Setting {
        id: BELL,
        key: BELL_KEY,
        values: Values::Switch { default: DEFAULT_BELL },
        title: "Always show the bell: on/off",
        subtitle: "The bar's bell all the time, or only while there's a notification",
        icon: "preferences-system-notifications",
        keywords: &["notifications", "bell", "bar", "indicator"],
        primary: "Always show the bell, or only with notifications",
    },
    Setting {
        id: BAR,
        key: BAR_KEY,
        values: Values::Choice(BAR_LAYOUTS),
        title: "Bar layout",
        subtitle: "A band along the top edge, one floating strip, or an island for each group",
        icon: "preferences-desktop",
        keywords: &["bar", "top bar", "panel", "layout", "floating", "islands", "desktop"],
        primary: "Next layout",
    },
    Setting {
        id: MARKS,
        key: MARKS_KEY,
        values: Values::Choice(WORKSPACE_MARKS),
        title: "Workspace marks",
        subtitle: "How the bar marks each workspace: numbers, kanji, dots or dashes",
        icon: "preferences-desktop",
        keywords: &["workspaces", "bar", "numbers", "digits", "kanji", "dots", "dashes"],
        primary: "Next marks",
    },
    Setting {
        id: ONLY_CURRENT,
        key: ONLY_CURRENT_KEY,
        values: Values::Switch {
            default: DEFAULT_ONLY_CURRENT,
        },
        title: "Only the current workspace's number: on/off",
        subtitle: "With numbers or kanji, the others show while the pointer is on them",
        icon: "preferences-desktop",
        keywords: &["workspaces", "bar", "numbers", "kanji", "marks", "hide"],
        primary: "Show only the current number, or all of them",
    },
];

/// The Items.
pub fn items() -> Vec<Item> {
    SETTINGS
        .iter()
        .map(|setting| Item {
            id: setting.id.to_owned(),
            kind: kind(),
            identity: None,
            title: setting.title.to_owned(),
            subtitle: Some(setting.subtitle.to_owned()),
            icon: Some(setting.icon.to_owned()),
            names: Vec::new(),
            keywords: setting.keywords.iter().map(|word| (*word).to_owned()).collect(),
            hidden: false,
            app_only: false,
            weak_keywords: Vec::new(),
            yields: false,
            actions: std::iter::once((setting.values.primary(), setting.primary))
                .chain(setting.values.actions().iter().copied())
                .map(|(id, title)| Action::new(id, title))
                .collect(),
        })
        .collect()
}

/// Every id of an Item this module sends, which no action of the registry may take.
pub fn ids() -> [&'static str; 5] {
    SETTINGS.map(|setting| setting.id)
}

/// Runs `action` on the Item `id`, writing `file`; the error is what the user reads.
///
/// # Errors
///
/// When there is no such Item or Action, or the file can't be read, isn't JSON or can't be
/// written.
pub fn run(id: &str, action: &str, file: &Path) -> Result<Ran, String> {
    let Some(setting) = SETTINGS.iter().find(|setting| setting.id == id) else {
        return Err(format!("`{id}` isn't a shell setting"));
    };
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(Chain(&SettingsError::Read(err)).to_string()),
    };
    let Some(value) = setting.values.set(action, &text, setting.key) else {
        return Err(format!("`{id}` has no Action `{action}`"));
    };
    let set = with(&text, setting.key, value).map_err(|err| Chain(&err).to_string())?;
    write(file, &set).map_err(|err| Chain(&err).to_string())?;
    Ok(Ran::Close)
}

fn write(file: &Path, text: &str) -> Result<(), SettingsError> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(SettingsError::Write)?;
    }
    // HAZARD: written in place, not through a rename: the shell watches this path, and a rename
    // would replace the file it watches.
    fs::write(file, text).map_err(SettingsError::Write)
}

/// The neon flicker as `text` sets it, or `None` where it doesn't, or doesn't read.
pub fn flicker(text: &str) -> Option<bool> {
    value(text, FLICKER_KEY)
}

/// The boolean `key` as `text` sets it, or `None` where it doesn't, or doesn't read.
pub fn value(text: &str, key: &str) -> Option<bool> {
    let json: serde_json::Value = serde_json::from_str(&uncommented(text)).ok()?;
    json.get(key)?.as_bool()
}

/// The word `key` as `text` sets it, or `None` where it doesn't, or doesn't read.
pub fn word(text: &str, key: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(&uncommented(text)).ok()?;
    Some(json.get(key)?.as_str()?.to_owned())
}

/// `text` with `key` set to `value`: the key's line changed in place when it is set,
/// else a line of its own after the opening brace. Every comment and other key stays.
///
/// # Errors
///
/// When `text`, or what it would become, isn't JSON with whole-line comments, or the edit would
/// change another key: the key shares a line with another.
pub fn with(text: &str, key: &str, value: impl Into<serde_json::Value>) -> Result<String, SettingsError> {
    let value = value.into();
    let mut wanted = if text.trim().is_empty() {
        serde_json::Map::new()
    } else {
        match serde_json::from_str(&uncommented(text)).map_err(SettingsError::Invalid)? {
            serde_json::Value::Object(map) => map,
            _ => return Err(SettingsError::Crowded),
        }
    };
    wanted.insert(key.to_owned(), value.clone());
    let quoted = format!("\"{key}\"");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let open = lines.iter().enumerate().find_map(|(at, line)| {
        let (before, after) = line.split_once('{').filter(|_| !is_comment(line))?;
        Some((at, before.to_owned(), after.trim().to_owned()))
    });
    let set = lines
        .iter_mut()
        .find(|line| !is_comment(line) && line.trim_start().starts_with(&quoted));
    if let Some(line) = set {
        let indent = line.len() - line.trim_start().len();
        let comma = if line.trim_end().ends_with(',') { "," } else { "" };
        *line = format!("{}{quoted}: {value}{comma}", &line[..indent]);
    } else if let Some((open, before, after)) = open {
        let others = !after.trim_start_matches('}').trim().is_empty()
            || lines
                .iter()
                .skip(open + 1)
                .any(|line| !is_comment(line) && line.contains('"'));
        let comma = if others { "," } else { "" };
        let mut replaced = vec![format!("{before}{{"), format!("  {quoted}: {value}{comma}")];
        if !after.is_empty() {
            replaced.push(format!("  {after}"));
        }
        lines.splice(open..=open, replaced);
    } else {
        lines.extend(["{".to_owned(), format!("  {quoted}: {value}"), "}".to_owned()]);
    }
    let mut out = lines.join("\n");
    out.push('\n');
    let got: serde_json::Value = serde_json::from_str(&uncommented(&out)).map_err(SettingsError::Invalid)?;
    // A line holding the key and another, or the key twice, edits the wrong thing: the result must
    // be every key as it was with this one set, or the file stays as it is.
    if got != serde_json::Value::Object(wanted) {
        return Err(SettingsError::Crowded);
    }
    Ok(out)
}

fn kind() -> ItemKind {
    ItemKind::Namespaced(NamespacedKind::new(KIND).expect("the Extension's kinds are valid"))
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with("//")
}

/// `text` without its whole-line comments, as the shell reads it.
fn uncommented(text: &str) -> String {
    text.lines()
        .filter(|line| !is_comment(line))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests;
