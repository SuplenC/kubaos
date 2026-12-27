//! The components page's "Tiles" section: the Tile mockup page's samples, with its words, so the
//! mockup check finds a twin for each.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Tiles.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::tile::Tile;
use kubaos_ui::component::tile::tile;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::container_padding;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Tiles",
    lede: Some(
        "Quick toggles as tall as a two-line row, off and on, with a detail arrow and without: resting, focused, focused with the signs off, pressed and disabled. Then a title alone, the arrow lit and pressed, and their words long and translated.",
    ),
    view,
};

const TITLE: &str = "Wallpaper motion";
const STATUS: &str = "Home network 5 GHz, through the living room";

/// A tile that does something, saying `title` over `status`.
fn sample(glyph: Icon, title: impl Into<String>, status: impl Into<String>) -> Tile<Message> {
    tile(glyph, title).subtitle(status).on_press(Message::Sample)
}

fn bluetooth() -> Tile<Message> {
    sample(Icon::Bluetooth, "Bluetooth", "Off")
}

fn wifi() -> Tile<Message> {
    sample(Icon::Wifi, "Wi-Fi", "Home 5G").checked(true)
}

fn proxy() -> Tile<Message> {
    sample(Icon::Key, "Proxy", "Off").on_detail(Message::Sample)
}

fn keyboard() -> Tile<Message> {
    sample(Icon::Keyboard, "Keyboard", "PL · 1 of 2")
        .checked(true)
        .on_detail(Message::Sample)
}

/// Off and on, then each with a detail arrow.
fn kinds() -> [Tile<Message>; 4] {
    [bluetooth(), wifi(), proxy(), keyboard()]
}

/// [`kinds`], none of them taking a press.
fn disabled() -> [Tile<Message>; 4] {
    [
        tile(Icon::Bluetooth, "Bluetooth").subtitle("Off"),
        tile(Icon::Wifi, "Wi-Fi").subtitle("Home 5G").checked(true),
        tile(Icon::Key, "Proxy").subtitle("Off").on_detail(Message::Sample),
        tile(Icon::Keyboard, "Keyboard")
            .subtitle("PL · 1 of 2")
            .checked(true)
            .on_detail(Message::Sample),
    ]
}

/// A tile's room: half the control center's body, less half the gap between two.
fn half() -> f32 {
    let panel = f32::from(Size::Panel.px());
    let body = panel - 2.0 * f32::from(container_padding(panel).px());
    (body - f32::from(Space::S8.px())) / 2.0
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let off = look.with_signs_off(true);
    let drawn = |tiles: [Tile<Message>; 4]| tiles.map(|each| each.view(look));
    let tiles = drawn(kinds())
        .into_iter()
        .chain(drawn(kinds().map(|each| each.focused(true))))
        .chain(kinds().map(|each| each.focused(true).view(&off)))
        .chain(drawn(kinds().map(|each| each.preview(Preview::Pressed))))
        .chain(drawn(disabled()))
        .chain(drawn([
            tile(Icon::DarkMode, "Dark mode")
                .checked(true)
                .on_press(Message::Sample),
            keyboard().detail_focused(true),
            proxy().detail_preview(Preview::Pressed),
            sample(Icon::Notifications, "Do not disturb", "Off"),
        ]))
        .chain(drawn([
            sample(Icon::Bluetooth, "Wi-Fi", "Off"),
            sample(Icon::Bluetooth, TITLE, "Off"),
            sample(Icon::Bluetooth, translate(TITLE), "Off"),
            sample(Icon::MotionPhotosAuto, TITLE, "On AC").checked(true),
        ]))
        .chain(
            ["Off".to_owned(), STATUS.to_owned(), translate(STATUS)]
                .map(|status| sample(Icon::Wifi, "Wi-Fi", status).checked(true).view(look)),
        )
        .map(|each| within(half(), each));
    flow(look, Space::S24, tiles)
}
