//! The components page's "Errors" section: the `ErrorBlock` page's
//! (`design/mockups/src/pages/molecules/error-block.ts`) samples, with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Errors.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::error::error_block;
use kubaos_ui::component::error::log;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::fill;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use super::Section;
use super::logs::INSTALL;
use super::samples::COLUMN;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Errors",
    lede: Some(
        "What broke and what to do next, its rail lit in the error colour, with the screen's actions and the log behind it; a long message a step down; words long and translated.",
    ),
    view,
};

/// The message and the hint, long.
pub(super) const LONG: [&str; 2] = [
    "Fuck. Couldn't partition /dev/nvme0n1: something still has it mounted, so the table can't be rewritten.",
    "Unmount it in a terminal and try again, or save the log and go read it: it has the gory details.",
];

const MESSAGE: &str = "Fuck. The disk is busy.";
const HINT: &str = "Something still has /dev/nvme0n1 mounted. Unmount it and try again.";
const COMMAND: [&str; 2] = [
    "sgdisk --zap-all /dev/nvme0n1 exited 2: Problem opening /dev/nvme0n1 for reading! Error is 16 (Device or resource busy).",
    "The log has the gory details. Try again, or save it and go read it.",
];
/// The hint the page shows short.
const SHORT: &str = "Try again.";

/// The failed screen's actions and its log under an error.
fn on_screen<'a>(look: &Look, toggle: &'static str) -> Element<'a, Message> {
    let button = |words: &'static str, icon| button(words).icon(icon).on_press(Message::Sample);
    let actions = row(look, Space::S12)
        .center()
        .push(button(toggle, Icon::Terminal).kind(Kind::Text).view(look))
        .push(fill())
        .push(button("Save log", Icon::Save).kind(Kind::Tonal).view(look))
        .push(button("Try again", Icon::RestartAlt).view(look));
    stack(look, Space::S16)
        .width(Extent::Fill)
        .push(error_block(look, MESSAGE, HINT))
        .push(actions)
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let opened = stack(look, Space::S16)
        .width(Extent::Fill)
        .push(on_screen(look, "Hide log"))
        .push(log(look, &INSTALL));
    let mut drawn = vec![
        opened.into(),
        on_screen(look, "Show log"),
        error_block(look, COMMAND[0], COMMAND[1]),
    ];
    drawn.extend([LONG[0], translated(LONG[0])].map(|message| error_block(look, message, HINT)));
    drawn.extend([SHORT, LONG[1], translated(LONG[1])].map(|hint| error_block(look, MESSAGE, hint)));
    drawn.push(error_block(look, MESSAGE, SHORT));
    drawn.push(error_block(look, LONG[0], LONG[1]));
    flow(look, Space::S24, drawn.into_iter().map(|each| within(COLUMN, each)))
}
