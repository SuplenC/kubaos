//! The components page's "Prompts" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Prompts.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::field::Caret;
use kubaos_ui::component::field::State;
use kubaos_ui::component::field::field;
use kubaos_ui::component::field::note;
use kubaos_ui::component::menu::menu;
use kubaos_ui::component::menu::menu_item;
use kubaos_ui::component::menu::menu_popover;
use kubaos_ui::component::menu::menu_separator;
use kubaos_ui::component::prompt::prompt;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Prompts",
    lede: Some(
        "One value asked for in a popover, a menu wide: its label and Enter, the field with all of it selected, its note. It floats under the text it changes, or sits inside a menu.",
    ),
    view,
};

/// The longest of the values the samples ask about.
const NAME: &str = "Times I reached for the phone before getting out of bed this week";

const RULE: &str = "every Monday at 8 in the morning";

/// The samples' values shown translated too.
pub(super) const LONG: [&str; 2] = [NAME, RULE];

const TRY: &str = "Try “every day at 9”, “mondays 8am”, “every 2 hours”, “1st of the month”";

const CANT: &str = "Can't read that. Try “every day at 9”, “mondays 8am”, “every 2 hours”, “1st of the month”";

/// A counter's prompt for `label`, `value` all selected in it; `refused` the reason it can't be
/// taken.
fn floating<'a>(look: &Look, label: &'a str, value: &'a str, refused: Option<&'a str>) -> Element<'a, Message> {
    let state = if refused.is_some() {
        State::Invalid
    } else {
        State::Normal
    };
    let asked = prompt(label, field(value, "").state(state).caret(Caret::all(value)).view(look));
    match refused {
        Some(reason) => asked.note(note(look, reason, true)),
        None => asked,
    }
    .view(look)
}

/// Auto reset's menu, its type box a prompt between its separators, saying `words`.
fn auto<'a>(look: &Look, value: &'a str, words: &'a str, invalid: bool) -> Element<'a, Message> {
    let state = if invalid { State::Invalid } else { State::Normal };
    let rule = prompt(
        "When it resets",
        field(value, "").state(state).caret(Caret::all(value)).view(look),
    )
    .note(note(look, words, invalid))
    .in_menu()
    .view(look);
    let item = |label: &'static str| menu_item(label).on_press(Message::Sample);
    let content = stack(look, Gap::NONE)
        .width(Extent::Fill)
        .push(menu([item("Back").icon(Icon::ArrowBack).view(look)]))
        .push(menu_separator(look))
        .push(rule)
        .push(menu_separator(look))
        .push(menu([
            item("Never").checked(false).view(look),
            item("When it reaches").value("10").checked(false).view(look),
        ]));
    menu_popover(content).view(look)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    grid(look, 3, Space::S24)
        .push(floating(look, "Rename", "Coffee", None))
        .push(floating(look, "Rename", "", None))
        .push(floating(look, "Rename", "", Some("A name can't be empty.")))
        .push(floating(look, "Set value", "3", None))
        .push(floating(look, "Set value", "", None))
        .push(floating(look, "Set value", "3.5", Some("A whole number, 0 or more.")))
        .push(floating(look, "Rename", NAME, None))
        .push(floating(look, "Rename", translated(NAME), None))
        .push(auto(
            look,
            "every day at 9",
            "Resets every day at 9:00. Next: tomorrow, Fri 13 Nov, 9:00",
            false,
        ))
        .push(auto(look, "", TRY, false))
        .push(auto(look, "whenever", CANT, true))
        .push(auto(
            look,
            "daily",
            "Resets every day at 0:00. Next: tomorrow, Fri 13 Nov, 0:00",
            false,
        ))
        .push(auto(look, RULE, TRY, false))
        .push(auto(look, translated(RULE), TRY, false))
        .into()
}
