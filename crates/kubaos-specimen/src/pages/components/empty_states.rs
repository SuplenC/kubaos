//! The components page's "Empty states" section: the `EmptyState` page's
//! (`design/mockups/src/pages/molecules/empty-state.ts`) samples, with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/EmptyStates.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::empty::empty_state;
use kubaos_ui::component::list::empty_list;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::PANEL;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Empty states",
    lede: Some(
        "A place with nothing in it, in a column: a symbol, what is missing, what to do, and an action when something fixes it at once; words long and translated, wrapping centred; and a list's own line.",
    ),
    view,
};

/// Its title and its line, long.
pub(super) const LONG: [&str; 2] = [
    "Nothing here yet: this folder holds no pictures or videos to pick from",
    "Drop some images or videos in ~/Pictures/Wallpapers, or pick another folder above.",
];

const TITLE: &str = "Nothing here yet";
const BODY: &str = "Drop some images or videos in ~/Pictures/Wallpapers.";
/// The line the page shows short.
const SHORT: &str = "Drop some images in.";

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let action = |words: &'static str| {
        let button = button(words).kind(Kind::Tonal).on_press(Message::Sample);
        Some(button.view(look))
    };
    let folder = |title, body| empty_state(look, Icon::Wallpaper, title, body, None);
    let bluetooth = empty_state(
        look,
        Icon::BluetoothDisabled,
        "Bluetooth is off",
        "Turn it on to find devices.",
        action("Turn on"),
    );
    let results = empty_state(
        look,
        Icon::SearchOff,
        "No results",
        "Nothing matches that. Fewer letters, or check the spelling.",
        None,
    );
    let another = [(TITLE, SHORT), (LONG[0], LONG[1])]
        .map(|(title, body)| empty_state(look, Icon::Wallpaper, title, body, action("Pick another folder")));
    let drawn = [
        bluetooth,
        results,
        folder(TITLE, BODY),
        folder(LONG[0], BODY),
        folder(translated(LONG[0]), BODY),
        folder(TITLE, SHORT),
        folder(TITLE, LONG[1]),
        folder(TITLE, translated(LONG[1])),
    ];
    let drawn = drawn.into_iter().chain(another).map(|each| within(COLUMN, each));
    let in_panel = empty_state(
        look,
        Icon::SearchOff,
        "No results",
        "Nothing matches that. Fewer letters, or check the spelling.",
        None,
    );
    let in_panel = [in_panel, empty_list(look, "No devices found")].map(|each| within(PANEL, each));
    flow(look, Space::S48, drawn.chain(in_panel))
}
