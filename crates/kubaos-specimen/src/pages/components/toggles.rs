//! The components page's "Switches, checkboxes and radio buttons" section: the Switch, Checkbox
//! and Radio pages' samples (`design/mockups/src/pages/atoms/switch.ts`, `checkbox.ts`,
//! `radio.ts`), with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Toggles.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::check::Check;
use kubaos_ui::component::check::Tick;
use kubaos_ui::component::check::checkbox;
use kubaos_ui::component::check::radio;
use kubaos_ui::component::switch::Switch;
use kubaos_ui::component::switch::switch;
use kubaos_ui::layout::row;
use kubaos_ui::layout::split;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::chips::STATES;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Switches, checkboxes and radio buttons",
    lede: Some(
        "A switch off and on, a checkbox empty, partial and full, a radio picked and not, each resting, focused, focused with the signs off, pressed and disabled; a switch halfway across; their words long and translated; a form's checkboxes and a group of radios.",
    ),
    view,
};

/// The Checkbox page's words, short and long.
pub(super) const CHECKBOX_WORDS: (&str, &str) = ("Wi-Fi", "Connect to known networks automatically");

/// The Radio page's words, short and long.
pub(super) const RADIO_WORDS: (&str, &str) = ("Dark", "Follow the time of day, dark after sunset");

/// The ticks a checkbox shows, as the page names them.
const TICKS: [(&str, Tick); 3] = [("empty", Tick::Empty), ("partial", Tick::Partial), ("full", Tick::Full)];

/// The table's columns: the row's name, then one per state.
const COLUMNS: [u16; 6] = [1, 1, 1, 1, 1, 1];

/// The states' heads over a table, after the rows' names.
fn heads<'a>(look: &Look) -> Vec<Element<'a, Message>> {
    std::iter::once("")
        .chain(STATES)
        .map(|head| text(head, Type::Label, look.colors.on_surface_variant))
        .collect()
}

/// A row's name in a table.
fn name<'a>(look: &Look, name: &str) -> Element<'a, Message> {
    text(name.to_owned(), Type::Label, look.colors.on_surface_variant)
}

/// `content` under `title`.
fn titled<'a>(look: &Look, title: &str, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S16)
        .push(text(title.to_owned(), Type::Subheading, look.colors.on_surface))
        .push(content)
        .into()
}

/// `sample` under its `name`.
fn labelled<'a>(look: &Look, name: &str, sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name.to_owned(), Type::Label, look.colors.on_surface_variant))
        .push(sample)
        .into()
}

/// A switch in the `state`th of [`STATES`].
fn switch_in<'a>(look: &Look, s: Switch<Message>, state: usize) -> Element<'a, Message> {
    let live = s.on_toggle(Message::Sample);
    match state {
        0 => live.view(look),
        1 => live.focused(true).view(look),
        2 => live.focused(true).view(&look.with_signs_off(true)),
        3 => live.preview(Preview::Pressed).view(look),
        _ => live.on_toggle_maybe(None).view(look),
    }
}

/// A checkbox or a radio in the `state`th of [`STATES`].
fn check_in<'a>(look: &Look, c: Check<'a, Message>, state: usize) -> Element<'a, Message> {
    let live = c.on_press(Message::Sample);
    match state {
        0 => live.view(look),
        1 => live.focused(true).view(look),
        2 => live.focused(true).view(&look.with_signs_off(true)),
        3 => live.preview(Preview::Pressed).view(look),
        _ => live.on_press_maybe(None).view(look),
    }
}

/// Off and on in every state, then one halfway across.
fn switches<'a>(look: &Look) -> Element<'a, Message> {
    let mut table = split(look, &COLUMNS, Space::S16).center().extend(heads(look));
    for (label, on) in [("Off", false), ("On", true)] {
        table = table.push(name(look, label));
        for state in 0..STATES.len() {
            table = table.push(switch_in(look, switch(on), state));
        }
    }
    let halfway = switch(true).progress(0.5).on_toggle(Message::Sample).view(look);
    titled(
        look,
        "Switches",
        stack(look, Space::S16)
            .push(table)
            .push(labelled(look, "Halfway", halfway)),
    )
}

/// Every tick in every state, the words short, long and translated, and a form's row.
fn checkboxes<'a>(look: &Look) -> Element<'a, Message> {
    let (short, long) = CHECKBOX_WORDS;
    let mut table = split(look, &COLUMNS, Space::S16).center().extend(heads(look));
    for (label, tick) in TICKS {
        table = table.push(name(look, label));
        for state in 0..STATES.len() {
            table = table.push(check_in(look, checkbox(short, tick), state));
        }
    }
    let words = stack(look, Space::S16).extend(
        [short, long, translated(long)].map(|label| checkbox(label, Tick::Full).on_press(Message::Sample).view(look)),
    );
    let form = row(look, Space::S32)
        .push(
            checkbox("Select all", Tick::Partial)
                .on_press(Message::Sample)
                .view(look),
        )
        .push(checkbox("Wi-Fi", Tick::Full).on_press(Message::Sample).view(look))
        .push(checkbox("Bluetooth", Tick::Empty).on_press(Message::Sample).view(look))
        .push(checkbox::<Message>("VPN", Tick::Full).view(look));
    titled(
        look,
        "Checkboxes",
        stack(look, Space::S24)
            .push(table)
            .push(labelled(look, "Its label", words))
            .push(labelled(look, "A form", form)),
    )
}

/// Picked and not in every state, the words short, long and translated, and a group of three.
fn radios<'a>(look: &Look) -> Element<'a, Message> {
    let (short, long) = RADIO_WORDS;
    let mut table = split(look, &COLUMNS, Space::S16).center().extend(heads(look));
    for (label, picked) in [("Not picked", false), ("Picked", true)] {
        table = table.push(name(look, label));
        for state in 0..STATES.len() {
            table = table.push(check_in(look, radio(short, picked), state));
        }
    }
    let words = stack(look, Space::S16)
        .extend([short, long, translated(long)].map(|label| radio(label, true).on_press(Message::Sample).view(look)));
    let group = row(look, Space::S24).extend(
        ["Light", "Dark", "Follow the time of day"]
            .into_iter()
            .enumerate()
            .map(|(i, label)| radio(label, i == 1).on_press(Message::Sample).view(look)),
    );
    titled(
        look,
        "Radio buttons",
        stack(look, Space::S24)
            .push(table)
            .push(labelled(look, "Its label", words))
            .push(labelled(look, "A group", group)),
    )
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    stack(look, Space::S32)
        .push(switches(look))
        .push(checkboxes(look))
        .push(radios(look))
        .into()
}
