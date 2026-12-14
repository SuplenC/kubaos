//! The components page's "Pages and containers" section: the Page and Container mockup page's
//! samples, with its words, in the rooms it draws them in.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Containers.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The primitives: `kubaos_ui::layout`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::container;
use kubaos_ui::layout::divider;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::header;
use kubaos_ui::layout::page;
use kubaos_ui::layout::page_clear;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::COLUMN;
use super::samples::WIDE;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Pages and containers",
    lede: Some(
        "A whole page at each step of the container's padding, and a clear one over a surface of its own; a toolbar's band and a panel's body; a window's bar over its page; a page's title long and translated.",
    ),
    view,
};

const TITLE: [&str; 2] = ["Appearance", "Appearance, wallpapers and the colours they bring"];

/// A panel, its padding and all.
const PANEL: f32 = Size::Panel.px() as f32;
/// How tall the page's samples are: half an app's least height.
const TALL: f32 = Size::AppMinHeight.px() as f32 / 2.0;

fn page_header<'a>(look: &Look, title: &str) -> Element<'a, Message> {
    header(look, "外観", title).subtitle("Make it yours.").into()
}

/// What a page holds: its header and a line under it.
fn content<'a>(look: &Look) -> Element<'a, Message> {
    stack(look, Space::S24)
        .width(Extent::Fill)
        .push(page_header(look, TITLE[0]))
        .push(text(
            "The page's body, where its sections go.",
            Type::Body,
            look.colors.on_surface_variant,
        ))
        .into()
}

/// `page` in a room `width` wide and as tall as the page's samples are.
fn room(width: f32, page: Element<'_, Message>) -> Element<'_, Message> {
    widget::container(page).width(width).height(TALL).into()
}

fn page_at<'a>(look: &Look, width: f32) -> Element<'a, Message> {
    room(width, page(look, content(look)))
}

/// A clear page over a surface of its own.
fn clear_page<'a>(look: &Look) -> Element<'a, Message> {
    let under = look.colors.surface_container_low;
    widget::container(page_clear(content(look)))
        .width(COLUMN)
        .height(TALL)
        .style(move |_theme| widget::container::Style::default().background(under))
        .into()
}

/// A toolbar's band, as wide as its room.
fn band<'a>(look: &Look) -> Element<'a, Message> {
    let small = |label, kind| {
        button(label)
            .kind(kind)
            .size(ButtonSize::Sm)
            .on_press(Message::Sample)
            .view(look)
    };
    container(
        row(look, Space::S8)
            .center()
            .width(Extent::Fill)
            .padding(Inset::y(Space::S16))
            .push(small("Back", Kind::Text))
            .push(small("Save", Kind::Filled)),
    )
}

/// A panel's body.
fn body<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    container(
        stack(look, Space::S8)
            .width(Extent::Fill)
            .padding(Inset::y(Space::S16))
            .push(text("Wi-Fi", Type::Heading, c.on_surface))
            .push(text("Home network · secured", Type::Body, c.on_surface_variant)),
    )
}

/// A window's bar over its page.
fn barred<'a>(look: &Look, width: f32) -> Element<'a, Message> {
    within(
        width,
        stack(look, Gap::NONE)
            .width(Extent::Fill)
            .push(band(look))
            .push(divider(look))
            .push(page_at(look, width)),
    )
}

/// A page holding a header alone, its title on `lines` lines: as tall as its words where they need
/// more than the samples' room.
fn titled<'a>(look: &Look, title: &str, lines: u16) -> Element<'a, Message> {
    let words = Type::Accent.line() + lines * Type::Title.line() + Type::Body.line();
    let needed = words + Space::S32.px() + Space::S8.px() + Space::S24.px();
    let held = stack(look, Space::S24)
        .width(Extent::Fill)
        .push(page_header(look, title));
    widget::container(page(look, held))
        .width(PANEL)
        .height(f32::from(needed).max(TALL))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut samples = vec![
        page_at(look, COLUMN),
        clear_page(look),
        page_at(look, PANEL),
        within(PANEL, band(look)),
        within(PANEL, body(look)),
    ];
    samples.extend(
        [(TITLE[0], 1), (TITLE[1], 3), (translated(TITLE[1]), 5)].map(|(title, lines)| titled(look, title, lines)),
    );
    samples.extend([
        barred(look, COLUMN),
        barred(look, f32::from(Size::AppMinWidth.px())),
        page_at(look, f32::from(Size::AppWidth.px() - Size::Sidebar.px())),
        barred(look, WIDE),
    ]);
    flow(look, Space::S32, samples)
}
