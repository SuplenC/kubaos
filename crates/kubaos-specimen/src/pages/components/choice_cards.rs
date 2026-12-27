//! The components page's "Choice cards" section: the `ChoiceCard` page's
//! (`design/mockups/src/pages/molecules/choice-card.ts`) samples, with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/ChoiceCards.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::card::ChoiceCard;
use kubaos_ui::component::card::ChoiceSize;
use kubaos_ui::component::card::Picks;
use kubaos_ui::component::card::choice_card;
use kubaos_ui::component::card::choice_group;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::roomy;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Choice cards",
    lede: Some(
        "Cards picked from a set: one of it, as radios, and any of it, as checkboxes; a title alone and no symbol; md and lg, lg without its mark and lg disabled with its foot; each resting, lit, pressed and disabled, and with the signs off; a title and a line short, long and translated; sets of two, three and six; and a set in a window.",
    ),
    view,
};

/// A title and a line, each short and long.
pub(super) const TITLE: (&str, &str) = ("Erase", "Erase the whole disk and install KubaOS on it");
pub(super) const LINE: (&str, &str) = (
    "Everything on it goes.",
    "Wipes all three partitions, Windows and its recovery partition included.",
);

/// One card's room: half a column, less half the gap between two.
fn half() -> f32 {
    (COLUMN - f32::from(Space::S16.px())) / 2.0
}

/// A choice by its symbol, title and line.
type Choice = (Icon, &'static str, &'static str);

const ERASE: Choice = (Icon::HardDrive, "Erase the disk", "Everything on it goes.");
const ALONGSIDE: Choice = (Icon::Storage, "Install alongside", "Keep Windows, shrink it by 120 GB.");
const SHELL: Choice = (
    Icon::Terminal,
    "Developer tools",
    "Compilers, Git and the language servers.",
);
const DESKTOP: Choice = (Icon::DesktopWindows, "Office", "LibreOffice and a PDF reader.");
const MEDIA: Choice = (Icon::Headphones, "Media", "Players for music and video.");
const GAMES: Choice = (Icon::Mood, "Games", "Steam and its runtime.");
/// What the developer tools bring, at an lg card's foot.
const FOOT: [(Icon, &str); 2] = [
    (Icon::Code, "Rust, Go and Python"),
    (Icon::Terminal, "Git and its tools"),
];

fn card((glyph, title, line): Choice) -> ChoiceCard<Message> {
    choice_card(title).glyph(glyph).subtitle(line).on_pick(Message::Sample)
}

/// `card` in a state of the page's states table: resting, `lit`, `pressed`, `disabled` or
/// `signs-off`, and the look it is drawn in.
fn shown(look: &Look, card: ChoiceCard<Message>, state: &str) -> (ChoiceCard<Message>, Look) {
    match state {
        "lit" => (card.focused(true), *look),
        "pressed" => (card.preview(Preview::Pressed), *look),
        "disabled" => (card.disabled(true), *look),
        "signs-off" => (card.focused(true), look.with_signs_off(true)),
        _ => (card, *look),
    }
}

/// A card in a room of its own.
fn boxed<'a>(look: &Look, card: ChoiceCard<Message>) -> Element<'a, Message> {
    within(half(), card.view(look))
}

/// `cards` as a set of two across, in `room`.
fn group<'a>(look: &Look, cards: impl IntoIterator<Item = ChoiceCard<Message>>, room: f32) -> Element<'a, Message> {
    within(room, choice_group(look, 2, cards))
}

/// A set of `picks` with `count` cards, the first picked.
fn set<'a>(look: &Look, picks: Picks, count: usize) -> Element<'a, Message> {
    let cards = [ERASE, ALONGSIDE, SHELL, DESKTOP, MEDIA, GAMES]
        .into_iter()
        .take(count)
        .enumerate()
        .map(|(index, choice)| card(choice).picks(picks).picked(index == 0));
    group(look, cards, COLUMN)
}

/// The states table's rows: one of a set and any of it, each not picked and picked.
fn rows() -> [ChoiceCard<Message>; 4] {
    [
        card(ALONGSIDE),
        card(ERASE).picked(true),
        card(DESKTOP).picks(Picks::Many),
        card(SHELL).picks(Picks::Many).picked(true),
    ]
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let modes = || [card(ERASE).picked(true), card(ALONGSIDE)];
    let suites = || {
        [
            card(SHELL).picks(Picks::Many).picked(true),
            card(DESKTOP).picks(Picks::Many),
            card(MEDIA).picks(Picks::Many).picked(true),
            card(GAMES).picks(Picks::Many),
        ]
    };
    let lg = || card(SHELL).size(ChoiceSize::Lg).picks(Picks::Many).picked(true);
    let mut samples = vec![
        group(look, modes(), COLUMN),
        group(look, suites(), COLUMN),
        boxed(
            look,
            choice_card("Dark")
                .glyph(Icon::DarkMode)
                .picked(true)
                .on_pick(Message::Sample),
        ),
        boxed(look, choice_card(ERASE.1).subtitle(ERASE.2).on_pick(Message::Sample)),
        boxed(look, card(SHELL)),
        boxed(look, lg()),
        boxed(look, lg().mark(false)),
        boxed(
            look,
            card(SHELL)
                .size(ChoiceSize::Lg)
                .picks(Picks::Many)
                .foot(FOOT.map(|(icon, words)| (icon, words.to_owned())))
                .disabled(true),
        ),
    ];
    for state in ["rest", "lit", "pressed", "disabled", "signs-off"] {
        for each in rows() {
            let (each, drawn) = shown(look, each, state);
            samples.push(boxed(&drawn, each));
        }
    }
    let long_title = translate(TITLE.1);
    for title in [TITLE.0, TITLE.1, long_title.as_str()] {
        samples.push(boxed(
            look,
            choice_card(title)
                .glyph(ERASE.0)
                .subtitle(ERASE.2)
                .picked(true)
                .on_pick(Message::Sample),
        ));
    }
    let long_line = translate(LINE.1);
    for line in [LINE.0, LINE.1, long_line.as_str()] {
        samples.push(boxed(
            look,
            choice_card(ERASE.1)
                .glyph(ERASE.0)
                .subtitle(line)
                .on_pick(Message::Sample),
        ));
    }
    samples.extend([
        set(look, Picks::One, 2),
        set(look, Picks::One, 3),
        set(look, Picks::Many, 6),
    ]);
    for state in ["rest", "lit"] {
        let pair = [card(ERASE).picked(true), card(ALONGSIDE)].map(|each| shown(look, each, state).0);
        samples.push(group(look, pair, COLUMN));
    }
    samples.push(group(
        look,
        [
            choice_card(TITLE.0)
                .glyph(ERASE.0)
                .subtitle(ERASE.2)
                .picked(true)
                .on_pick(Message::Sample),
            card(ALONGSIDE),
        ],
        roomy(look),
    ));
    flow(look, Space::S24, samples)
}
