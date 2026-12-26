//! The components page's "Tasks" section: the Task page's
//! (`design/mockups/src/pages/molecules/task.ts`) samples, with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Tasks.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::task::Task;
use kubaos_ui::component::task::task;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::roomy;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Tasks",
    lede: Some(
        "Things to try, ticked once done: words alone, something to type, done, a list of three with one done and with two, and a line short, long and translated, then wrapping in a window.",
    ),
    view,
};

/// The line under the sum's title, short and long.
pub(super) const LINE: (&str, &str) = (
    "Sums",
    "Sums answer as you type, units and currencies too, and Enter copies the answer",
);

fn open() -> Task<Message> {
    task("Open it", "Super + Space")
}

fn wifi() -> Task<Message> {
    task("Try", "A setting, no Settings app")
        .typed("wifi")
        .after(", then Enter")
}

fn sum(line: &str) -> Task<Message> {
    task("Try", line).typed("12*7")
}

/// A task in a panel's room.
fn one<'a>(look: &Look, task: Task<Message>) -> Element<'a, Message> {
    within(f32::from(Size::Panel.px()), task.view(look))
}

/// The three of first boot's Try it, `done` as given, `space.s12` apart.
fn three<'a>(look: &Look, done: [bool; 3]) -> Element<'a, Message> {
    let tasks = [open(), wifi(), sum("Sums answer as you type")]
        .into_iter()
        .zip(done)
        .map(|(task, done)| task.done(done).view(look));
    within(f32::from(Size::Panel.px()), stack(look, Space::S12).extend(tasks))
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let long = translate(LINE.1);
    let samples = [
        one(look, open()),
        one(look, wifi().on_press(Message::Sample)),
        one(look, wifi().done(true)),
        three(look, [true, false, false]),
        three(look, [true, true, false]),
    ]
    .into_iter()
    .chain([LINE.0, LINE.1, long.as_str()].map(|line| one(look, sum(line))))
    .chain([within(roomy(look), sum("Sums answer as you type").view(look))]);
    flow(look, Space::S24, samples)
}
