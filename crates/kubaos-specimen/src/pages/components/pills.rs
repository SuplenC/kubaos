//! The components page's "Pills" section: the Pill page's samples
//! (`design/mockups/src/pages/molecules/pill.ts`), with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Pills.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::badge::Mark;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::pill::Item;
use kubaos_ui::component::pill::Pill;
use kubaos_ui::component::pill::PillTone;
use kubaos_ui::component::pill::pill;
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
    title: "Pills",
    lede: Some(
        "The bar's items, flat on its glass: the bar's groups, each resting and pressed; hovered, each with its name in a hint; a lone symbol and one thing in its capsule; every tone in a capsule; then words long and translated, a count, words caught as they change, and a hint under its pill.",
    ),
    view,
};

/// A keyboard layout's name, whole.
pub(super) const LONG: &str = "Polish (programmer's)";

/// The columns the hovered pills sit in, far enough apart for their hints.
const COLUMNS: [u16; 4] = [1, 1, 1, 1];

pub(super) fn status() -> Vec<Item> {
    vec![
        Item::symbol(Icon::Wifi),
        Item::symbol(Icon::VolumeUp),
        Item::paired(Item::symbol(Icon::BatteryFull), Item::words("87%")),
    ]
}

fn recording() -> Vec<Item> {
    vec![Item::paired(Item::symbol(Icon::ScreenRecord), Item::words("0:42"))]
}

/// A timer ringing in its own capsule, the stopwatch and an alarm flat beside it.
fn ringing() -> Vec<Item> {
    vec![
        Item::ringing(Item::symbol(Icon::Timer), Item::words("+0:12")),
        Item::symbol(Icon::Stopwatch),
        Item::symbol(Icon::Alarm),
    ]
}

/// The bar's groups that take the pointer, as its right end lays them out, with their names.
fn groups<'a>() -> [(Pill<'a, Message>, &'static str); 4] {
    [
        (pill(recording()).tone(PillTone::Recording), "Stop recording"),
        (pill([Item::words("PL")]), "Keyboard layout"),
        (pill(status()), "Wi-Fi Home 5G · Volume 60% · Battery 87%"),
        (
            pill([Item::badged(Icon::Notifications, Mark::Accent(None))]).lone(),
            "Notifications",
        ),
    ]
    .map(|(group, name)| (group.on_press(Message::Sample), name))
}

/// What the page's state table shows beside them: a lone symbol, and one thing in its capsule.
fn others<'a>() -> [Pill<'a, Message>; 2] {
    [pill([Item::symbol(Icon::Notifications)]).lone(), pill(ringing())].map(|each| each.on_press(Message::Sample))
}

/// `samples` side by side under `name`.
fn named<'a>(
    look: &Look,
    name: &'static str,
    samples: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name, Type::Label, look.colors.on_surface_variant))
        .push(row(look, Space::S24).center().extend(samples))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let plain = |items: Vec<Item>| pill::<Message>(items);
    let words = |said: &str| plain(vec![Item::words(said)]).view(look);
    let every = || groups().into_iter().map(|(group, _)| group).chain(others());
    let resting = every().map(|each| each.view(look));
    let pressed = every().map(|each| each.preview(Preview::Pressed).view(look));
    let hovered = groups().map(|(group, name)| group.tooltip(name).hint_above().preview(Preview::Hovered).view(look));
    let tones = [PillTone::Recording, PillTone::Sharing, PillTone::Camera]
        .map(|tone| pill::<Message>(recording()).tone(tone).view(look));
    let preview = pill::<Message>([Item::words("Preview")])
        .tone(PillTone::Preview)
        .view(look);
    let count = plain(vec![Item::badged(Icon::SystemUpdateAlt, Mark::Error(Some(3)))])
        .lone()
        .view(look);
    let under = pill([Item::badged(Icon::Notifications, Mark::Accent(None))])
        .lone()
        .on_press(Message::Sample)
        .tooltip("Notifications")
        .preview(Preview::Hovered)
        .view(look);
    let changing = plain(vec![Item::words(LONG)])
        .changing_from([Item::words("PL")])
        .view(look);
    stack(look, Space::S24)
        .push(named(look, "Resting", resting))
        .push(named(look, "Pressed", pressed))
        .push(
            stack(look, Space::S40)
                .push(text("Hovered", Type::Label, look.colors.on_surface_variant))
                .push(split(look, &COLUMNS, Space::S16).extend(hovered)),
        )
        .push(named(look, "Tones", [preview].into_iter().chain(tones)))
        .push(named(look, "Words", [words(LONG), words(translated(LONG))]))
        .push(named(look, "A count", [count]))
        .push(named(look, "Changing", [changing]))
        .push(named(look, "Its hint under it", [under]))
        .into()
}
