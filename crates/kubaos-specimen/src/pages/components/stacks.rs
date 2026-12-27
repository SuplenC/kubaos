//! The components page's "Stacks and rows" section: the Stack, Row, Fill and Gap mockup page's
//! samples, with its words, in the rooms it draws them in.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Stacks.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The primitives: `kubaos_ui::layout`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::component::switch::switch;
use kubaos_ui::icon::Icon;
use kubaos_ui::icon::icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::Row;
use kubaos_ui::layout::divider;
use kubaos_ui::layout::fill;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::gap;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::line;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Stacks and rows",
    lede: Some(
        "Children one above the other at their start and centred; side by side along their top, their middle and their bottom; room that pushes to the far end; one larger step; a hairline between two parts; words that fill a row, long and translated; and rows of none, one, three and four.",
    ),
    view,
};

const SETTING: [&str; 2] = ["Wi-Fi", "Wi-Fi, and the networks it has joined before"];
/// The samples' long words, shown translated too.
pub(super) const LONG: &str = SETTING[1];
const LANGUAGES: [&str; 4] = ["English", "Polish", "Japanese", "German"];
const PANEL: f32 = Size::Panel.px() as f32;

fn small<'a>(look: &Look, label: &'a str, kind: Kind) -> Element<'a, Message> {
    sized(look, label, kind, ButtonSize::Sm)
}

fn sized<'a>(look: &Look, label: &'a str, kind: Kind, size: ButtonSize) -> Element<'a, Message> {
    button(label).kind(kind).size(size).on_press(Message::Sample).view(look)
}

/// A setting's line: its symbol, its name filling the row, its switch at the end.
fn setting<'a>(look: &Look, words: &str, along: fn(Row<'a, Message>) -> Row<'a, Message>) -> Element<'a, Message> {
    let ink = look.colors.on_surface;
    let name = stack(look, Gap::NONE)
        .width(Extent::Fill)
        .push(text(words.to_owned(), Type::BodyStrong, ink));
    along(row(look, Space::S12))
        .push(icon(look, Icon::Wifi, Type::BodyStrong.icon(), ink))
        .push(name)
        .push(switch(true).on_toggle(Message::Sample).view(look))
        .into()
}

/// Parts of three heights, lined up as `along` says.
fn aligned<'a>(look: &Look, along: fn(Row<'a, Message>) -> Row<'a, Message>) -> Element<'a, Message> {
    along(row(look, Space::S8))
        .push(chip(ChipKind::Neutral, "Beta").view(look))
        .push(small(look, "Later", Kind::Text))
        .push(sized(look, "Update", Kind::Filled, ButtonSize::Md))
        .into()
}

fn stacked<'a>(look: &Look, centred: bool) -> Element<'a, Message> {
    let c = look.colors;
    let parts = stack(look, Space::S8)
        .push(text("Updates", Type::Heading, c.on_surface))
        .push(text("KubaOS 0.4 is ready.", Type::Body, c.on_surface_variant))
        .push(small(look, "Install", Kind::Filled));
    if centred { parts.center().into() } else { parts.into() }
}

fn pushed<'a>(look: &Look) -> Element<'a, Message> {
    row(look, Space::S8)
        .center()
        .push(text("3 updates", Type::Body, look.colors.on_surface))
        .push(fill())
        .push(small(look, "Later", Kind::Text))
        .push(small(look, "Update all", Kind::Tonal))
        .into()
}

fn stepped<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    stack(look, Gap::NONE)
        .push(text("Battery", Type::Heading, c.on_surface))
        .push(gap(Space::S16))
        .push(text(
            "82%, about 4 hours left. It charges to 80% to last longer.",
            Type::Body,
            c.on_surface_variant,
        ))
        .into()
}

fn divided<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let bar = row(look, Space::S8)
        .center()
        .push(text("Downloads", Type::BodyStrong, c.on_surface))
        .push(fill())
        .push(small(look, "Clear", Kind::Text));
    let body = stack(look, Space::S4)
        .push(line("kubaos-0.4.iso", Type::Body, c.on_surface))
        .push(text("2.1 GB · done", Type::Small, c.on_surface_variant));
    stack(look, Space::S12).push(bar).push(divider(look)).push(body).into()
}

fn chips<'a>(look: &Look, count: usize) -> Element<'a, Message> {
    row(look, Space::S8)
        .center()
        .extend(
            LANGUAGES[..count]
                .iter()
                .map(|&label| chip(ChipKind::Neutral, label).view(look)),
        )
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let [short, long] = SETTING;
    let mut samples = vec![
        stacked(look, false),
        stacked(look, true),
        aligned(look, |row| row),
        aligned(look, Row::center),
        aligned(look, Row::bottom),
        pushed(look),
        stepped(look),
        divided(look),
    ];
    for words in [short, long, translated(long)] {
        samples.push(setting(look, words, Row::center));
        samples.push(setting(look, words, |row| row));
    }
    samples.extend([0, 1, 3, 4].map(|count| chips(look, count)));
    flow(
        look,
        Space::S32,
        samples.into_iter().map(|sample| within(PANEL, sample)),
    )
}
