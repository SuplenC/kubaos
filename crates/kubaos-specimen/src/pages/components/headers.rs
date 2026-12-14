//! The components page's "Headers and sections" section: the Header and Section mockup page's
//! samples, with its words, in the rooms it draws them in.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Headers.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The primitives: `kubaos_ui::layout`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::button::icon_button;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::component::list::list;
use kubaos_ui::component::list::list_row;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::header;
use kubaos_ui::layout::section;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::WIDE;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Headers and sections",
    lede: Some(
        "A page's header with its subtitle, without one, with the subtitle's line kept empty and with buttons beside it; a titled part of a page with its line and without; their words long and translated; then a page's opening, its header over two parts.",
    ),
    view,
};

const TITLE: [&str; 2] = ["Appearance", "Appearance, wallpapers and the colours they bring"];
const SUBTITLE: [&str; 2] = [
    "Make it yours.",
    "Make it yours. It was already pretty, but go on, nobody's judging. Well, the wallpaper is, a little.",
];
const HEADING: [&str; 2] = ["Theme", "Where the colours on every screen come from"];
const LINE: [&str; 2] = [
    "Where the colours come from.",
    "Where the colours come from: the wallpaper you have on, a theme of ours, or a colour you pick yourself.",
];
const QUIET: &str = "Nothing new. Suspiciously quiet.";

/// The samples' long words, shown translated too.
pub(super) const LONG: [&str; 4] = [TITLE[1], SUBTITLE[1], HEADING[1], LINE[1]];

/// `words`, short, long and translated.
fn every(words: [&'static str; 2]) -> [&'static str; 3] {
    [words[0], words[1], translated(words[1])]
}

fn settings<'a>(look: &Look) -> Element<'a, Message> {
    icon_button(Icon::Settings, "Settings")
        .kind(Kind::Text)
        .size(ButtonSize::Sm)
        .on_press(Message::Sample)
        .view(look)
}

fn clear<'a>(look: &Look) -> Element<'a, Message> {
    button("Clear all")
        .kind(Kind::Tonal)
        .size(ButtonSize::Sm)
        .on_press(Message::Sample)
        .view(look)
}

/// The appearance page's header, as `title` and `subtitle` say.
fn appearance<'a>(look: &Look, title: &str, subtitle: &str) -> Element<'a, Message> {
    header(look, "外観", title).subtitle(subtitle).into()
}

/// The notifications' header with its buttons beside it.
fn beside<'a>(look: &Look, title: &str) -> Element<'a, Message> {
    header(look, "通知", title)
        .subtitle(QUIET)
        .actions([settings(look), clear(look)])
        .into()
}

/// The theme's part: `chips` to pick its colours from, the first picked.
fn theme<'a>(look: &Look, heading: &'static str, line: &'static str, chips: &[&'static str]) -> Element<'a, Message> {
    let chips = chips.iter().enumerate().map(|(index, &label)| {
        let kind = if index == 0 {
            ChipKind::Selected
        } else {
            ChipKind::Neutral
        };
        chip(kind, label).view(look)
    });
    section(look, heading, Some(line), flow(look, Space::S8, chips))
}

const CHIPS: [&str; 5] = [
    "From the wallpaper",
    "Neon sign",
    "Rose",
    "Lagoon",
    "A colour of your own",
];

fn described<'a>(look: &Look, heading: &'static str, line: &'static str) -> Element<'a, Message> {
    theme(look, heading, line, &CHIPS[..3])
}

fn fonts<'a>(look: &Look) -> Element<'a, Message> {
    let rows = [("Interface", "Inter, 14"), ("Monospace", "JetBrains Mono, 13")].map(|(title, font)| {
        list_row(title)
            .subtitle(font)
            .opens()
            .on_press(Message::Sample)
            .view(look)
    });
    section(look, "Fonts", None, list(look, rows, false))
}

/// `header` over the page's two parts.
fn opening<'a>(look: &Look, header: Element<'a, Message>) -> Element<'a, Message> {
    stack(look, Space::S32)
        .width(Extent::Fill)
        .push(header)
        .push(theme(look, HEADING[0], LINE[0], &CHIPS))
        .push(fonts(look))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut samples = vec![
        header(look, "外観", TITLE[0]).into(),
        header(look, "通知", "Notifications").subtitle("").into(),
        appearance(look, TITLE[0], SUBTITLE[1]),
        appearance(look, TITLE[0], translated(SUBTITLE[1])),
        appearance(look, "Notifications", QUIET),
        beside(look, "Notifications"),
        header(look, "通知", "Notifications")
            .subtitle("")
            .actions([clear(look)])
            .into(),
    ];
    samples.extend(every(TITLE).map(|title| appearance(look, title, SUBTITLE[0])));
    samples.extend(every(TITLE).map(|title| beside(look, title)));
    samples.extend(every(HEADING).map(|heading| described(look, heading, LINE[0])));
    samples.extend(every(LINE)[1..].iter().map(|line| described(look, HEADING[0], line)));
    samples.push(opening(look, appearance(look, TITLE[0], SUBTITLE[0])));
    let samples = samples.into_iter().map(|sample| within(COLUMN, sample));
    let across = header(look, "外観", TITLE[0])
        .subtitle(SUBTITLE[0])
        .actions([settings(look), clear(look)]);
    stack(look, Space::S48)
        .width(Extent::Fill)
        .push(flow(look, Space::S32, samples))
        .push(within(WIDE, opening(look, across.into())))
        .into()
}
