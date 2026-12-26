//! The components page's "Steppers" section: the Stepper page's
//! (`design/mockups/src/pages/molecules/stepper.ts`) samples, with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Steppers.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::stepper::stepper;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::roomy;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Steppers",
    lede: Some(
        "A page's own few steps on one line: at the first, along the way and at the last; four steps; a last label short, long and translated; two and five steps; and a long label wrapping in a window.",
    ),
    view,
};

/// Make it yours' steps.
const STEPS: [&str; 3] = ["What for", "Your apps", "Go"];

/// The last step's label, short and long.
pub(super) const LABEL: (&str, &str) = ("Go", "Check what goes on, then install it all");

/// `steps` at `current`, its done steps going back, in a column's room.
fn still<'a>(look: &Look, steps: &[&str], current: usize) -> Element<'a, Message> {
    within(
        COLUMN,
        stepper(steps.iter().copied(), current)
            .on_back(|_| Message::Sample)
            .view(look),
    )
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let long = translate(LABEL.1);
    let labels = [LABEL.0, LABEL.1, long.as_str()];
    let samples = (0..STEPS.len())
        .map(|current| still(look, &STEPS, current))
        .chain([still(look, &["What", "Why", "Yours", "Try it"], 3)])
        .chain(
            labels
                .iter()
                .map(|label| still(look, &["What for", "Your apps", label], 2)),
        )
        .chain([
            still(look, &["Pick", "Go"], 1),
            still(look, &["One", "Two", "Three", "Four", "Five"], 2),
            within(roomy(look), stepper([LABEL.0, "Your apps", "Go"], 1).view(look)),
        ]);
    flow(look, Space::S24, samples)
}
