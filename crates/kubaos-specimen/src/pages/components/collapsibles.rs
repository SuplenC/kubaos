//! The components page's "Collapsibles" section: the Collapsible mockup page's samples, with its
//! words, in the room it draws them in, so the mockup check finds a twin for each.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Collapsibles.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::button::button;
use kubaos_ui::component::collapsible::Collapsible;
use kubaos_ui::component::collapsible::RailPreview;
use kubaos_ui::component::collapsible::collapsible;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Stack;
use kubaos_ui::layout::container_padding;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Collapsibles",
    lede: Some(
        "A titled part that opens to show more: closed and open, resting, focused, focused with the signs off, pressed and disabled; its rail lit, with the signs off and pressed; then what it holds, and its words long and translated.",
    ),
    view,
};

const TITLES: [&str; 2] = [
    "Hyprland · pid 1203",
    "firefox -contentproc · pid 4127 · Isolated Web Content",
];
const SUMMARIES: [&str; 2] = ["3 · 310 MB", "92 threads · 2.1 GB resident · 4 % CPU"];
const FIREFOX: &str = "firefox · pid 4127";
const THREADS: [&str; 14] = [
    "firefox",
    "Gecko_IOThread",
    "Timer",
    "Socket Thread",
    "JS Watchdog",
    "Backgro~Pool #1",
    "Backgro~Pool #2",
    "DOM Worker",
    "ImageIO",
    "Renderer",
    "Compositor",
    "Cache2 IO",
    "dconf worker",
    "gmain",
];

/// A panel's body: the system monitor's width less its padding, where a collapsible lives.
fn room() -> f32 {
    let panel = f32::from(Size::Panel.px());
    panel - 2.0 * f32::from(container_padding(panel).px())
}

fn small<'a>(look: &Look, words: impl Into<String>) -> Element<'a, Message> {
    text(words.into(), Type::Small, look.colors.on_surface_variant)
}

/// A process's details: its command and what it is doing.
fn details<'a>(look: &Look) -> Stack<'a, Message> {
    stack(look, Space::S4)
        .width(Extent::Fill)
        .push(text(
            "/usr/lib/firefox/firefox -contentproc",
            Type::Mono,
            look.colors.on_surface_variant,
        ))
        .push(small(look, "kuba · sleeping · 92 threads · 2.1 GB"))
}

/// A process's details and what can be done to it.
fn actions<'a>(look: &Look) -> Element<'a, Message> {
    let small = |label: &'static str, kind: Kind| {
        button(label)
            .kind(kind)
            .size(ButtonSize::Sm)
            .on_press(Message::Sample)
            .view(look)
    };
    stack(look, Space::S12)
        .width(Extent::Fill)
        .push(details(look))
        .push(
            row(look, Space::S8)
                .center()
                .push(small("Stop", Kind::Tonal))
                .push(small("End", Kind::Text)),
        )
        .into()
}

/// A process's threads, one a line.
fn threads<'a>(look: &Look) -> Element<'a, Message> {
    stack(look, Space::S4)
        .width(Extent::Fill)
        .extend(
            THREADS
                .iter()
                .zip(4127..)
                .map(|(name, pid)| small(look, format!("{pid} · {name} · sleeping"))),
        )
        .into()
}

/// A process's part, saying `title`, that opens and shuts.
fn part<'a>(look: &Look, title: impl Into<String>, open: bool) -> Collapsible<'a, Message> {
    collapsible(look, title, open, details(look)).on_toggle(Message::Sample)
}

/// The page's matrix: closed and open in every state, then the rail's own.
fn states<'a>(look: &Look) -> Vec<Collapsible<'a, Message>> {
    let off = look.with_signs_off(true);
    let part = |look: &Look, open| part(look, TITLES[0], open).summary(SUMMARIES[0]);
    let mut drawn = Vec::new();
    for open in [false, true] {
        drawn.push(part(look, open));
        drawn.push(part(look, open).focused(true));
        drawn.push(part(&off, open).focused(true));
        drawn.push(part(look, open).preview(Preview::Pressed));
        drawn.push(collapsible(look, TITLES[0], open, details(look)).summary(SUMMARIES[0]));
    }
    drawn.push(part(look, true).rail_preview(RailPreview::Lit));
    drawn.push(part(&off, true).rail_preview(RailPreview::Lit));
    drawn.push(part(look, true).rail_preview(RailPreview::Pressed));
    drawn
}

/// What one holds, and its words at every length.
fn contents<'a>(look: &Look) -> Vec<Collapsible<'a, Message>> {
    let holding = |title: &'static str, content: Element<'a, Message>| {
        collapsible(look, title, true, content).on_toggle(Message::Sample)
    };
    let long = [TITLES[1].to_owned(), translate(TITLES[1])];
    let summaries = [SUMMARIES[1].to_owned(), translate(SUMMARIES[1])];
    let mut drawn = vec![
        part(look, TITLES[0], false),
        part(look, TITLES[0], true),
        part(look, FIREFOX, false),
        part(look, FIREFOX, true),
        holding(TITLES[0], small(look, "kuba · running · 18 threads · 310 MB")),
        holding(FIREFOX, actions(look)),
        holding(FIREFOX, actions(look)).summary("12 · 4.1 GB"),
        holding(FIREFOX, actions(look))
            .summary("12 · 4.1 GB")
            .rail_preview(RailPreview::Lit),
        holding(FIREFOX, threads(look)).summary("14 · 2.1 GB"),
        part(look, "kdeconnectd · pid 2210", false).summary("3 devices"),
        collapsible(look, "systemd · pid 1", false, details(look)),
    ];
    drawn.extend(long.map(|title| part(look, title, false)));
    drawn.extend(summaries.map(|summary| part(look, TITLES[0], false).summary(summary)));
    drawn
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let drawn = states(look).into_iter().chain(contents(look));
    flow(look, Space::S24, drawn.map(|each| within(room(), each)))
}
