//! The components page's "Icon buttons" section: the IconButton page's samples
//! (`design/mockups/src/pages/atoms/icon-button.ts`), with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/IconButtons.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::IconButton;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::button::icon_button;
use kubaos_ui::icon::Icon;
use kubaos_ui::icon::Morph;
use kubaos_ui::layout::row;
use kubaos_ui::layout::split;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::size_name;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Icon buttons",
    lede: Some(
        "Circles as tall as the label buttons of each size, in every kind: resting, hovered, pressed, focused, focused with the signs off, and disabled. The label is required: it shows in a hint on hover and while focused. A symbol that morphs, held ones, and each label short, long and translated.",
    ),
    view,
};

/// The states an icon button is shown in, left to right.
const STATES: [&str; 6] = ["Resting", "Hovered", "Pressed", "Focused", "Signs off", "Disabled"];

/// A table's columns: the row's name, then one per state.
const COLUMNS: [u16; 7] = [2, 1, 1, 1, 1, 1, 1];

/// What an icon button of each kind shows on the IconButton page (`SAMPLES` in
/// `design/mockups/src/pages/atoms/icon-button.ts`): its symbol and its label, short and long.
pub(super) fn sample_words(kind: Kind) -> (Icon, &'static str, &'static str) {
    match kind {
        Kind::Filled => (Icon::Add, "New", "New snapshot of the home folder"),
        Kind::Tonal => (Icon::Settings, "Settings", "Settings for notifications and sounds"),
        Kind::Text => (Icon::Close, "Close", "Close the panel and go back"),
        Kind::Danger => (Icon::PowerSettingsNew, "Shut down", "Shut down the computer now"),
        Kind::Success => (Icon::Check, "Finish", "Finish and restart the computer"),
        Kind::Warning => (Icon::RestartAlt, "Restart now", "Restart now and lose the open windows"),
    }
}

/// A held button's label: a settings row's reset.
const HELD: &str = "Hold to reset to 10 min";

/// `b` in the `state`th of [`STATES`].
fn in_state<'a>(look: &Look, b: IconButton<'a, Message>, state: usize) -> Element<'a, Message> {
    let pressable = b.on_press(Message::Sample);
    match state {
        0 => pressable.view(look),
        1 => pressable.preview(Preview::Hovered).view(look),
        2 => pressable.preview(Preview::Pressed).view(look),
        3 => pressable.focused(true).view(look),
        4 => pressable.focused(true).view(&Look {
            signs_off: true,
            ..*look
        }),
        _ => pressable.on_press_maybe(None).view(look),
    }
}

/// Every kind at `size`, in every state, rows 40 apart so a focused button's hint has room under
/// it.
fn kinds_at<'a>(look: &Look, size: ButtonSize) -> Element<'a, Message> {
    let c = look.colors;
    let heads = std::iter::once("")
        .chain(STATES)
        .map(|head| text(head, Type::Label, c.on_surface_variant));
    let mut rows = stack(look, Space::S40).push(split(look, &COLUMNS, Space::S16).center().extend(heads.collect::<Vec<_>>()));
    for kind in Kind::ALL {
        let (glyph, short, _) = sample_words(kind);
        let mut line = split(look, &COLUMNS, Space::S16).center().push(text(
            format!("{} {}", kind.name(), size.name().to_lowercase()),
            Type::Label,
            c.on_surface_variant,
        ));
        for state in 0..STATES.len() {
            line = line.push(in_state(
                look,
                icon_button(glyph, short).kind(kind).size(size),
                state,
            ));
        }
        rows = rows.push(line);
    }
    stack(look, Space::S12)
        .push(text(size_name(size), Type::Subheading, c.on_surface))
        .push(rows)
        .into()
}

/// `sample` under its name.
fn labelled<'a>(look: &Look, name: &str, sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name.to_owned(), Type::Label, look.colors.on_surface_variant))
        .push(sample)
        .into()
}

/// Every kind at md, focused so its hint shows: the page's variants.
fn variants<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let kinds = row(look, Space::S48).extend(Kind::ALL.map(|kind| {
        let (glyph, short, _) = sample_words(kind);
        icon_button::<Message>(glyph, short)
            .kind(kind)
            .on_press(Message::Sample)
            .focused(true)
            .view(look)
    }));
    let morphing = icon_button::<Message>(Icon::PlayArrow, "Play")
        .morph(Morph::PlayPause, false)
        .on_press(Message::Sample)
        .view(look);
    let paused = icon_button::<Message>(Icon::PlayArrow, "Pause")
        .morph(Morph::PlayPause, true)
        .on_press(Message::Sample)
        .view(look);
    // The live one at rest; the one stopped halfway lit, so its hint shows.
    let held = |held: Option<f32>| {
        let b = icon_button::<Message>(Icon::RestartAlt, HELD)
            .kind(Kind::Text)
            .size(ButtonSize::Sm);
        match held {
            Some(held) => b.held(held).focused(true),
            None => b.on_hold(Message::Sample),
        }
        .view(look)
    };
    // Blocks 40 apart, so a focused button's hint has room under it.
    stack(look, Space::S40)
        .push(text("Variants", Type::Subheading, c.on_surface))
        .push(labelled(look, "Every kind", kinds))
        .push(labelled(
            look,
            "A morphing symbol",
            row(look, Space::S16).push(morphing).push(paused),
        ))
        .push(labelled(look, "Held", held(None)))
        .push(labelled(look, "Held, halfway", held(Some(0.5))))
        .into()
}

/// Each kind's label short, long and translated, in its hint.
fn lengths<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let mut lines = stack(look, Space::S40).push(text("Words", Type::Subheading, c.on_surface));
    let lit = |glyph: Icon, kind: Kind, label: &'static str| {
        icon_button::<Message>(glyph, label)
            .kind(kind)
            .on_press(Message::Sample)
            .focused(true)
            .view(look)
    };
    for kind in Kind::ALL {
        let (glyph, short, long) = sample_words(kind);
        lines = lines.push(labelled(
            look,
            kind.name(),
            stack(look, Space::S40)
                .push(lit(glyph, kind, short))
                .push(lit(glyph, kind, long))
                .push(lit(glyph, kind, translated(long))),
        ));
    }
    lines
        .push(labelled(
            look,
            "No picture to miss",
            lit(Icon::MoreTime, Kind::Tonal, "Add five minutes"),
        ))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut sections = stack(look, Space::S32);
    for size in ButtonSize::ALL {
        sections = sections.push(kinds_at(look, size));
    }
    sections.push(variants(look)).push(lengths(look)).into()
}
