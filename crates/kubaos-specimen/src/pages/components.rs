//! The components page: every component of the closed set, each kind and size, resting, focused
//! and disabled, one section after another.
//!
//! Each section is a module of its own under `components/`, and `qml/specimen/sections/` holds the
//! same section drawn with `KubaOS.Components`, by the same name. A new component adds its module,
//! its `mod` line and its line in [`SECTIONS`], and its QML file and its line in
//! `qml/specimen/Components.qml`, at the same place: parity holds the two pages to the same boxes,
//! in order. What more than one section draws is in `samples`.
//!
//! # Owns
//!
//! - The order of the sections, and laying them out as the page, or a part of it alone ([`Part`]).
//!
//! # Not here
//!
//! - What each section shows: its module. The page's header and the bar: [`super`].

mod backdrops;
mod badges;
mod banners;
mod button_bars;
mod buttons;
mod calendars;
mod cards;
mod chips;
mod choice_cards;
mod collapsibles;
mod containers;
mod description_lists;
pub(crate) mod dialogs;
mod elevation;
mod empty_states;
mod errors;
mod fields;
mod figures;
mod focus_rings;
mod headers;
mod hints;
mod icon_buttons;
mod icon_tiles;
mod keycaps;
mod layouts;
mod lists;
mod logs;
mod marquees;
mod media;
pub mod menus;
mod meters;
mod notes;
mod order_lists;
pub mod page_scroll;
mod picture_choices;
mod pills;
mod progress;
mod progress_panels;
mod prompts;
mod rings;
mod rolling_numbers;
mod samples;
pub mod scrolling_lists;
mod selects;
mod sheets;
mod shortcuts;
mod skeletons;
mod sliders;
mod stacks;
mod steppers;
mod steps;
mod tables;
mod tabs;
mod tasks;
mod tiles;
mod toasts;
mod toggles;
mod tooltips;

use std::iter;

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::layout::section;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use crate::specimen::Message;

/// One section of the page: a titled part, its lede, and the samples under them.
#[derive(Debug)]
pub struct Section {
    pub title: &'static str,
    pub lede: Option<&'static str>,
    pub view: fn(&Look) -> Element<'static, Message>,
}

/// The page's sections, in the order they show.
pub(crate) const SECTIONS: &[Section] = &[
    buttons::SECTION,
    icon_buttons::SECTION,
    button_bars::SECTION,
    hints::SECTION,
    fields::SECTION,
    notes::SECTION,
    focus_rings::SECTION,
    elevation::SECTION,
    toggles::SECTION,
    sliders::SECTION,
    tabs::SECTION,
    tiles::SECTION,
    icon_tiles::SECTION,
    badges::SECTION,
    skeletons::SECTION,
    lists::SECTION,
    scrolling_lists::SECTION,
    page_scroll::SECTION,
    headers::SECTION,
    containers::SECTION,
    stacks::SECTION,
    layouts::SECTION,
    chips::SECTION,
    keycaps::SECTION,
    rolling_numbers::SECTION,
    figures::SECTION,
    rings::SECTION,
    marquees::SECTION,
    pills::SECTION,
    tooltips::SECTION,
    shortcuts::SECTION,
    cards::SECTION,
    choice_cards::SECTION,
    sheets::SECTION,
    backdrops::SECTION,
    calendars::SECTION,
    media::SECTION,
    picture_choices::SECTION,
    banners::SECTION,
    steps::SECTION,
    steppers::SECTION,
    tasks::SECTION,
    order_lists::SECTION,
    description_lists::SECTION,
    dialogs::SECTION,
    toasts::SECTION,
    progress::SECTION,
    progress_panels::SECTION,
    meters::SECTION,
    empty_states::SECTION,
    selects::SECTION,
    menus::SECTION,
    prompts::SECTION,
    tables::SECTION,
    collapsibles::SECTION,
    errors::SECTION,
    logs::SECTION,
];

/// What of the page is laid out: all of it, as the window scrolls it, or one part alone, as the
/// checks and the screenshots lay it out. The whole page is about 90,000 pixels tall, and a render
/// of all of it takes gigabytes and minutes; a part is a page of its own, a section's height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The bar, the page's header and every section.
    Whole,
    /// The bar and the page's header, with no section.
    Head,
    /// The section at this place in the page's order alone, with no bar and no header.
    Section(usize),
    /// The bar and the page's header with the page's last two sections under them, so the gap
    /// between the header and a section and the one between two sections are held as well. Laid
    /// out for the checks only: its sections are pictured on their own.
    Gaps,
}

impl Part {
    /// The parts the page is laid out in, a part at a time: the head, each section in its place,
    /// then the gaps.
    pub fn each() -> impl Iterator<Item = Part> {
        iter::once(Part::Head)
            .chain((0..SECTIONS.len()).map(Part::Section))
            .chain(iter::once(Part::Gaps))
    }

    /// Whether the part shows the bar and the page's header.
    pub fn has_head(self) -> bool {
        matches!(self, Part::Whole | Part::Head | Part::Gaps)
    }

    /// Whether the screenshots draw the part: every one but the gaps, whose sections are drawn on
    /// their own.
    pub fn is_pictured(self) -> bool {
        self != Part::Gaps
    }

    /// The part's name in frame and file names: `head`, `gaps`, or the section's title in lower
    /// case, each run of other characters than `a`–`z` and digits a hyphen.
    /// `qml/specimen/main.qml` names the QML section's part the same way, from its title, which
    /// parity pairs them by.
    pub fn slug(self) -> String {
        match self {
            Part::Whole => String::new(),
            Part::Head => "head".to_owned(),
            Part::Gaps => "gaps".to_owned(),
            Part::Section(at) => slug(SECTIONS[at].title),
        }
    }
}

/// `title` in lower case, each run of characters but `a`–`z` and digits one hyphen, none at
/// either end.
fn slug(title: &str) -> String {
    let lower = title.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|word| !word.is_empty())
        .collect();
    words.join("-")
}

/// The sections `part` shows, one after another: every one, the one it is, the last two, or none.
pub fn view<'a>(look: &Look, part: Part) -> Element<'a, Message> {
    let shown: &[Section] = match part {
        Part::Whole => SECTIONS,
        Part::Head => &[],
        Part::Section(at) => &SECTIONS[at..=at],
        Part::Gaps => &SECTIONS[SECTIONS.len() - 2..],
    };
    stack(look, Space::S48)
        .extend(
            shown
                .iter()
                .map(|part| section(look, part.title, part.lede, (part.view)(look))),
        )
        .into()
}

#[cfg(test)]
mod tests;
