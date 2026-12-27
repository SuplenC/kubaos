//! The components page's "Hints" section: the Hint page's samples
//! (`design/mockups/src/pages/atoms/hint.ts`), with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Hints.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::IconButton;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::icon_button;
use kubaos_ui::component::hint::bubble;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Hints",
    lede: Some(
        "A control's name in a small bubble 8 under it while the pointer or the keyboard is on it: centred, held to its start, or held inside the window at its end; and the bubble alone, its name short, long and translated.",
    ),
    view,
};

/// The name the page's samples show, short and long.
pub(super) const NAME: (&str, &str) = ("Close", "Close the panel and go back to the desktop");

/// A focused Text icon button at md closing something, named `label`, so its hint shows.
fn lit(label: &str) -> IconButton<'_, Message> {
    icon_button::<Message>(Icon::Close, label)
        .kind(Kind::Text)
        .on_press(Message::Sample)
        .focused(true)
}

/// `sample` under its name, with room under it for the hint it shows.
fn labelled<'a>(look: &Look, name: &str, sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name.to_owned(), Type::Label, look.colors.on_surface_variant))
        .push(sample)
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let (short, long) = NAME;
    let pointed = [
        (Icon::Settings, "Settings"),
        (Icon::VolumeUp, "Volume"),
        (Icon::Wifi, "Wi-Fi"),
    ]
    .map(|(glyph, label)| {
        icon_button::<Message>(glyph, label)
            .kind(Kind::Text)
            .on_press(Message::Sample)
            .view(look)
    });
    let held = row(look, Space::S64)
        .push(labelled(look, "Centred", lit(short).view(look)))
        .push(labelled(
            look,
            "Held to its start",
            lit(short).hint_at_start().view(look),
        ))
        .push(labelled(
            look,
            "Held inside the window",
            lit(short).hint_at_end().view(look),
        ))
        .push(labelled(
            look,
            "Two side by side",
            row(look, Space::S16)
                .push(lit("Settings").view(look))
                .push(lit(short).view(look)),
        ));
    let alone = row(look, Space::S16)
        .push(bubble(look, short))
        .push(bubble(look, long))
        .push(bubble(look, translated(long)));
    // Rows 40 apart, so a focused button's hint has room under it.
    stack(look, Space::S40)
        .push(row(look, Space::S48).extend(pointed))
        .push(held)
        .push(labelled(look, "The bubble alone", alone))
        .into()
}
