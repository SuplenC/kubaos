//! The components page's "Focus" section: the Focus page's samples (`#/foundations/focus`).
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/FocusRings.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The light itself: `kubaos_ui::focus`.

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::widget;
use iced::widget::container;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::button::button;
use kubaos_ui::focus::Tone;
use kubaos_ui::focus::focus_ring;
use kubaos_ui::icon::Icon;
use kubaos_ui::icon::icon;
use kubaos_ui::layout::row;
use kubaos_ui::layout::split;
use kubaos_ui::layout::stack;
use kubaos_ui::look::radius;
use kubaos_ui::snap::centre;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Focus",
    lede: Some(
        "Keyboard focus lights a control, a neon line inside its edge and a glow outside; the pointer only fills it a step on.",
    ),
    view,
};

/// The words each kind of button shows lit.
fn words(kind: Kind) -> &'static str {
    match kind {
        Kind::Filled => "Continue",
        Kind::Tonal => "Save log",
        Kind::Text => "Back",
        Kind::Danger => "Erase disk",
        Kind::Success => "Finish",
        Kind::Warning => "Restart now",
    }
}

/// The kinds in the order the Focus page lights them: unfilled first, then filled with a tone.
const LIT: [Kind; 4] = [Kind::Tonal, Kind::Text, Kind::Filled, Kind::Danger];

/// Each kind of button, lit, in `look`.
fn lit_buttons<'a>(look: &Look) -> Element<'a, Message> {
    row(look, Space::S16)
        .center()
        .extend(LIT.map(|kind| {
            button::<Message>(words(kind))
                .kind(kind)
                .on_press(Message::Sample)
                .focused(true)
                .view(look)
        }))
        .into()
}

/// The words a quiet sample's button shows, by kind.
fn quiet_words(kind: Kind) -> &'static str {
    match kind {
        Kind::Filled => "Save",
        Kind::Tonal => "Cancel",
        Kind::Text => "Learn more",
        Kind::Danger => "Erase disk",
        Kind::Success => "Finish",
        Kind::Warning => "Restart now",
    }
}

/// The four states as the pointer and keyboard leave a control.
const FOUR: [&str; 4] = ["Rest", "Hovered", "Pressed", "Focused"];

/// Each kind of button in each of [`FOUR`]: hovered and pressed only fill a step on.
fn quiet<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let heads = std::iter::once("Control")
        .chain(FOUR)
        .map(|head| text(head, Type::Label, c.on_surface_variant));
    let mut table = split(look, &[1, 1, 1, 1, 1], Space::S16)
        .center()
        .extend(heads.collect::<Vec<_>>());
    for kind in [Kind::Tonal, Kind::Filled, Kind::Text, Kind::Danger] {
        table = table.push(text(format!("{kind:?} button"), Type::Label, c.on_surface_variant));
        for state in 0..FOUR.len() {
            let b = button::<Message>(quiet_words(kind))
                .kind(kind)
                .on_press(Message::Sample);
            let b = match state {
                1 => b.preview(Preview::Hovered),
                2 => b.preview(Preview::Pressed),
                3 => b.focused(true),
                _ => b,
            };
            table = table.push(b.view(look));
        }
    }
    table.into()
}

/// Every tone the line lights in, as the Focus page lists them.
const TONES: [(&str, Tone); 6] = [
    ("accent", Tone::Accent),
    ("cold", Tone::Cold),
    ("error", Tone::Error),
    ("success", Tone::Success),
    ("warning", Tone::Warning),
    ("sharing", Tone::Sharing),
];

/// A tile's shape, a symbol on `fill` in `ink`, lit in `tone`: off is outlined, on is filled.
fn tile<'a>(look: &Look, tone: Tone, on: bool) -> Element<'a, Message> {
    let c = look.colors;
    let (fill, ink) = if on {
        let ink = match tone {
            Tone::Accent => c.on_primary,
            Tone::Cold => c.on_cold,
            Tone::Error => c.on_error,
            _ => c.surface,
        };
        (tone.tube(look), ink)
    } else {
        (c.surface_container_highest, c.on_surface_variant)
    };
    let (outline, width) = if on {
        (Color::TRANSPARENT, 0.0)
    } else {
        (look.outline_soft(), look.hairline())
    };
    let side = f32::from(Size::ControlLg.px());
    let shape = widget::container(centre(look.scale, icon(look, Icon::Wifi, Type::Heading.icon(), ink)))
        .width(side)
        .height(side)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border {
                color: outline,
                width,
                radius: radius(Radius::Control).into(),
            },
            ..container::Style::default()
        });
    focus_ring(look, shape, Radius::Control, true, tone).filled(on).into()
}

/// Every tone on a tile that is off and one filled with it, lit: signs on and off at night, then by
/// day.
fn tones<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let off = look.with_signs_off(true);
    let heads = ["Tone", "Signs on", "Signs off"].map(|head| text(head, Type::Label, c.on_surface_variant));
    let mut table = split(look, &[1, 2, 2], Space::S16).center().extend(heads);
    for (name, tone) in TONES {
        table = table
            .push(text(name, Type::BodyStrong, c.on_surface))
            .push(
                row(look, Space::S16)
                    .push(tile(look, tone, false))
                    .push(tile(look, tone, true)),
            )
            .push(
                row(look, Space::S16)
                    .push(tile(&off, tone, false))
                    .push(tile(&off, tone, true)),
            );
    }
    table.into()
}

/// A Text button at every size, lit, its label and symbol burning as the tube.
fn text_buttons<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    row(look, Space::S16)
        .extend(ButtonSize::ALL.map(|size| {
            stack(look, Space::S8)
                .push(text(size.name().to_lowercase(), Type::Label, c.on_surface_variant))
                .push(
                    button::<Message>("Back")
                        .kind(Kind::Text)
                        .size(size)
                        .icon(Icon::ArrowBack)
                        .on_press(Message::Sample)
                        .focused(true)
                        .view(look),
                )
                .into()
        }))
        .into()
}

/// A sample under its name.
fn part<'a>(look: &Look, name: &'a str, sample: Element<'a, Message>) -> Element<'a, Message> {
    stack(look, Space::S12)
        .push(text(name, Type::Subheading, look.colors.on_surface))
        .push(sample)
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let off = look.with_signs_off(true);
    stack(look, Space::S32)
        .push(part(look, "Hover is quiet, focus is neon", quiet(look)))
        .push(part(look, "One line, inside the edge", lit_buttons(look)))
        .push(part(look, "Signs off", lit_buttons(&off)))
        .push(part(look, "The neon takes the tone", tones(look)))
        .push(part(look, "Content lights as a tube", text_buttons(look)))
        .push(part(look, "Content, signs off", text_buttons(&off)))
        .into()
}
