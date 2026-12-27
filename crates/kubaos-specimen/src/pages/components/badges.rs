//! The components page's "Badges" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Badges.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::badge::Mark;
use kubaos_ui::component::badge::Meaning;
use kubaos_ui::component::badge::accent_badge;
use kubaos_ui::component::badge::badge;
use kubaos_ui::component::badge::badged_icon;
use kubaos_ui::component::badge::meaning_badge;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::IconSize;
use kubaos_ui::tokens::Space;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Badges",
    lede: Some(
        "What is new about something: a count, or a dot with no number to give, in the error colour, or in the accent for something unread. In another fixed meaning, only a dot. Then a symbol with one on its corner, at every size.",
    ),
    view,
};

const MEANINGS: [Meaning; 5] = [
    Meaning::Success,
    Meaning::Warning,
    Meaning::Sharing,
    Meaning::Microphone,
    Meaning::Recording,
];

const COUNTS: [Option<Mark>; 7] = [
    None,
    Some(Mark::Error(None)),
    Some(Mark::Error(Some(1))),
    Some(Mark::Error(Some(3))),
    Some(Mark::Error(Some(42))),
    Some(Mark::Error(Some(99))),
    Some(Mark::Error(Some(128))),
];

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let symbol = |glyph, size, mark| badged_icon(look, glyph, size, look.colors.on_surface_variant, mark);
    let badges = row(look, Space::S24)
        .center()
        .push(badge(look, Some(3)))
        .push(badge(look, Some(42)))
        .push(badge(look, Some(99)))
        .push(badge(look, Some(128)))
        .push(badge(look, None))
        .push(accent_badge(look, Some(3)))
        .push(accent_badge(look, None))
        .extend(MEANINGS.map(|meaning| meaning_badge(look, meaning)));
    let bar = row(look, Space::S16)
        .center()
        .push(symbol(Icon::SystemUpdateAlt, IconSize::S16, Some(Mark::Error(Some(3)))))
        .push(symbol(Icon::SystemUpdateAlt, IconSize::S16, Some(Mark::Error(None))))
        .push(symbol(Icon::VpnLock, IconSize::S16, Some(Mark::Error(None))))
        .push(symbol(Icon::Notifications, IconSize::S16, Some(Mark::Accent(None))))
        .push(symbol(
            Icon::Mic,
            IconSize::S16,
            Some(Mark::Meaning(Meaning::Microphone)),
        ));
    let sizes = [IconSize::S16, IconSize::S20, IconSize::S24].map(|size| {
        row(look, Space::S16)
            .center()
            .extend(COUNTS.map(|mark| symbol(Icon::Notifications, size, mark)))
            .into()
    });
    stack(look, Space::S16).push(badges).push(bar).extend(sizes).into()
}
