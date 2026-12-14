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
//! - The order of the sections, and laying them out as the page.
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
mod steps;
mod tables;
mod tabs;
mod tiles;
mod toasts;
mod toggles;
mod tooltips;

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
const SECTIONS: &[Section] = &[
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
    sheets::SECTION,
    backdrops::SECTION,
    calendars::SECTION,
    media::SECTION,
    picture_choices::SECTION,
    banners::SECTION,
    steps::SECTION,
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

pub fn view<'a>(look: &Look) -> Element<'a, Message> {
    stack(look, Space::S48)
        .extend(
            SECTIONS
                .iter()
                .map(|part| section(look, part.title, part.lede, (part.view)(look))),
        )
        .into()
}
