//! The components page's "Cards" section: the Card mockup page's samples, with its words, in the
//! rooms it draws them in, so the mockup check finds a twin for each; then the choice cards.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Cards.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::Mode;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::button::button;
use kubaos_ui::component::button_bar::button_bar;
use kubaos_ui::component::card::Card;
use kubaos_ui::component::card::card;
use kubaos_ui::component::card::card_actions;
use kubaos_ui::component::card::card_header;
use kubaos_ui::component::card::choice_card;
use kubaos_ui::component::card::pressable_card;
use kubaos_ui::component::media::Aspect;
use kubaos_ui::component::media::media;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Stack;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Opacity;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::PICTURES;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Cards",
    lede: Some(
        "A card with a button bar, one to press and one holding a picture; a header and a body at each width; a card to press resting, focused, focused with the signs off, pressed and disabled, with its line and without; its words long and translated; two side by side. Then cards to pick from, which take the accent, so their focus tube is the cold one.",
    ),
    view,
};

const TITLES: [&str; 2] = ["Disk", "Samsung 990 Pro, the disk KubaOS installs on"];
const BODIES: [&str; 2] = [
    "Everything on it goes.",
    "Everything on it goes: three partitions, Windows and its recovery partition included, and the files in them.",
];

/// A card's room on a page: a column of text.
fn column() -> f32 {
    f32::from(Size::Column.px())
}

/// A card's room in a grid of two on a page: half the column, less half the gap between two.
fn half() -> f32 {
    (column() - f32::from(Space::S16.px())) / 2.0
}

/// A pressable sample's room.
fn thumbnail() -> f32 {
    f32::from(Size::ThumbnailWidth.px())
}

/// What a card holds, 16 apart.
fn held<'a>(look: &Look) -> Stack<'a, Message> {
    stack(look, Space::S16).width(Extent::Fill)
}

fn body<'a>(look: &Look, words: impl Into<String>) -> Element<'a, Message> {
    text(words.into(), Type::Body, look.colors.on_surface)
}

/// The disk's card: a header and a body.
fn disk<'a>(look: &Look) -> Card<'a, Message> {
    let header = card_header(
        look,
        Some(Icon::HardDrive),
        "Samsung 990 Pro",
        Some("2 TB · NVMe · 3 partitions".to_owned()),
    );
    let body = body(look, "Everything on it goes: three partitions, Windows included.");
    card(look, held(look).push(header).push(body))
}

/// The disk's card with its button bar.
fn with_actions<'a>(look: &Look) -> Card<'a, Message> {
    let header = card_header(
        look,
        Some(Icon::HardDrive),
        TITLES[0],
        Some("2 TB · NVMe · 3 partitions".to_owned()),
    );
    let actions = button_bar(button("Pick another disk").on_press(Message::Sample));
    card(
        look,
        held(look)
            .push(header)
            .push(body(look, BODIES[0]))
            .push(card_actions(look, actions)),
    )
}

/// A card holding a picture, at the row radius.
fn pictured<'a>(look: &Look) -> Card<'a, Message> {
    let picture = PICTURES[usize::from(look.mode == Mode::Light)].clone();
    let header = card_header(
        look,
        None,
        "Wallpaper",
        Some("Shinjuku, night · 3840 × 2400".to_owned()),
    );
    let picture = media(look, Some(picture), Aspect::Wallpaper, Radius::Row);
    card(look, held(look).push(header).push(picture))
}

/// The install's log, opened by a press: its line under its title, or its title alone.
fn log<'a>(look: &Look, lined: bool, enabled: bool) -> Card<'a, Message> {
    pressable_card(look, enabled.then_some(Message::Sample), |look| {
        let header = if lined {
            card_header(
                look,
                Some(Icon::Terminal),
                "Install log",
                Some("312 lines · 2 warnings".to_owned()),
            )
        } else {
            card_header(look, None, "Install log", None)
        };
        held(look).push(header).into()
    })
}

/// The log's card in every state.
fn states<'a>(look: &Look, lined: bool) -> [Element<'a, Message>; 5] {
    [
        log(look, lined, true),
        log(look, lined, true).focused(true),
        log(&look.with_signs_off(true), lined, true).focused(true),
        log(look, lined, true).preview(Preview::Pressed),
        log(look, lined, false),
    ]
    .map(|each| within(thumbnail(), each))
}

/// `words` short, long and translated.
fn lengths(words: [&str; 2]) -> [String; 3] {
    [words[0].to_owned(), words[1].to_owned(), translate(words[1])]
}

fn plain<'a>(look: &Look) -> Element<'a, Message> {
    let titles = lengths(TITLES).map(|title| {
        let header = card_header(look, Some(Icon::HardDrive), title, Some("2 TB · NVMe".to_owned()));
        within(half(), card(look, held(look).push(header)))
    });
    let bodies = lengths(BODIES).map(|words| {
        let header = card_header(look, None, "Disk", None);
        within(half(), card(look, held(look).push(header).push(body(look, words))))
    });
    let pair = grid(look, 2, Space::S16)
        .push(disk(look).height(Extent::Fill))
        .push(log(look, true, true).height(Extent::Fill));
    flow(
        look,
        Space::S24,
        [
            within(column(), with_actions(look)),
            within(column(), log(look, true, true)),
            within(half(), pictured(look)),
            within(column(), disk(look)),
            within(half(), disk(look)),
            within(thumbnail(), disk(look)),
            within(half(), log(look, false, true)),
            within(column(), pair),
        ]
        .into_iter()
        .chain(states(look, true))
        .chain(states(look, false))
        .chain(titles)
        .chain(bodies),
    )
}

fn choices<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let mode = |title: &'static str, sub: &'static str| -> Element<'a, Message> {
        stack(look, Space::S4)
            .push(text(title, Type::Subheading, c.on_surface))
            .push(text(sub, Type::Small, c.on_surface_variant))
            .into()
    };
    let disabled_mode = |title: &'static str, sub: &'static str| -> Element<'a, Message> {
        let dim = look.faded(Opacity::DisabledContent.value());
        let c = dim.colors;
        stack(&dim, Space::S4)
            .push(text(title, Type::Subheading, c.on_surface))
            .push(text(sub, Type::Small, c.on_surface_variant))
            .into()
    };
    grid(look, 4, Space::S24)
        .push(choice_card(
            look,
            mode("Erase the disk", "Everything on it goes."),
            true,
            Some(Message::Sample),
            false,
        ))
        .push(choice_card(
            look,
            mode("Install alongside", "Keep Windows, shrink it."),
            false,
            Some(Message::Sample),
            false,
        ))
        .push(choice_card(
            look,
            mode("Focused, picked", "The cold tube."),
            true,
            Some(Message::Sample),
            true,
        ))
        .push(choice_card(
            look,
            disabled_mode("Keep it as it is", "No room left on this disk."),
            false,
            None,
            false,
        ))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    stack(look, Space::S48)
        .width(Extent::Fill)
        .push(plain(look))
        .push(choices(look))
        .into()
}
