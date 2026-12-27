//! The components page's "Tabs" section: the Tabs page's samples
//! (`design/mockups/src/pages/molecules/tabs.ts`), with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Tabs.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::tabs::Tab;
use kubaos_ui::component::tabs::Tabs;
use kubaos_ui::component::tabs::next;
use kubaos_ui::component::tabs::tabs;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::gap;
use kubaos_ui::layout::row;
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
    title: "Tabs",
    lede: Some(
        "One of a few views or values, picked along a rail of neon in one well: views, with symbols, a setting's segmented control, a choice disabled and the pick disabled, each resting, focused, focused with the signs off, pressed and disabled; filling a panel; what a choice means; words long and translated.",
    ),
    view,
};

/// The Tabs page's words for a choice, short and long.
pub(super) const WORDS: (&str, &str) = ("On AC", "Only while plugged in");

const SECTIONS: [&str; 4] = ["Wi-Fi", "Bluetooth", "Audio", "Keyboard"];
const MOTION: [&str; 3] = ["Always", "On AC", "Never"];
const SIDES: [&str; 3] = ["Output", "Input", "Options"];

/// Choices of words alone.
fn worded<'a>(words: &[&'a str]) -> Vec<Tab<'a>> {
    words.iter().map(|words| Tab::new(words)).collect()
}

fn tools<'a>() -> Vec<Tab<'a>> {
    vec![Tab::new("Timer").icon(Icon::Timer), Tab::new("Alarm").icon(Icon::Alarm)]
}

fn modes<'a>() -> Vec<Tab<'a>> {
    vec![
        Tab::new("Calls").icon(Icon::Call),
        Tab::new("Music").icon(Icon::MusicNote),
    ]
}

/// Calls and Music, each with what it means.
fn tipped<'a>() -> Vec<Tab<'a>> {
    vec![
        Tab::new("Calls")
            .icon(Icon::Call)
            .tip("Your mic works; music sounds flatter."),
        Tab::new("Music")
            .icon(Icon::MusicNote)
            .tip("The best sound; the mic is off."),
    ]
}

/// The wallpaper gallery's views, each picked by a key from anywhere in it.
fn keyed<'a>() -> Vec<Tab<'a>> {
    vec![
        Tab::new("Picture").key("1"),
        Tab::new("Desktop").key("2"),
        Tab::new("Lock").key("3"),
    ]
}

/// The audio panel's sides in Music mode: Input is disabled.
fn music_sides<'a>() -> Vec<Tab<'a>> {
    let [output, input, options] = SIDES.map(Tab::new);
    vec![output, input.disabled(true), options]
}

/// A row of `choices`, the `picked` one showing.
fn of<'a, 'c, P: Into<Option<usize>>>(
    choices: &'c [Tab<'a>],
    picked: P,
) -> Tabs<'a, 'c, impl Fn(usize) -> Message + use<P>> {
    tabs(choices, picked, |_| Message::Sample)
}

/// [`of`], as wide as its choices need.
fn hugging<'a>(look: &Look, choices: &[Tab<'a>], picked: usize) -> Element<'a, Message> {
    of(choices, picked).hug().view(look)
}

/// A row of `choices` in the `state`th of [`STATES`]: pressed, the next choice it can be moved to.
fn in_state<'a>(look: &Look, choices: &[Tab<'a>], picked: usize, state: usize) -> Element<'a, Message> {
    let row = of(choices, picked).hug();
    match state {
        0 => row.view(look),
        1 => row.focused(true).view(look),
        2 => row.focused(true).view(&look.with_signs_off(true)),
        3 => match next(choices, Some(picked)) {
            Some(held) => row.held(held).view(look),
            None => row.view(look),
        },
        _ => row.disabled(true).view(look),
    }
}

/// `sample` under its `name`.
fn labelled<'a>(look: &Look, name: &str, sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name.to_owned(), Type::Label, look.colors.on_surface_variant))
        .push(sample)
        .into()
}

/// `content` in a shell panel's room for its rows.
fn panel<'a>(look: &Look, content: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    widget::container(stack(look, Space::S16).extend(content))
        .width(Extent::Fixed(Size::Panel).length())
        .padding(Inset::x(Space::S16).padding())
        .into()
}

/// Every row of the page's table in every state.
fn states<'a>(look: &Look) -> Element<'a, Message> {
    let rows = [
        ("Views", worded(&SECTIONS), 2),
        ("With symbols", modes(), 1),
        ("Segmented control", worded(&MOTION), 1),
        ("A choice disabled", music_sides(), 0),
        ("The pick disabled", music_sides(), 1),
    ];
    stack(look, Space::S16)
        .extend(rows.into_iter().map(|(name, choices, picked)| {
            let samples = (0..STATES.len()).map(|state| in_state(look, &choices, picked, state));
            labelled(look, name, flow(look, Space::S16, samples))
        }))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let counts = [
        hugging(look, &tools(), 0),
        hugging(look, &modes(), 0),
        hugging(look, &music_sides(), 2),
        hugging(
            look,
            &worded(&["Wi-Fi", "Bluetooth", "Audio", "Keyboard", "Display", "Power"]),
            0,
        ),
    ];
    let words = [WORDS.0, WORDS.1, translated(WORDS.1)].map(|words| hugging(look, &worded(&[words, "Never"]), 0));
    let panels = row(look, Space::S16)
        .push(panel(
            look,
            vec![
                of(&worded(&SECTIONS), 2).view(look),
                of(&worded(&MOTION), 1).view(look),
                of(&worded(&MOTION), 1).lit(true).view(look),
            ],
        ))
        .push(panel(
            look,
            vec![
                of(&modes(), 0).view(look),
                of(&worded(&SIDES), 1).view(look),
                of(&modes(), None).disabled(true).view(look),
            ],
        ));
    // Under room for the cards that float over them.
    let tips = stack(look, Space::S16).push(gap(Space::S64)).push(
        row(look, Space::S16)
            .push(panel(look, vec![of(&tipped(), 0).tip_shown(0).view(look)]))
            .push(panel(look, vec![of(&tipped(), 0).tip_shown(1).view(look)])),
    );
    let keys = stack(look, Space::S16)
        .push(gap(Space::S64))
        .push(panel(look, vec![of(&keyed(), 1).tip_shown(1).view(look)]));
    let column = stack(look, Space::S16).push(of(&worded(&MOTION), 1).view(look));
    let column = widget::container(column).width(Extent::Fixed(Size::Column).length());
    stack(look, Space::S32)
        .push(states(look))
        .push(labelled(look, "How many", flow(look, Space::S16, counts)))
        .push(labelled(look, "A choice's words", flow(look, Space::S16, words)))
        .push(labelled(look, "Filling a panel", panels))
        .push(labelled(look, "What a choice means", tips))
        .push(labelled(look, "A choice's key", keys))
        .push(labelled(look, "Filling a column", column))
        .into()
}
