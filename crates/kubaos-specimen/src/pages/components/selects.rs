//! The components page's "Selects" section: the Select page's samples
//! (`design/mockups/src/pages/molecules/select.ts`), with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Selects.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::field::ControlSize;
use kubaos_ui::component::select::Choice;
use kubaos_ui::component::select::Select;
use kubaos_ui::component::select::choice;
use kubaos_ui::component::select::select;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::fields::shelf;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Selects",
    lede: Some(
        "One of a list too long for radio rows or tabs, each resting, focused, focused with the signs off, pressed, open and disabled; its sizes; inline in a line of text; its lists.",
    ),
    view,
};

const COUNTRIES: [&str; 4] = ["None", "Germany", "Italy", "Poland"];

const MANY: [&str; 14] = [
    "None",
    "Austria",
    "Belgium",
    "Czechia",
    "Denmark",
    "Finland",
    "France",
    "Germany",
    "Greece",
    "Italy",
    "Netherlands",
    "Poland",
    "Portugal",
    "Spain",
];

const DEVICES: [(&str, Icon); 5] = [
    ("Built-in speakers", Icon::DeviceLaptop),
    ("WH-1000XM4", Icon::Bluetooth),
    ("Arctis Nova Pro Wireless", Icon::Usb),
    ("Headphones", Icon::Headphones),
    ("LG ULTRAGEAR", Icon::DeviceTv),
];

/// The devices that bring no mic.
const MUTE: [usize; 3] = [0, 3, 4];

const CODECS: [(&str, &str); 3] = [
    ("LDAC", "The best sound; drops out sooner far from the PC"),
    ("AAC", "Very good sound, steady"),
    (
        "SBC",
        "Plain sound; every headset has it, so it is the one left when the headset and the computer share no better codec",
    ),
];

/// A picked option on the page, long.
pub(super) const LONG: &str = "Every 5 minutes while on AC power, hourly on battery";

type Sample = Select<'static, Message>;

/// A select of `choices` that can be used, the one at `picked` picked.
fn usable(choices: impl IntoIterator<Item = Choice>, picked: Option<usize>) -> Sample {
    select(choices, picked).on_act(|_| Message::Sample)
}

fn holidays(picked: Option<usize>) -> Sample {
    usable(COUNTRIES.map(choice), picked)
        .icon(Icon::Flag)
        .placeholder("Pick a country")
}

fn poland() -> Sample {
    holidays(Some(3))
}

fn many() -> Sample {
    usable(MANY.map(choice), Some(11)).icon(Icon::Flag)
}

fn device((name, glyph): (&'static str, Icon)) -> Choice {
    choice(name).icon(glyph)
}

fn devices() -> Sample {
    usable(DEVICES.map(device), Some(1))
}

fn playing() -> Sample {
    let each = DEVICES.into_iter().enumerate().map(|(index, named)| {
        let option = device(named);
        if MUTE.contains(&index) {
            option.trailing(Icon::MicOff)
        } else {
            option
        }
    });
    usable(each, Some(1))
}

fn codecs() -> Sample {
    usable(CODECS.map(|(name, about)| choice(name).description(about)), Some(0))
}

fn often() -> Sample {
    usable(["Every 5 minutes", "Hourly", "Daily"].map(choice), Some(0))
}

fn alone(words: &'static str) -> Sample {
    usable([choice(words)], Some(0)).icon(Icon::Schedule)
}

fn inline() -> Sample {
    let default = choice("Default").icon(Icon::Bluetooth);
    usable([default].into_iter().chain(DEVICES.map(device)), Some(0)).inline()
}

/// `parts` under the name of the app they are for.
fn named<'a>(look: &Look, parts: impl IntoIterator<Item = Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S4)
        .width(Extent::Fill)
        .push(text("Spotify", Type::BodyStrong, look.colors.on_surface))
        .extend(parts)
        .into()
}

/// The table's states of a select `made`, `at` highlighted while it is open.
fn states(look: &Look, made: fn() -> Sample, at: usize) -> Vec<Element<'static, Message>> {
    let off = look.with_signs_off(true);
    vec![
        made().view(look),
        made().preview(Preview::Hovered).view(look),
        made().focused(true).view(look),
        made().focused(true).view(&off),
        made().focused(true).preview(Preview::Pressed).view(look),
        made().drawn_open(at).view(look),
        made().disabled().view(look),
    ]
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut in_line: Vec<Element<'a, Message>> = states(look, inline, 0);
    // Its open words stand last, over their menu.
    let open = in_line.remove(5);
    let menu = inline().drawn_open(0).drawn_menu(look);
    let mut in_line: Vec<_> = in_line.into_iter().map(|sample| named(look, [sample])).collect();
    in_line.push(named(look, [open, menu]));
    let long = usable([choice(LONG)], Some(0)).inline().view(look);
    in_line.push(named(look, [long]));
    stack(look, Space::S32)
        .push(shelf(look, "With a symbol", states(look, poland, 3)))
        .push(shelf(look, "Without", states(look, often, 0)))
        .push(shelf(look, "Inline", in_line))
        .push(shelf(
            look,
            "Its list",
            vec![
                devices().view(look),
                devices().drawn_open(1).view(look),
                codecs().view(look),
                codecs().drawn_open(0).view(look),
                playing().drawn_open(1).view(look),
                poland().drawn_open(1).view(look),
                holidays(Some(1)).drawn_open(1).view(look),
                many().drawn_open(11).view(look),
                poland().drawn_up(3).view(look),
                poland().drawn_folded().view(look),
            ],
        ))
        .push(shelf(look, "Waiting for a pick", vec![holidays(None).view(look)]))
        .push(shelf(
            look,
            "Small, beside a regular one",
            vec![
                poland().view(look),
                poland().size(ControlSize::Sm).view(look),
                poland().size(ControlSize::Sm).drawn_open(3).view(look),
                usable(["Right or below", "Left or above"].map(choice), Some(0))
                    .size(ControlSize::Sm)
                    .view(look),
            ],
        ))
        .push(shelf(
            look,
            "The picked option",
            ["Daily", LONG, translated(LONG)]
                .map(|words| alone(words).view(look))
                .into(),
        ))
        .into()
}
