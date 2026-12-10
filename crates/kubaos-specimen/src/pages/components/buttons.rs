//! The components page's "Buttons" section: the Button page's samples
//! (`design/mockups/src/pages/atoms/button.ts`), with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Buttons.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Button;
use kubaos_ui::component::button::ButtonColour;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::button::button;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::row;
use kubaos_ui::layout::split;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::size_name;
use super::samples::translated;
use super::samples::words;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Buttons",
    lede: Some(
        "Filled, Tonal, Text, Danger, Success and Warning, in small, regular and large, each resting, hovered, pressed, focused, focused with the signs off, and disabled; Tonal and Text in the sharing colour and Text in the error's; their words long and translated; a button holding its alternatives' width, held ones, disclosing ones, and short labels at their least width.",
    ),
    view,
};

/// The states a label button is shown in, left to right.
const STATES: [&str; 6] = ["Resting", "Hovered", "Pressed", "Focused", "Signs off", "Disabled"];

/// The states each half of a table shows: a table of all six squeezes a large button, so each
/// table is two, resting to pressed, then focused to disabled.
const HALVES: [[usize; 3]; 2] = [[0, 1, 2], [3, 4, 5]];

/// A half table's columns: the row's name, then one per state.
const COLUMNS: [u16; 4] = [1, 1, 1, 1];

/// The rows in a colour other than the accent: Tonal and Text sharing, sm, and Text in the error's,
/// sm and md, with the words and symbol each shows.
const COLOURED: [(Kind, ButtonSize, ButtonColour, &str, &str, Icon); 4] = [
    (
        Kind::Tonal,
        ButtonSize::Sm,
        ButtonColour::Sharing,
        "Share this screen",
        "Share the whole left screen",
        Icon::DesktopWindows,
    ),
    (
        Kind::Text,
        ButtonSize::Sm,
        ButtonColour::Sharing,
        "Region",
        "Draw a region to share",
        Icon::ScreenshotRegion,
    ),
    (
        Kind::Text,
        ButtonSize::Sm,
        ButtonColour::Error,
        "Delete",
        "Delete the downloaded files",
        Icon::Delete,
    ),
    (
        Kind::Text,
        ButtonSize::Md,
        ButtonColour::Error,
        "Delete",
        "Delete the downloaded files",
        Icon::Delete,
    ),
];

/// The held kinds the page shows: a quiet reset, a Tonal step, a Danger one.
const HELD: [(Kind, &str, Icon); 3] = [
    (Kind::Text, "Reset", Icon::RestartAlt),
    (Kind::Tonal, "Forget", Icon::Delete),
    (Kind::Danger, "Erase", Icon::Delete),
];

/// Show and Hide: the labels a disclosure line's button changes between.
const SHOW_HIDE: [&str; 2] = ["Show", "Hide"];

/// `b` in the `state`th of [`STATES`].
fn in_state<'a>(look: &Look, b: Button<'a, Message>, state: usize) -> Element<'a, Message> {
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

/// A kind's sample button at `size` reading `label`, with its symbol.
fn sample(kind: Kind, size: ButtonSize, label: &'static str) -> Button<'static, Message> {
    let shown = words(kind);
    let b = button::<Message>(label).kind(kind).size(size);
    if shown.trailing {
        b.trailing_icon(shown.icon)
    } else {
        b.icon(shown.icon)
    }
}

/// A row's name in a table, as the Button page names it: kind, size and a colour that isn't the
/// accent.
fn row_name(kind: Kind, size: ButtonSize, colour: Option<&str>) -> String {
    let size = size.name().to_lowercase();
    match colour {
        Some(colour) => format!("{} {size}, {colour}", kind.name()),
        None => format!("{} {size}", kind.name()),
    }
}

/// A table row's button, made again for each state.
type Make = Box<dyn Fn() -> Button<'static, Message>>;

/// `rows`, each a name and the button it shows, in every state under `title`.
fn states_table<'a>(look: &Look, title: &str, rows: &[(String, Make)]) -> Element<'a, Message> {
    let c = look.colors;
    let mut tables = stack(look, Space::S12).push(text(title.to_owned(), Type::Subheading, c.on_surface));
    for half in HALVES {
        let heads = std::iter::once("")
            .chain(half.map(|state| STATES[state]))
            .map(|head| text(head, Type::Label, c.on_surface_variant));
        let mut table = split(look, &COLUMNS, Space::S16)
            .center()
            .extend(heads.collect::<Vec<_>>());
        for (name, make) in rows {
            table = table.push(text(name.clone(), Type::Label, c.on_surface_variant));
            for state in half {
                table = table.push(in_state(look, make(), state));
            }
        }
        tables = tables.push(table);
    }
    tables.into()
}

/// Every kind at `size`, in every state.
fn kinds_at<'a>(look: &Look, size: ButtonSize) -> Element<'a, Message> {
    let rows = Kind::ALL.map(|kind| {
        let make: Make = Box::new(move || sample(kind, size, words(kind).short));
        (row_name(kind, size, None), make)
    });
    states_table(look, &size_name(size), &rows)
}

/// Tonal and Text in the sharing colour and Text in the error's, in every state.
fn coloured<'a>(look: &Look) -> Element<'a, Message> {
    let rows = COLOURED.map(|(kind, size, colour, short, _, glyph)| {
        let name = if colour == ButtonColour::Sharing {
            "sharing"
        } else {
            "error"
        };
        let make: Make = Box::new(move || {
            button::<Message>(short)
                .kind(kind)
                .size(size)
                .colour(colour)
                .icon(glyph)
        });
        (row_name(kind, size, Some(name)), make)
    });
    states_table(look, "In colour", &rows)
}

/// Each sample's words short, long and translated, one length a line.
fn lengths<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let mut lines = stack(look, Space::S16).push(text("Words", Type::Subheading, c.on_surface));
    for kind in Kind::ALL {
        let shown = words(kind);
        lines = lines.push(
            stack(look, Space::S8)
                .push(text(kind.name(), Type::Label, c.on_surface_variant))
                .push(
                    row(look, Space::S16)
                        .center()
                        .push(
                            sample(kind, ButtonSize::Md, shown.short)
                                .on_press(Message::Sample)
                                .view(look),
                        )
                        .push(
                            sample(kind, ButtonSize::Md, shown.long)
                                .on_press(Message::Sample)
                                .view(look),
                        ),
                )
                .push(
                    sample(kind, ButtonSize::Md, translated(shown.long))
                        .on_press(Message::Sample)
                        .view(look),
                ),
        );
    }
    for (kind, size, colour, short, long, glyph) in COLOURED {
        // The page words the error's Text at md only.
        if colour == ButtonColour::Error && size == ButtonSize::Sm {
            continue;
        }
        let name = if colour == ButtonColour::Sharing {
            "sharing"
        } else {
            "error"
        };
        let at = |label: &'static str| {
            button::<Message>(label)
                .kind(kind)
                .size(size)
                .colour(colour)
                .icon(glyph)
                .on_press(Message::Sample)
                .view(look)
        };
        lines = lines.push(
            stack(look, Space::S8)
                .push(text(
                    format!("{}, {name}", kind.name()),
                    Type::Label,
                    c.on_surface_variant,
                ))
                .push(row(look, Space::S16).center().push(at(short)).push(at(long)))
                .push(at(translated(long))),
        );
    }
    lines.into()
}

/// The held kinds side by side, sm: live, or drawn `held` of the way through their hold.
fn held_row<'a>(look: &Look, held: Option<f32>) -> Element<'a, Message> {
    row(look, Space::S16)
        .center()
        .extend(HELD.map(|(kind, label, glyph)| {
            let b = button::<Message>(label).kind(kind).size(ButtonSize::Sm).icon(glyph);
            match held {
                Some(held) => b.held(held),
                None => b.on_hold(Message::Sample),
            }
            .view(look)
        }))
        .into()
}

/// The variants: alternatives, held, disclosing, a destroying antagonist beside a quiet one, and
/// short labels at their least width.
fn variants<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let labelled = |name: &str, sample: Element<'a, Message>| -> Element<'a, Message> {
        stack(look, Space::S8)
            .push(text(name.to_owned(), Type::Label, c.on_surface_variant))
            .push(sample)
            .into()
    };
    let show_hide = row(look, Space::S16)
        .center()
        .extend(SHOW_HIDE.into_iter().enumerate().map(|(i, label)| {
            button::<Message>(label)
                .kind(Kind::Text)
                .size(ButtonSize::Sm)
                .alternatives(&SHOW_HIDE)
                .disclosure(i == 1)
                .on_press(Message::Sample)
                .view(look)
        }));
    let disclosing = row(look, Space::S16).center().extend([false, true].map(|open| {
        button::<Message>("More")
            .kind(Kind::Tonal)
            .size(ButtonSize::Sm)
            .disclosure(open)
            .on_press(Message::Sample)
            .view(look)
    }));
    let destroying = row(look, Space::S16)
        .center()
        .push(
            button::<Message>("Close")
                .kind(Kind::Text)
                .on_press(Message::Sample)
                .view(look),
        )
        .push(
            button::<Message>("Delete")
                .kind(Kind::Text)
                .colour(ButtonColour::Error)
                .icon(Icon::Delete)
                .on_press(Message::Sample)
                .view(look),
        );
    let short = row(look, Space::S16)
        .center()
        .extend(ButtonSize::ALL.into_iter().flat_map(|size| {
            [Kind::Filled, Kind::Text].map(|kind| {
                button::<Message>("OK")
                    .kind(kind)
                    .size(size)
                    .on_press(Message::Sample)
                    .view(look)
            })
        }));
    let bare = button::<Message>("Authenticate").on_press(Message::Sample).view(look);
    stack(look, Space::S16)
        .push(text("Variants", Type::Subheading, c.on_surface))
        .push(labelled("Holding its alternatives' width", show_hide.into()))
        .push(labelled("Held", held_row(look, None)))
        .push(labelled("Held, halfway", held_row(look, Some(0.5))))
        .push(labelled("Disclosing", disclosing.into()))
        .push(labelled("Error beside a quiet one", destroying.into()))
        .push(labelled("A short label at its least width", short.into()))
        .push(labelled("No icon", bare))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut sections = stack(look, Space::S32);
    for size in ButtonSize::ALL {
        sections = sections.push(kinds_at(look, size));
    }
    sections
        .push(coloured(look))
        .push(lengths(look))
        .push(variants(look))
        .into()
}
