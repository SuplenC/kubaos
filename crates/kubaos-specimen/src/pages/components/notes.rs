//! The components page's "Notes" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Notes.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::field::note;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use super::Section;
use super::fields::shelf;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Notes",
    lede: Some("The small line under a field: muted, or the error colour when the value is wrong."),
    view,
};

/// A note's words on the Field page, long: a rule's and an error's.
pub(super) const LONG: [&str; 2] = [
    "Letters, digits and dashes, up to 63 characters: it names this computer to every device on your network.",
    "That's not an email address: it needs an @ and a domain after it, like kuba@example.com. Typo?",
];

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let notes = |short: &'static str, long: &'static str, invalid: bool| {
        [short, long, translated(long)]
            .map(|words| note(look, words, invalid))
            .into()
    };
    stack(look, Space::S16)
        .push(shelf(look, "A note", notes("Optional.", LONG[0], false)))
        .push(shelf(look, "An error note", notes("Required.", LONG[1], true)))
        .into()
}
