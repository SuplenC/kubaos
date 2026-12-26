//! The components page's "Progress panels" section: the `ProgressPanel` page's
//! (`design/mockups/src/pages/molecules/progress-panel.ts`) samples, with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/ProgressPanels.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::progress::JobState;
use kubaos_ui::component::progress::progress_panel;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Progress panels",
    lede: Some(
        "A job followed to its end: with no idea how far, part of the way, done, and failed with what it last said; a job that has said nothing; words long and translated, wrapping centred.",
    ),
    view,
};

/// A job's title and what it last said, long.
pub(super) const LONG: [&str; 2] = [
    "Updating KubaOS and every package pinned in your user layer",
    "Fetching 214 packages from the cache, 1.2 GB in all",
];

const TITLE: &str = "Updating KubaOS";
const FETCHING: &str = "Fetching packages";
const NO_ANSWER: &str = "The cache didn't answer";
/// How far the job is.
const PART: JobState = JobState::Running(Some(0.42));

fn view<'a>(look: &Look) -> Element<'a, Message> {
    // Held 0.7 of a turn in, as the mockups' shots hold theirs.
    let held = 0.7 * f32::from(tokens::SPINNER_TURN) / 1000.0;
    let job = |title: &str, state, message: &str| within(COLUMN, progress_panel(look, title, state, message, held));
    let at = |state, message: &str| job(TITLE, state, message);
    let next = button("Next")
        .kind(Kind::Tonal)
        .size(ButtonSize::Sm)
        .icon(Icon::ArrowForward)
        .on_press(Message::Sample)
        .view(look);
    let drawn = [
        at(JobState::Running(None), "Resolving the flake"),
        at(PART, FETCHING),
        at(JobState::Running(Some(0.12)), FETCHING),
        at(JobState::Succeeded, "Reboot to use it"),
        at(JobState::Failed, NO_ANSWER),
        at(PART, ""),
        job("Updating", PART, FETCHING),
        job(LONG[0], PART, FETCHING),
        job(translated(LONG[0]), PART, FETCHING),
        at(PART, "Fetching"),
        at(PART, LONG[1]),
        at(PART, translated(LONG[1])),
        job("Updating", PART, "Fetching"),
        job(LONG[0], PART, LONG[1]),
        next,
    ];
    flow(look, Space::S40, drawn)
}
