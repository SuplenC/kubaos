//! The components page's "Toasts" section: the Toast mockup page's samples, with its words, at the
//! bottom of the surface it draws them on, so the mockup check finds a twin for each.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Toasts.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Background;
use iced::Border;
use iced::Element;
use iced::alignment;
use iced::widget;
use iced::widget::container;
use iced::widget::container::Container;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::toast::Toast;
use kubaos_ui::component::toast::toast;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::row;
use kubaos_ui::look::radius;
use kubaos_ui::snap::centre_x;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::translate;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Toasts",
    lede: Some(
        "One line saying what just happened, at the bottom of the surface it happened in: alone, with a symbol, with the keys that undo it, long and translated.",
    ),
    view,
};

const LONG: &str = "Copied the path of the file you saved to Downloads this morning.";

/// A little of a toast's surface, holding `content`.
fn surface<'a>(look: &Look, content: impl Into<Element<'a, Message>>) -> Container<'a, Message> {
    let fill = look.colors.surface_container_low;
    widget::container(content)
        .width(f32::from(Size::Column.px()))
        .height(f32::from(Space::S64.px()) + f32::from(Space::S32.px()))
        .padding(Inset::all(Space::S24).padding())
        .style(move |_theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border::default().rounded(radius(Radius::Surface)),
            ..container::Style::default()
        })
}

/// `shown` where it shows, at the bottom of its surface.
fn over<'a>(look: &Look, shown: &Toast) -> Element<'a, Message> {
    surface(look, centre_x(look.scale, shown.view(look)))
        .align_y(alignment::Vertical::Bottom)
        // A toast of two lines reaches past the room over it.
        .padding(Inset::x(Space::S24).bottom(Space::S24).padding())
        .into()
}

/// The surface's actions, which a toast confirms.
fn confirmed<'a>(look: &Look) -> Element<'a, Message> {
    let action = |label: &'static str, kind: Kind| {
        button(label)
            .kind(kind)
            .size(ButtonSize::Sm)
            .on_press(Message::Sample)
            .view(look)
    };
    let actions = row(look, Space::S8)
        .center()
        .push(action("Copy the path", Kind::Tonal))
        .push(action("Forget Home 5G", Kind::Text));
    surface(look, actions).into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let samples = [
        toast("Saved."),
        toast("Copied. Evidence secured.").symbol(Icon::Check),
        toast("Forgot Home 5G.").undo("Ctrl+Z", "Undo"),
        toast("Copied.").symbol(Icon::Check),
        toast("Copied."),
        toast(LONG),
        toast(translate(LONG)),
    ];
    let drawn = samples.iter().map(|each| over(look, each));
    flow(look, Space::S24, [confirmed(look)].into_iter().chain(drawn))
}
