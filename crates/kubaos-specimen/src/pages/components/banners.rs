//! The components page's "Banners" section: the Banner mockup page's samples, with its words, in
//! the rooms it draws them in, so the mockup check finds a twin for each.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Banners.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::banner::Banner;
use kubaos_ui::component::banner::BannerTone;
use kubaos_ui::component::banner::banner;
use kubaos_ui::component::banner::line;
use kubaos_ui::component::banner::tip;
use kubaos_ui::component::banner::tip_line;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::button_bar::ButtonBar;
use kubaos_ui::component::button_bar::button_bar;
use kubaos_ui::component::dialog::Tone;
use kubaos_ui::component::progress::danger_timed_bar;
use kubaos_ui::component::progress::timed_bar;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Banners",
    lede: Some(
        "A message that matters on the page itself, with what to do about it inside: info, a warning, danger and a tip, each a rail of its tone down the same flat box; small outside a card, and a line inside one.",
    ),
    view,
};

const TITLES: [&str; 2] = [
    "Last chance.",
    "Last chance to not fuck this up. Everything on Samsung 990 Pro (nvme0n1, 2 TB) gets erased.",
];
const BODIES: [&str; 2] = [
    "There's no undo.",
    "All 3 partitions, Windows 11 included. There's no undo, and nothing on it comes back.",
];
const ERASED: &str = "All 3 partitions, Windows 11 included. There's no undo.";
const BATTERY: &str = "12% left. Plug the damn thing in.";
const SPACES: &str = "[Super] [Tab] goes to the next workspace.";
const RESIZE: &str =
    "Hold [Super] and drag with the right button to resize a window from anywhere on it; the left button moves it.";
const OVERVIEW: &str = "Drag a window with the left button, a whole workspace with the right button.";

/// A feed's words, which name no keys: its brackets are words.
const FEED: &str = "Gusts of 70 km/h [Bft 8] from the west.";

/// How far the held samples' bars are.
const HELD: f32 = 0.4;

type Sample<'a> = Banner<'a, Message>;

fn beside<'a>() -> Sample<'a> {
    banner(
        BannerTone::Info,
        Icon::Storage,
        "KubaOS goes into the free space on Samsung 990 Pro (nvme0n1, 2 TB).",
        "Windows 11 stays where it is.",
    )
}

fn erase<'a>(title: impl Into<String>, body: impl Into<String>) -> Sample<'a> {
    banner(BannerTone::Danger, Icon::Warning, title, body)
}

fn battery<'a>(body: &str) -> Sample<'a> {
    banner(BannerTone::Warning, Icon::Battery1Bar, BATTERY, body)
}

fn secure_boot<'a>() -> Sample<'a> {
    banner(
        BannerTone::Warning,
        Icon::Key,
        "Enroll the key before you turn Secure Boot on",
        "Turn it on first and the machine won't boot KubaOS.",
    )
    .paragraphs(
        [
            "Reboot into the firmware's setup, enroll the key from the USB stick, then turn Secure Boot on.",
            "Your password is asked for on the next boot.",
        ]
        .map(String::from),
    )
}

fn aside<'a>(look: &Look) -> Sample<'a> {
    let copy = button("Copy all")
        .kind(Kind::Tonal)
        .size(ButtonSize::Sm)
        .icon(Icon::ContentPaste)
        .on_press(Message::Sample);
    banner(
        BannerTone::Info,
        Icon::Info,
        "Reporting a problem?",
        "Copy every fact on this page as text.",
    )
    .aside(copy.view(look))
}

/// Back and the button that installs.
fn back_and<'a>(hold: &'static str) -> ButtonBar<'a, Message> {
    button_bar(button(hold).icon(Icon::Download).on_press(Message::Sample))
        .antagonist(button("Back").on_press(Message::Sample))
}

/// `shown`, erasing, with what Kōbō's Last chance holds, its button held to `held`.
fn erasing<'a>(look: &Look, shown: Sample<'a>, held: f32) -> Sample<'a> {
    shown
        .actions(back_and("Hold to erase and install").tone(Tone::Danger))
        .foot(danger_timed_bar(look, held))
}

/// Going into the free space, with what Kōbō's Last chance holds, its button held to `held`.
fn installing<'a>(look: &Look, held: f32) -> Sample<'a> {
    beside()
        .actions(back_and("Hold to install"))
        .foot(timed_bar(look, held))
}

/// The samples in a column of text's room.
fn plain<'a>(look: &Look) -> Vec<Sample<'a>> {
    let said = |tone, glyph, title, body: &str| banner(tone, glyph, title, body);
    vec![
        said(
            BannerTone::Info,
            Icon::Info,
            "KubaOS goes into the free space on Samsung 990 Pro (nvme0n1, 2 TB).",
            "Windows 11 stays where it is.",
        ),
        battery("The install takes about ten minutes."),
        erase(TITLES[1], ERASED),
        banner(BannerTone::Tip, Icon::Lightbulb, "Tip", RESIZE).small(),
        battery(""),
        secure_boot(),
        aside(look),
        tip(SPACES),
        tip_line(SPACES),
        tip_line(RESIZE),
        tip_line(OVERVIEW),
        line(BannerTone::Tip, SPACES),
        battery("").actions(button_bar(button("Install anyway").on_press(Message::Sample)).lead_as(Kind::Tonal)),
        banner(BannerTone::Warning, Icon::Warning, "Strong wind until 18:00", FEED).plain(),
    ]
}

/// The ones holding a button bar, in the least room an app's window gives them.
fn held<'a>(look: &Look) -> Vec<Sample<'a>> {
    let mut drawn = vec![
        installing(look, 0.0),
        installing(look, HELD),
        erasing(look, erase(TITLES[1], ERASED), 0.0),
        erasing(look, erase(TITLES[1], ERASED), HELD),
    ];
    for title in [TITLES[0].to_owned(), translate(TITLES[1])] {
        drawn.push(erasing(look, erase(title, ERASED), 0.0));
    }
    for body in [BODIES[0].to_owned(), BODIES[1].to_owned(), translate(BODIES[1])] {
        drawn.push(erasing(look, erase(TITLES[1], body), 0.0));
    }
    drawn.push(erase(TITLES[0], BODIES[0]).actions(back_and("Hold to erase and install").tone(Tone::Danger)));
    drawn
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let wide = |size: Size, shown: Sample<'a>| within(f32::from(size.px()), shown.view(look));
    let drawn = plain(look)
        .into_iter()
        .map(|each| wide(Size::Column, each))
        .chain([wide(Size::Find, tip_line(RESIZE))])
        .chain(held(look).into_iter().map(|each| wide(Size::AppMinWidth, each)));
    stack(look, Space::S24)
        .push(erasing(look, erase(TITLES[1], ERASED), 0.0).view(look))
        .push(flow(look, Space::S24, drawn))
        .into()
}
