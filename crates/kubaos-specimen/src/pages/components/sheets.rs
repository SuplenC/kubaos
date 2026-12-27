//! The components page's "Sheets" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Sheets.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Background;
use iced::Border;
use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::container;
use kubaos_ui::Look;
use kubaos_ui::component::sheet;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::stack;
use kubaos_ui::look::radius;
use kubaos_ui::snap::centre_x;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Opacity;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Sheets",
    lede: Some(
        "A card floating on the desktop under the bar item that opened it: the shell's glass, the surface radius at every corner, and the item's light echoed along its top edge.",
    ),
    view,
};

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let body = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(text("Control center", Type::Subheading, c.on_surface))
        .push(text("It floats under its item.", Type::Small, c.on_surface_variant));
    let width = f32::from(Size::Panel.px());
    let content = widget::container(body)
        .padding(Inset::all(Space::S16).padding())
        .width(width);
    // The light of an item a regular control wide in the card's middle, `size.gap` either side.
    let reach = f32::from(Size::ControlMd.px()) / 2.0 + f32::from(Size::Gap.px());
    let card = sheet::sheet(look, content).lit(width / 2.0 - reach..width / 2.0 + reach);
    let backdrop = kubaos_ui::color::alpha(c.surface_container_highest, Opacity::Well.value());
    let corner = radius(Radius::Surface);
    widget::container(centre_x(look.scale, card))
        .width(Length::Fill)
        .padding(Inset::NONE.top(Space::S4).bottom(Space::S48).padding())
        .style(move |_theme| container::Style {
            background: Some(Background::Color(backdrop)),
            border: Border::default().rounded(corner),
            ..container::Style::default()
        })
        .into()
}
