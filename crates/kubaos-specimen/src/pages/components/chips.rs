//! The components page's "Chips" section: the Chip page's samples
//! (`design/mockups/src/pages/atoms/chip.ts`), with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Chips.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::chip::Chip;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::row;
use kubaos_ui::layout::split;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Chips",
    lede: Some(
        "Neutral, Selected, Accent, Cold, Warning and Filled, plain and pressable, each resting, focused, focused with the signs off, pressed and disabled, and the close button in each; with an icon, removable, both, its icon alone and with a tooltip; their words long and translated; a toggling one, off, and a picker's row, one on.",
    ),
    view,
};

/// What each kind shows on the Chip page (`SAMPLES` in
/// `design/mockups/src/pages/atoms/chip.ts`): its words, short and long, and its symbol.
pub(super) fn chip_words(kind: ChipKind) -> (&'static str, &'static str, Icon) {
    match kind {
        ChipKind::Neutral => ("US", "English (US, international)", Icon::Keyboard),
        ChipKind::Selected => ("Mac accents", "Mac accents on the Option key", Icon::KeyboardOptionKey),
        ChipKind::Accent => ("Default", "Recommended for this computer", Icon::Star),
        ChipKind::Cold => ("Demo", "Preview of the next release", Icon::Info),
        ChipKind::Warning => ("Not saved", "2 apps aren't done: Zed, kitty", Icon::Warning),
        ChipKind::Filled => ("Reboot", "Reboot to finish the update", Icon::RestartAlt),
    }
}

/// The states a pressable chip is shown in, left to right, as the page's state matrix has them.
pub(super) const STATES: [&str; 5] = ["Resting", "Focused", "Signs off", "Pressed", "Disabled"];

/// The table's columns: the row's name, then one per state.
const COLUMNS: [u16; 6] = [1, 1, 1, 1, 1, 1];

/// The page's own picker, a row of toggling chips with one on: its stage's choices.
const PICKER: [&str; 7] = [
    "Live",
    "Rest",
    "Hovered",
    "Pressed",
    "Focused",
    "Focused · signs off",
    "Disabled",
];

/// A pressable chip `c` in the `state`th of [`STATES`].
fn in_state<'a>(look: &Look, c: Chip<'a, Message>, state: usize) -> Element<'a, Message> {
    let pressable = c.on_press(Message::Sample);
    match state {
        0 => pressable.view(look),
        1 => pressable.focused(true).view(look),
        2 => pressable.focused(true).view(&look.with_signs_off(true)),
        3 => pressable.preview(Preview::Pressed).view(look),
        _ => pressable.disabled(true).view(look),
    }
}

/// A removable, pressable chip `c` with its close button in the `state`th of [`STATES`]; disabled,
/// the whole chip is.
fn close_in_state<'a>(look: &Look, c: Chip<'a, Message>, state: usize) -> Element<'a, Message> {
    let removable = c.on_press(Message::Sample).on_remove(Message::Sample);
    match state {
        0 => removable.view(look),
        1 => removable.close_focused(true).view(look),
        2 => removable.close_focused(true).view(&look.with_signs_off(true)),
        3 => removable.close_preview(Preview::Pressed).view(look),
        _ => removable.disabled(true).view(look),
    }
}

/// `sample` under its `name`.
fn labelled<'a>(look: &Look, name: &str, sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name.to_owned(), Type::Label, look.colors.on_surface_variant))
        .push(sample)
        .into()
}

/// `content` under `title`.
fn titled<'a>(look: &Look, title: &str, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S16)
        .push(text(title.to_owned(), Type::Subheading, look.colors.on_surface))
        .push(content)
        .into()
}

/// Each kind plain, then a chip with an icon, a removable one, one of its icon alone and a
/// pressable one with a tooltip.
fn variants<'a>(look: &Look) -> Element<'a, Message> {
    let (neutral, _, keyboard) = chip_words(ChipKind::Neutral);
    let kinds = row(look, Space::S24)
        .extend(ChipKind::ALL.map(|kind| labelled(look, kind.name(), chip(kind, chip_words(kind).0).view(look))));
    let more = row(look, Space::S24)
        .push(labelled(
            look,
            "With an icon",
            chip(ChipKind::Neutral, neutral).icon(keyboard).view(look),
        ))
        .push(labelled(
            look,
            "Removable",
            chip(ChipKind::Neutral, neutral).on_remove(Message::Sample).view(look),
        ))
        .push(labelled(
            look,
            "With an icon, removable",
            chip(ChipKind::Neutral, neutral)
                .icon(keyboard)
                .on_remove(Message::Sample)
                .view(look),
        ))
        .push(labelled(
            look,
            "Its icon alone",
            chip(ChipKind::Neutral, neutral).icon(keyboard).icon_only().view(look),
        ))
        .push(labelled(
            look,
            "Pressable, with a tooltip",
            chip(ChipKind::Selected, "5 min")
                .on_press(Message::Sample)
                .tooltip("Five minutes")
                .view(look),
        ));
    titled(look, "Variants", stack(look, Space::S24).push(kinds).push(more))
}

/// Every kind pressable in every state, then the close button of a Neutral and a Filled chip.
fn states<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let heads = std::iter::once("")
        .chain(STATES)
        .map(|head| text(head, Type::Label, c.on_surface_variant));
    let mut table = split(look, &COLUMNS, Space::S16)
        .center()
        .extend(heads.collect::<Vec<_>>());
    for kind in ChipKind::ALL {
        table = table.push(text(kind.name(), Type::Label, c.on_surface_variant));
        for state in 0..STATES.len() {
            table = table.push(in_state(look, chip(kind, chip_words(kind).0), state));
        }
    }
    for kind in [ChipKind::Neutral, ChipKind::Filled] {
        table = table.push(text(
            format!("{}, its close", kind.name()),
            Type::Label,
            c.on_surface_variant,
        ));
        for state in 0..STATES.len() {
            table = table.push(close_in_state(look, chip(kind, chip_words(kind).0), state));
        }
    }
    titled(look, "States", table)
}

/// Each kind with its symbol, its words short, long and translated.
fn words<'a>(look: &Look) -> Element<'a, Message> {
    let mut lines = stack(look, Space::S16);
    for kind in ChipKind::ALL {
        let (short, long, glyph) = chip_words(kind);
        let at = |label: &'static str| chip::<Message>(kind, label).icon(glyph).view(look);
        lines = lines.push(labelled(
            look,
            kind.name(),
            row(look, Space::S16)
                .push(at(short))
                .push(at(long))
                .push(at(translated(long))),
        ));
    }
    titled(look, "Words", lines)
}

/// One chip beside a title, a row of removable ones, a toggling one turned off, and a picker's row.
fn counts<'a>(look: &Look) -> Element<'a, Message> {
    let many = row(look, Space::S8).extend(
        ["US", "Polish", "German (no dead keys)"]
            .map(|label| chip(ChipKind::Neutral, label).on_remove(Message::Sample).view(look)),
    );
    let picker = row(look, Space::S8).extend(PICKER.into_iter().enumerate().map(|(i, label)| {
        chip(ChipKind::Selected, label)
            .toggled(i == 0)
            .on_press(Message::Sample)
            .view(look)
    }));
    let toggling = chip(ChipKind::Selected, chip_words(ChipKind::Selected).0)
        .toggled(false)
        .on_press(Message::Sample)
        .view(look);
    let lines = stack(look, Space::S16)
        .push(labelled(
            look,
            "One",
            chip(ChipKind::Accent, chip_words(ChipKind::Accent).0).view(look),
        ))
        .push(labelled(look, "Many", many))
        .push(labelled(look, "Toggling, off", toggling))
        .push(labelled(look, "A picker, one on", picker));
    titled(look, "Counts and toggling", lines)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    stack(look, Space::S32)
        .push(variants(look))
        .push(states(look))
        .push(words(look))
        .push(counts(look))
        .into()
}
