//! The components page's "Grids, splits and flows" section: the Grid, Split and Flow mockup page's
//! samples, with its words, in the rooms it draws them in.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Layouts.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The primitives: `kubaos_ui::layout`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::Mode;
use kubaos_ui::component::card::card;
use kubaos_ui::component::card::card_header;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::component::list::list;
use kubaos_ui::component::list::list_row;
use kubaos_ui::component::media::Aspect;
use kubaos_ui::component::media::media;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::split;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::COLUMN;
use super::samples::PICTURES;
use super::samples::WIDE;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Grids, splits and flows",
    lede: Some(
        "Equal columns of pictures, a short last row and all; cards that end together in their row, then every row as tall; facts by their share of the width, a label a quarter wide centred on its value, long and translated; a list beside its card, filling the height; and chips flowing onto a new line where the next doesn't fit.",
    ),
    view,
};

/// The language chips the flow wraps.
const LANGUAGES: [&str; 8] = [
    "English (US)",
    "Italian",
    "German",
    "Japanese",
    "Polish",
    "French",
    "Spanish",
    "Portuguese (Brazil)",
];
const VALUE: [&str; 2] = ["tuxedo", "tuxedo-infinitybook-pro-14-gen9, on the desk by the window"];
const CHIP: &str = "Portuguese (Brazil), with the ABNT2 layout";
/// The samples' long words, shown translated too.
pub(super) const LONG: [&str; 2] = [VALUE[1], CHIP];
const CARDS: [(&str, &str); 4] = [
    ("Disk", "Samsung 990 Pro, 2 TB"),
    ("Encryption", "Encrypted, with your passphrase and your YubiKey"),
    ("Account", "Kuba"),
    ("Version", "KubaOS 0.4"),
];

fn pictures<'a>(look: &Look, count: usize) -> Element<'a, Message> {
    let picture = &PICTURES[usize::from(look.mode == Mode::Light)];
    grid(look, 3, Space::S16)
        .extend((0..count).map(|_| media(look, Some(picture.clone()), Aspect::Wallpaper, Radius::Control).into()))
        .into()
}

fn cards<'a>(look: &Look, uniform: bool) -> Element<'a, Message> {
    let cells = CARDS.map(|(title, words)| {
        let held = stack(look, Space::S16)
            .width(Extent::Fill)
            .push(card_header(look, None, title, None))
            .push(text(words, Type::Body, look.colors.on_surface_variant));
        card(look, held).height(Extent::Fill).into()
    });
    let cells = grid(look, 2, Space::S16).extend(cells);
    if uniform {
        cells.uniform_rows().into()
    } else {
        cells.into()
    }
}

fn facts<'a>(look: &Look, value: &str) -> Element<'a, Message> {
    let c = look.colors;
    let mut facts = split(look, &[1, 3], Space::S8).center();
    for (label, value) in [("Hostname", value), ("Kernel", "6.17.0-42"), ("Uptime", "3 days")] {
        facts = facts.push(text(label, Type::Small, c.on_surface_variant)).push(text(
            value.to_owned(),
            Type::BodyStrong,
            c.on_surface,
        ));
    }
    facts.into()
}

/// A list two thirds wide beside its card, to the foot of a room half an app's least height.
fn timezone<'a>(look: &Look) -> Element<'a, Message> {
    let city = |name: &str, place: &str| list_row(name).subtitle(place).on_press(Message::Sample);
    let cities = [
        city("Warsaw", "Europe").checked(true),
        city("Tokyo", "Asia"),
        city("Lisbon", "Europe"),
    ]
    .map(|row| row.view(look));
    let held = stack(look, Space::S16).width(Extent::Fill).push(card_header(
        look,
        Some(Icon::Public),
        "Warsaw",
        Some("Europe".to_owned()),
    ));
    let columns = split(look, &[2, 1], Space::S20)
        .fill_height()
        .push(list(look, cities, false))
        .push(card(look, held).height(Extent::Fill));
    widget::container(columns)
        .width(COLUMN)
        .height(f32::from(Size::AppMinHeight.px()) / 2.0)
        .into()
}

fn languages<'a>(look: &Look, labels: &[&'static str]) -> Element<'a, Message> {
    let chips = labels.iter().enumerate().map(|(index, &label)| {
        let kind = if index == 0 {
            ChipKind::Selected
        } else {
            ChipKind::Neutral
        };
        chip(kind, label).view(look)
    });
    flow(look, Space::S8, chips)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut samples = vec![
        pictures(look, 6),
        pictures(look, 3),
        pictures(look, 1),
        pictures(look, 4),
        cards(look, false),
        cards(look, true),
        facts(look, VALUE[0]),
        facts(look, VALUE[1]),
        facts(look, translated(VALUE[1])),
    ];
    samples.push(timezone(look));
    samples.push(languages(look, &LANGUAGES));
    for first in [LANGUAGES[0], CHIP, translated(CHIP)] {
        let mut labels = LANGUAGES[..5].to_vec();
        labels[0] = first;
        samples.push(languages(look, &labels));
    }
    let samples = samples
        .into_iter()
        .map(|sample| within(COLUMN, sample))
        .chain([within(f32::from(Size::Panel.px()), languages(look, &LANGUAGES))]);
    let across = stack(look, Space::S32)
        .push(pictures(look, 3))
        .push(facts(look, VALUE[0]))
        .push(languages(look, &LANGUAGES));
    stack(look, Space::S48)
        .width(Extent::Fill)
        .push(flow(look, Space::S32, samples))
        .push(within(WIDE, across))
        .into()
}
