//! The components page's "Keycaps and key hints" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Keycaps.qml` draws with `KubaOS.Components`: the
//!   Keycap page's (`design/mockups/src/pages/atoms/keycap.ts`), keycaps, key hints and key
//!   prompts.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::keycap::key_hints;
use kubaos_ui::component::keycap::key_prompt;
use kubaos_ui::component::keycap::keycap;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Keycaps and key hints",
    lede: Some("Keys drawn as keys, as tall as a line of body text so they sit inline with it, then what each does."),
    view,
};

/// The Command menu's footer.
const MENU: [(&str, &str); 3] = [("↵", "Open"), ("Tab", "Enter app"), ("Ctrl+K", "Actions")];

/// Kōbō's footer.
const KOBO: [(&str, &str); 3] = [("Enter", "continue"), ("Ctrl+K", "actions"), ("Esc", "back")];

/// What a hint does, at its longest.
const LONG: &str = "Open it in a new window beside this one";

/// The room the Keycap page gives its hints to show one left out, as the mockup draws it.
const ROOM: f32 = 180.0;

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let caps = row(look, Space::S8).center().extend(
        [
            "Esc",
            "Tab",
            "Enter",
            "↵",
            "K",
            "Ctrl",
            "Backspace",
            "?",
            "Print Screen",
            translated("Print Screen"),
        ]
        .into_iter()
        .map(|key| keycap(look, key)),
    );
    let inline = row(look, Space::S4)
        .center()
        .push(text("Press", Type::Body, c.on_surface))
        .push(keycap(look, "Space"))
        .push(text("to pick a layout, or", Type::Body, c.on_surface))
        .push(keycap(look, "Del"))
        .push(text("to drop it.", Type::Body, c.on_surface));
    let many = [
        MENU[0],
        MENU[1],
        MENU[2],
        ("Ctrl+N", "Next"),
        ("Ctrl+P", "Previous"),
        ("Esc", "Close"),
        ("Ctrl+Shift+K", "Settings"),
    ];
    let prompts = row(look, Space::S32)
        .center()
        .push(key_prompt("Super+Space").view(look))
        .push(key_prompt("Esc").view(look));
    stack(look, Space::S16)
        .push(caps)
        .push(inline)
        .push(key_hints(look, &MENU))
        .push(key_hints(look, &KOBO))
        .push(key_hints(look, &[("← →", ""), ("+", "")]))
        .push(key_hints(look, &[]))
        .push(key_hints(look, &[("Esc", "")]))
        .push(key_hints(look, &[("Ctrl+Shift+K", "Actions")]))
        .push(key_hints(look, &[("Ctrl+K", "Actions"), ("Esc", "back")]))
        .push(key_hints(look, &[("Ctrl+↵", "back")]))
        .push(key_hints(look, &[("Ctrl+↵", LONG)]))
        .push(key_hints(look, &[("Ctrl+↵", translated(LONG))]))
        .push(key_hints(look, &[MENU[0], MENU[1], MENU[2], ("Esc", "Close")]))
        .push(key_hints(look, &many))
        .push(widget::container(key_hints(look, &MENU)).max_width(ROOM))
        .push(prompts)
        .push(key_prompt("Super+Space").pressed(true).view(look))
        .into()
}
