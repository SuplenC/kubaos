//! The components page's "Sliders" section: the Slider page's samples
//! (`design/mockups/src/pages/molecules/slider.ts`), with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Sliders.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::slider::Slider;
use kubaos_ui::component::slider::Toggle;
use kubaos_ui::component::slider::Value;
use kubaos_ui::component::slider::slider;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::gap;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::chips::STATES;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Sliders",
    lede: Some(
        "A value or one of a few stops as a pill whose fill is the value: volume, muted, brightness on Auto, the power stops, a sticky point and a knob, regular above compact, each resting, focused, focused with the signs off, pressed and disabled; its icon's button; a symbol by stop and by level; words long and translated.",
    ),
    view,
};

/// A slider's words on its page, long: a stop's name, a toggled value's and a knob's.
pub(super) const LONG: [&str; 3] = ["Max Performance", "Automatic brightness · 55%", "Right 100%"];

const NAMES: [&str; 5] = [
    "Super Saver",
    "Power Saver",
    "Balanced",
    "Performance",
    LONG[0],
];
const POWER: [Icon; 5] = [
    Icon::Bedtime,
    Icon::Eco,
    Icon::Balance,
    Icon::Bolt,
    Icon::RocketLaunch,
];
const WAVES: [Icon; 3] = [Icon::VolumeMute, Icon::VolumeDown, Icon::VolumeUp];

type Sample<'a> = Slider<'a, Message>;

/// A row of the page's table: its name, and its slider.
type Row<'a> = (&'static str, fn() -> Sample<'a>);

fn volume_at<'a>(value: f32) -> Sample<'a> {
    slider(Icon::VolumeUp, Value::Continuous(value))
        .toggle(mute())
        .on_icon(Message::Sample)
}

fn mute() -> Toggle {
    Toggle::new(Icon::VolumeOff, "Muted").hints("Mute", "Unmute")
}

/// Volume at 62%, whose icon mutes it.
fn volume<'a>() -> Sample<'a> {
    volume_at(0.62)
}

/// Volume muted at 62%.
fn muted<'a>() -> Sample<'a> {
    volume().toggle(mute().on(true))
}

/// Brightness on Auto at 55%, saying `words`.
fn auto<'a>(words: &str) -> Sample<'a> {
    let toggle = Toggle::new(Icon::MotionPhotosAuto, words).hints("Auto brightness", "Manual brightness");
    slider(Icon::BrightnessMedium, Value::Continuous(0.55))
        .toggle(toggle.on(true))
        .on_icon(Message::Sample)
}

/// The power stops, on the `index`th.
fn profiles<'a>(index: u16) -> Sample<'a> {
    slider(Icon::Balance, Value::Stop { index, count: 5 })
        .stops(NAMES)
        .icons(POWER)
}

/// Volume boosted up to 150%, on its sticky 100%.
fn boosted<'a>() -> Sample<'a> {
    slider(Icon::VolumeUp, Value::Continuous(2.0 / 3.0))
        .sticky(2.0 / 3.0)
        .number("100%")
        .widest("150%")
}

/// Balance at `value`, saying `words`.
fn balance<'a>(value: f32, words: &str) -> Sample<'a> {
    slider(Icon::ArrowRange, Value::Continuous(value))
        .knob()
        .sticky(0.5)
        .number(words)
}

fn centred<'a>() -> Sample<'a> {
    balance(0.5, "Centre")
}

fn leftward<'a>() -> Sample<'a> {
    balance(0.35, "Left 30%")
}

/// `sample`, enabled, drawn.
fn drawn<'a>(look: &Look, sample: Sample<'a>) -> Element<'a, Message> {
    sample.on_change(|_| Message::Sample).view(look)
}

/// `sample` in the `state`th of [`STATES`].
fn in_state<'a>(look: &Look, sample: Sample<'a>, state: usize) -> Element<'a, Message> {
    match state {
        0 => drawn(look, sample),
        1 => drawn(look, sample.focused(true)),
        2 => drawn(&look.with_signs_off(true), sample.focused(true)),
        3 => drawn(look, sample.preview(Preview::Pressed)),
        _ => sample.view(look),
    }
}

/// `sample` with its icon's button in the `state`th of [`STATES`].
fn icon_in_state<'a>(look: &Look, sample: Sample<'a>, state: usize) -> Element<'a, Message> {
    match state {
        0 => drawn(look, sample),
        1 => drawn(look, sample.icon_focused()),
        2 => drawn(&look.with_signs_off(true), sample.icon_focused()),
        3 => drawn(look, sample.icon_preview(Preview::Pressed)),
        _ => sample.view(look),
    }
}

/// `sample` in the room the page's sliders fill.
fn boxed<'a>(sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    widget::container(sample)
        .width(Extent::Fixed(Size::Menu).length())
        .into()
}

/// `sample` under its `name`.
fn labelled<'a>(look: &Look, name: &str, sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name.to_owned(), Type::Label, look.colors.on_surface_variant))
        .push(sample)
        .into()
}

/// `samples` under their `name`, each in the page's room.
fn shelf<'a>(look: &Look, name: &str, samples: Vec<Sample<'a>>) -> Element<'a, Message> {
    let each = samples
        .into_iter()
        .map(|sample| boxed(stack(look, Space::S8).push(drawn(look, sample))));
    labelled(look, name, flow(look, Space::S16, each))
}

/// Every row of the page's table in every state, regular above compact.
fn states<'a>(look: &Look) -> Element<'a, Message> {
    let rows: [Row<'a>; 7] = [
        ("Volume, 62%", volume),
        ("Volume toggled (Muted)", muted),
        ("Brightness toggled (Auto)", || auto("Auto · 55%")),
        ("Five stops", || profiles(2)),
        ("Sticky at 100% of 150%", boosted),
        ("Knob at the centre", centred),
        ("Knob, left 30%", leftward),
    ];
    stack(look, Space::S16)
        .extend(rows.into_iter().map(|(name, sample)| {
            let cells = (0..STATES.len()).map(|state| {
                boxed(
                    stack(look, Space::S8)
                        .push(in_state(look, sample(), state))
                        .push(in_state(look, sample().compact(), state)),
                )
            });
            labelled(look, name, flow(look, Space::S16, cells))
        }))
        .into()
}

/// Every row of the page's table whose icon is a button, with that button in every state, under
/// each the room its hint floats in.
fn icons<'a>(look: &Look) -> Element<'a, Message> {
    let rows: [Row<'a>; 3] = [
        ("Volume, its icon", volume),
        ("Muted, its icon", muted),
        ("Five stops, its icon", || profiles(2)),
    ];
    stack(look, Space::S16)
        .extend(rows.into_iter().map(|(name, sample)| {
            let cells = (0..STATES.len()).map(|state| {
                boxed(
                    stack(look, Space::S40)
                        .push(icon_in_state(look, sample(), state))
                        .push(icon_in_state(look, sample().compact(), state))
                        .push(gap(Space::S4)),
                )
            });
            labelled(look, name, flow(look, Space::S16, cells))
        }))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let level = |count, index| slider(Icon::BrightnessMedium, Value::Stop { index, count });
    let stop = |words: &'static str| profiles(4).icons([]).stops(NAMES.map(|name| if name == LONG[0] { words } else { name }));
    let column = [
        volume(),
        profiles(2),
        boosted(),
        auto("Auto · 55%"),
        centred(),
        volume().compact(),
        profiles(2).compact(),
        balance(0.575, "Right 15%").compact(),
    ];
    let column = stack(look, Space::S16).extend(column.map(|sample| drawn(look, sample)));
    stack(look, Space::S32)
        .push(states(look))
        .push(icons(look))
        .push(shelf(
            look,
            "A symbol per stop",
            [0, 2, 4].map(profiles).into(),
        ))
        .push(shelf(
            look,
            "A symbol by level",
            [0.12, 0.5, 0.88].map(|value| volume_at(value).icons(WAVES)).into(),
        ))
        .push(shelf(
            look,
            "Knob",
            vec![
                centred(),
                leftward(),
                balance(0.575, "Right 15%"),
                balance(0.0, "Left 100%"),
                balance(1.0, "Right 100%"),
            ],
        ))
        .push(shelf(
            look,
            "How many stops",
            vec![
                slider(Icon::Bedtime, Value::Stop { index: 0, count: 2 }).stops(["Off", "On"]),
                profiles(2),
                level(8, 5),
                level(11, 6),
            ],
        ))
        .push(shelf(
            look,
            "A stop's name",
            ["Saver", LONG[0], translated(LONG[0])].map(stop).into(),
        ))
        .push(shelf(
            look,
            "A toggled value's name",
            [LONG[1], translated(LONG[1])]
                .into_iter()
                .flat_map(|words| [auto(words), auto(words).compact()])
                .collect(),
        ))
        .push(shelf(
            look,
            "A knob's words",
            ["Centre", LONG[2], translated(LONG[2])]
                .map(|words| balance(0.15, words))
                .into(),
        ))
        .push(labelled(
            look,
            "Filling a column",
            widget::container(column).width(Extent::Fixed(Size::Column).length()),
        ))
        .into()
}
