//! The components page's "Tooltips" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Tooltips.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::component::keycap::key_hints;
use kubaos_ui::component::tooltip::key_tooltip;
use kubaos_ui::component::tooltip::tooltip;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Tooltips",
    lede: Some(
        "What a control does, on a card of the shell's glass 8 above it while the pointer or the keyboard is on it; drawn here in place: over the chip it explains, a name alone, a name and its key, and their words short, long and translated.",
    ),
    view,
};

const TITLE: &str = "Mac accents";

const TITLE_LONG: &str = "Mac accents on Left Alt, for every layout";

const BODY: &str = "Type accents as a Mac does.";

const BODY_LONG: &str = "Type accents as a Mac does: hold Left Alt with the accent's key, then type the letter. Right Alt keeps typing the layout's own third level.";

const APPLY: &str = "Apply and keep this wallpaper";

const UNDO: &str = "No undo once the sign shows.";

const UNDO_LONG: &str = "No undo once the sign shows: every app closes, and what isn't saved is lost.";

/// The samples' words shown translated too.
pub(super) const LONG: [&str; 4] = [TITLE_LONG, BODY_LONG, APPLY, UNDO_LONG];

const ACCENT: [(&str, &str); 2] = [("Left Alt+E", "then"), ("E", "types é")];

const UMLAUT: [(&str, &str); 2] = [("Left Alt+U", "then"), ("O", "types ö")];

/// A name and its key over `body`: the power menu's Restart.
fn restart<'a>(look: &Look, body: &'a str) -> Element<'a, Message> {
    key_tooltip("Restart, held", "R").body(body).view(look)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let keys = stack(look, Space::S8)
        .push(key_hints(look, &ACCENT))
        .push(key_hints(look, &UMLAUT));
    let over = stack(look, Space::S8)
        .push(tooltip(TITLE, BODY).extra(keys).view(look))
        .push(
            chip(ChipKind::Selected, "Mac accents")
                .icon(Icon::KeyboardOptionKey)
                .on_press(Message::Sample)
                .view(look),
        );
    let names = stack(look, Space::S16)
        .push(tooltip(TITLE, "").view(look))
        .push(tooltip("Saved", "").view(look))
        .push(key_tooltip("Desktop", "2").view(look))
        .push(key_tooltip("Full screen", "F").view(look))
        .push(key_tooltip("Apply", "↵").view(look))
        .push(key_tooltip(APPLY, "↵").view(look))
        .push(key_tooltip(translated(APPLY), "↵").view(look));
    let bodies = stack(look, Space::S16)
        .push(tooltip(TITLE, BODY).view(look))
        .push(tooltip(TITLE, BODY).extra(key_hints(look, &ACCENT)).view(look))
        .push(tooltip(TITLE, BODY_LONG).view(look))
        .push(tooltip(TITLE, translated(BODY_LONG)).view(look))
        .push(tooltip("Flatpak", "An app with all it needs, sandboxed from the system.").view(look));
    let long = stack(look, Space::S16)
        .push(tooltip(TITLE_LONG, BODY).view(look))
        .push(tooltip(translated(TITLE_LONG), BODY).view(look))
        .push(restart(look, UNDO))
        .push(restart(look, UNDO_LONG))
        .push(restart(look, translated(UNDO_LONG)));
    grid(look, 2, Space::S24)
        .push(over)
        .push(names)
        .push(bodies)
        .push(long)
        .into()
}
