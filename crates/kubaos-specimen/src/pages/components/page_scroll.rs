//! The components page's "Page scroll" section: the samples of the mockups' Scroll and `HeaderFade`
//! page.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/PageScroll.qml` draws with `KubaOS.Components`, and
//!   how far down each is scrolled ([`SCROLLED`]).
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Background;
use iced::Element;
use iced::widget;
use iced::widget::container;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::elevation::Sunken;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::scroll;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Page scroll",
    lede: Some(
        "A panel's content taller than its room: at its top with its first control lit, scrolled halfway, to its end and a little, and content that fits. It reaches past its box into the room around it, so the lit control keeps its whole glow; away from its top, the gap under the header is clear and what scrolls into it fades out.",
    ),
    view,
};

const LINES: [&str; 10] = [
    "Screenshot saved to Pictures",
    "Firefox finished downloading kubaos-0.4.iso",
    "Battery at 20%: plug in soon",
    "Kissa asked to share your screen",
    "Updates installed: restart to finish",
    "Hoshi 5G connected",
    "Backup to the NAS done in 4 minutes",
    "Bluetooth: WH-1000XM5 connected",
    "Calendar: stand-up in 10 minutes",
    "Disk nearly full: 6 GB left",
];

const SHORT: &str = "Saved";

/// A line that wraps.
pub(super) const LONG: &str =
    "Firefox finished downloading kubaos 0.4 x86_64 installer with everything.iso to Downloads";

/// How many of the lines fit the panel.
const FITS: usize = 3;

/// The scrolled samples, by the id each is scrolled by, and how far down each is: the mockups'
/// half, whole and third of the way.
pub const SCROLLED: [(&str, f32); 3] = [
    ("specimen-scroll-half", 44.0),
    ("specimen-scroll-end", 88.0),
    ("specimen-scroll-some", 28.0),
];

/// The notifications panel: its header, then `lines` under a button in a scroll six rows tall, the
/// header's fade between them.
fn panel<'a>(
    look: &Look,
    id: Option<&'static str>,
    lit: bool,
    lines: impl IntoIterator<Item = &'a str>,
) -> Element<'a, Message> {
    let c = look.colors;
    let content = stack(look, Space::S12)
        .width(Extent::Fill)
        .push(
            button::<Message>("Clear all")
                .kind(Kind::Tonal)
                .size(ButtonSize::Sm)
                .on_press(Message::Sample)
                .focused(lit)
                .view(look),
        )
        .extend(
            lines
                .into_iter()
                .map(|line| text(line, Type::Body, c.on_surface_variant)),
        );
    let content = widget::container(content).padding(Inset::NONE.right(Space::S16).padding());
    let mut scrolled = scroll(look, content)
        .height(Extent::Fill)
        .room_above(Space::S16)
        .room_below(Space::S16)
        .head_fade();
    if let Some(id) = id {
        scrolled = scrolled.id(id);
    }
    let body = widget::container(scrolled).height(f32::from(ROWS * Size::Row.px()));
    let border = Sunken::SOFT.border(look, Radius::Surface);
    widget::container(
        stack(look, Space::S16)
            .width(Extent::Fill)
            .push(text("Notifications", Type::Heading, c.on_surface))
            .push(body),
    )
    .width(f32::from(Size::Panel.px()))
    .padding(Inset::all(Space::S16).padding())
    .clip(true)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(c.surface)),
        border,
        ..container::Style::default()
    })
    .into()
}

/// How many rows tall the scroll is.
const ROWS: u16 = 6;

/// The panel with `first` for its first line.
fn saying<'a>(look: &Look, first: &'a str) -> Element<'a, Message> {
    panel(
        look,
        None,
        false,
        std::iter::once(first).chain(LINES.into_iter().skip(1)),
    )
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let [half, end, some] = SCROLLED.map(|(id, _)| panel(look, Some(id), false, LINES));
    grid(look, 2, Space::S24)
        .push(panel(look, None, true, LINES))
        .push(half)
        .push(end)
        .push(some)
        .push(panel(look, None, false, LINES.into_iter().take(FITS)))
        .push(saying(look, SHORT))
        .push(saying(look, LONG))
        .push(saying(look, translated(LONG)))
        .into()
}
