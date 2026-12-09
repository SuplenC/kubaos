//! The Selected text in the Command menu, KubaOS's part: the Items that turn it on and off and set
//! how long a highlight is offered, which write the user layer's menu file.
//!
//! # Owns
//!
//! - "Selected text in the menu on" and "… off", one shown at a time as the menu file has it, and
//!   "Offer selected text for…", and what their Actions write.
//!
//! # Not here
//!
//! - Reading the Selected text and asking for Readings: Kotodama's Daemon.
//! - The file and its keys: [`setting`]. The state the pair is shown by:
//!   [`crate::states::SELECTED_TEXT`].

use std::collections::BTreeMap;
use std::path::Path;

use kotodama_extension::Chain;
use kotodama_protocol::Action;
use kotodama_protocol::Argument;
use kotodama_protocol::Item;
use kotodama_protocol::ItemKind;
use kotodama_protocol::NamespacedKind;

use crate::states::Reading as StateReading;
use crate::toggles::Ran;

pub mod setting;
pub mod show;

/// The Item kind of the Selected text's settings.
pub const KIND: &str = "kubaos.selected-text";
/// The Item that turns it on, shown while it is off.
pub const ON: &str = "selected-text-on";
/// The Item that turns it off, shown while it is on.
pub const OFF: &str = "selected-text-off";
/// The Item that sets how long a highlight is offered.
pub const FOR: &str = "selected-text-for";
/// The one Action of each.
pub const RUN: &str = "run";

/// The Argument of [`FOR`]: the seconds.
const SECONDS: &str = "seconds";

const ICON: &str = "edit-select-all";
const KEYWORDS: [&str; 6] = ["highlight", "selection", "selected", "primary", "readings", "privacy"];

/// The Items: the half of the pair `state` doesn't show as done, both while it has no reading, and
/// "Offer selected text for…".
pub fn items(state: Option<&StateReading>) -> Vec<Item> {
    let on = match state {
        Some(StateReading::Bool(on)) => Some(*on),
        _ => None,
    };
    let mut items = Vec::new();
    if on != Some(true) {
        items.push(item(
            ON,
            "Selected text in the menu on",
            "Text you highlight in any window comes first when the menu opens",
            Action::new(RUN, "Turn on"),
        ));
    }
    if on != Some(false) {
        items.push(item(
            OFF,
            "Selected text in the menu off",
            "The menu never reads what you highlight",
            Action::new(RUN, "Turn off"),
        ));
    }
    let set = Action::new(RUN, "Set").arguments(vec![Argument::new(SECONDS).placeholder("30")]);
    let mut fresh = item(
        FOR,
        "Offer selected text for…",
        "How long after you highlight text the menu offers it, from 1 to 3600 seconds",
        set,
    );
    fresh.names = vec![FOR.to_owned()];
    items.push(fresh);
    items
}

/// Every id of an Item this module sends, which no action of the registry may take.
pub fn ids() -> [&'static str; 3] {
    [ON, OFF, FOR]
}

/// Runs `action` on the Item `id` with `arguments`, writing the menu file `file`; the error is
/// what the user reads.
///
/// # Errors
///
/// When there is no such Item or Action, the seconds are no whole number from 1 to 3600, or the
/// file can't be read, isn't TOML or can't be written.
pub fn run(id: &str, action: &str, arguments: &BTreeMap<String, String>, file: &Path) -> Result<Ran, String> {
    if action != RUN {
        return Err(format!("`{id}` has no Action `{action}`"));
    }
    let set = match id {
        ON => setting::set_enabled(file, true),
        OFF => setting::set_enabled(file, false),
        FOR => setting::set_fresh_seconds(file, seconds(arguments)?),
        _ => return Err(format!("`{id}` isn't a setting of the Selected text")),
    };
    set.map_err(|err| Chain(&err).to_string())?;
    Ok(Ran::Close)
}

/// The `seconds` Argument: digits, with or without one `s` after them, within what the Daemon
/// takes.
fn seconds(arguments: &BTreeMap<String, String>) -> Result<u32, String> {
    let typed = arguments.get(SECONDS).map_or("", |typed| typed.trim());
    let range = setting::FRESH_SECONDS_RANGE;
    if typed.is_empty() {
        return Err(format!(
            "Type the seconds after it, from {} to {}",
            range.start(),
            range.end()
        ));
    }
    let digits = typed.strip_suffix('s').map_or(typed, str::trim_end);
    Some(digits)
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse().ok())
        .filter(|seconds| range.contains(seconds))
        .ok_or_else(|| {
            format!(
                "Type the seconds, from {} to {}, not `{typed}`",
                range.start(),
                range.end()
            )
        })
}

fn item(id: &str, title: &str, subtitle: &str, action: Action) -> Item {
    Item {
        id: id.to_owned(),
        kind: ItemKind::Namespaced(NamespacedKind::new(KIND).expect("the Extension's kinds are valid")),
        identity: None,
        title: title.to_owned(),
        subtitle: Some(subtitle.to_owned()),
        icon: Some(ICON.to_owned()),
        names: Vec::new(),
        keywords: KEYWORDS.map(str::to_owned).to_vec(),
        hidden: false,
        app_only: false,
        weak_keywords: Vec::new(),
        yields: false,
        actions: vec![action],
    }
}

#[cfg(test)]
mod tests;
