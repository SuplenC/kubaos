//! The components page's "Shortcuts" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Shortcuts.qml` draws with `KubaOS.Components`: the
//!   Shortcuts page's (`design/mockups/src/pages/molecules/shortcuts.ts`), the popover in place and
//!   its button, with the button's tooltip in place beside it.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::shortcuts::ShortcutGroup;
use kubaos_ui::component::shortcuts::shortcuts;
use kubaos_ui::component::shortcuts::shortcuts_button;
use kubaos_ui::component::tooltip::key_tooltip;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Shortcuts",
    lede: Some("Every key a surface takes, grouped by what they do, in a popover over its info button."),
    view,
};

/// The wallpaper picker's keys, as its popover lists them.
const PICKER: [ShortcutGroup<'static>; 4] = [
    ShortcutGroup {
        name: "Browse",
        keys: &[
            ("← →", "The picture before or after"),
            ("↑ ↓", "The floor above or below"),
        ],
    },
    ShortcutGroup {
        name: "Views",
        keys: &[
            ("1", "Picture"),
            ("2", "Desktop"),
            ("3", "Lock"),
            ("F", "Full screen and back"),
            ("W", "Wake the lock, or let it rest"),
        ],
    },
    ShortcutGroup {
        name: "Depth",
        keys: &[("D", "Depth on or off")],
    },
    ShortcutGroup {
        name: "Apply and leave",
        keys: &[
            ("↵", "Apply"),
            ("Esc", "Cancel: the old wallpaper back"),
            ("?", "These shortcuts"),
        ],
    },
];

const ONE: [ShortcutGroup<'static>; 1] = [ShortcutGroup {
    name: "Browse",
    keys: &[("← →", "The picture before or after")],
}];

const LONG: [ShortcutGroup<'static>; 1] = [ShortcutGroup {
    name: "Apply and leave",
    keys: &[
        (
            "Ctrl+Shift+Enter",
            "Apply to every screen, and keep the old one for the lock",
        ),
        ("Esc", "Cancel"),
    ],
}];

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let button = row(look, Space::S16)
        .center()
        .push(shortcuts_button(&PICKER, Message::Sample).view(look))
        .push(key_tooltip("Shortcuts", "?").view(look));
    stack(look, Space::S16)
        .push(button)
        .push(shortcuts(&PICKER).view(look))
        .push(shortcuts(&ONE).view(look))
        .push(shortcuts(&LONG).view(look))
        .into()
}
