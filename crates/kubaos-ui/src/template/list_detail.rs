//! A list beside the detail of its selected row, as Kōbō's setup window lays them out.
//!
//! The side is a third of the window, up to a text column, on the well's fill: the header, the
//! list, where things stand, the way out and the keys. As the window gets shorter it gives way in
//! turn: the list scrolls in the room left, down to its first three rows; the keys go, whole; past
//! that everything under the header scrolls as one, while the header stays.
//!
//! # Owns
//!
//! - [`list_detail`], built up with [`ListDetail`], and how its detail arrives.
//!
//! # Not here
//!
//! - The rows, and which one is selected: the app's. The Command menu's panel, the template's other
//!   build, which is the shell's: `ListDetail` in `KubaOS.Components`.

mod side;

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use iced::Background;
use iced::Element;
use iced::Length;
use iced::Padding;
use iced::Size as Room;
use iced::widget;
use iced::widget::container;

use crate::color;
use crate::component::keycap::key_hints;
use crate::component::list::ScrollingList;
use crate::component::step::in_column;
use crate::fade;
use crate::layout::Gap;
use crate::layout::Header;
use crate::layout::container_between;
use crate::layout::flow;
use crate::layout::gap;
use crate::layout::scroll;
use crate::layout::told;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::snap;
use crate::tokens::Opacity;
use crate::tokens::Size;
use crate::tokens::Space;

/// How many rows the list keeps in view before the keys give way to it.
const LEAST_ROWS: usize = 3;

/// `list` under `header` in a window `width` wide, beside `detail`, the selected row's page.
pub fn list_detail<'a, M: 'a>(
    look: &Look,
    width: f32,
    header: impl Into<Header<'a, M>>,
    list: ScrollingList<'a, M>,
    detail: impl Into<Element<'a, M>>,
) -> ListDetail<'a, M> {
    ListDetail {
        look: *look,
        width,
        header: header.into(),
        list,
        loading: None,
        note: None,
        status: None,
        footer: None,
        keys: Vec::new(),
        detail: detail.into(),
        arrived: 1.0,
    }
}

/// See [`list_detail`].
#[must_use]
pub struct ListDetail<'a, M> {
    look: Look,
    width: f32,
    header: Header<'a, M>,
    list: ScrollingList<'a, M>,
    loading: Option<Element<'a, M>>,
    note: Option<Element<'a, M>>,
    status: Option<Element<'a, M>>,
    footer: Option<Element<'a, M>>,
    keys: Vec<(&'a str, &'a str)>,
    detail: Element<'a, M>,
    arrived: f32,
}

impl<M> fmt::Debug for ListDetail<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListDetail")
            .field("width", &self.width)
            .field("header", &self.header)
            .field("list", &self.list)
            .field("loading", &self.loading.is_some())
            .field("keys", &self.keys)
            .field("arrived", &self.arrived)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> ListDetail<'a, M> {
    /// `loading` in the list's place, until there is one.
    pub fn loading(self, loading: impl Into<Element<'a, M>>) -> Self {
        ListDetail {
            loading: Some(loading.into()),
            ..self
        }
    }

    /// A line of its own between the list and the status: what the list is doing.
    pub fn note(self, note: impl Into<Element<'a, M>>) -> Self {
        ListDetail {
            note: Some(note.into()),
            ..self
        }
    }

    /// Where things stand, under the list.
    pub fn status(self, status: impl Into<Element<'a, M>>) -> Self {
        ListDetail {
            status: Some(status.into()),
            ..self
        }
    }

    /// The way out, under the status.
    pub fn footer(self, footer: impl Into<Element<'a, M>>) -> Self {
        ListDetail {
            footer: Some(footer.into()),
            ..self
        }
    }

    /// The keys at its foot, each a combination and what it does.
    pub fn keys(self, keys: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        ListDetail {
            keys: keys.into_iter().collect(),
            ..self
        }
    }

    /// How far the detail has come, 0 to 1: it rises into place as it fades in. With reduced
    /// motion it only fades.
    pub fn arrived(self, arrived: f32) -> Self {
        ListDetail {
            arrived: arrived.clamp(0.0, 1.0),
            ..self
        }
    }
}

impl<'a, M: 'a> From<ListDetail<'a, M>> for Element<'a, M> {
    fn from(template: ListDetail<'a, M>) -> Self {
        let look = template.look;
        let surface = look.colors.surface;
        let detail = arriving(&look, template.arrived, template.detail);
        let side = Side {
            look,
            header: template.header,
            list: template.list,
            loading: template.loading,
            rest: rest(template.note, template.status, template.footer),
            keys: template.keys,
        }
        .view(side_width(&look, template.width));
        let view = container(widget::row![side, detail])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| container::Style::default().background(surface));
        probe::component("ListDetail", ["setup", "", ""], Fixed::HOLDS, view)
    }
}

/// The side's width in a window `width` wide: a third, so the detail keeps the room, and never
/// wider than a column of text.
fn side_width(look: &Look, width: f32) -> f32 {
    look.scale.snap((width / 3.0).min(f32::from(Size::Column.px())))
}

/// What is under the list, but for the keys, each part with the gap over it.
fn rest<'a, M: 'a>(
    note: Option<Element<'a, M>>,
    status: Option<Element<'a, M>>,
    footer: Option<Element<'a, M>>,
) -> Vec<Element<'a, M>> {
    let mut rest = vec![gap(Space::S12)];
    rest.extend(note);
    rest.push(gap(Space::S12));
    rest.extend(status);
    rest.push(gap(Space::S16));
    rest.extend(footer);
    rest
}

/// `detail` risen `arrived` of the way into place, a whole device pixel at a time, and as faded in.
fn arriving<'a, M: 'a>(look: &Look, arrived: f32, detail: Element<'a, M>) -> Element<'a, M> {
    let left = if look.motion.is_reduced() {
        0.0
    } else {
        look.scale.snap((1.0 - arrived) * f32::from(Space::S16.px()))
    };
    // It keeps its height as it rises: what its foot lacks of the room is cut, not laid out again.
    // In two boxes, since a container gives a padding up, its offset with it, where the content
    // leaves it no room.
    let whole = container(detail)
        .padding(Padding::ZERO.bottom(-left))
        .width(Length::Fill)
        .height(Length::Fill);
    let risen = container(whole)
        .padding(Padding::ZERO.top(left))
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true);
    fade::at(arrived, risen).into()
}

struct Side<'a, M> {
    look: Look,
    header: Header<'a, M>,
    list: ScrollingList<'a, M>,
    loading: Option<Element<'a, M>>,
    rest: Vec<Element<'a, M>>,
    keys: Vec<(&'a str, &'a str)>,
}

impl<'a, M: 'a> Side<'a, M> {
    fn view(self, width: f32) -> Element<'a, M> {
        let look = self.look;
        let shown = Rc::new(Cell::new(Room::ZERO));
        let least = widget::Id::unique();
        let list = match self.loading {
            Some(loading) => loading,
            None => in_column(self.list.marked(LEAST_ROWS, &least).view(&look)),
        };
        let keys = (!self.keys.is_empty()).then(|| {
            let hints = self.keys.iter().map(|&key| key_hints(&look, &[key]));
            let keys = container(flow(&look, Space::S16, hints)).padding(Padding::ZERO.top(f32::from(Space::S16.px())));
            snap(look.scale, keys)
        });
        let under = side::Under {
            list,
            least,
            rest: self.rest.into_iter().map(|part| snap(look.scale, part)).collect(),
            keys,
            foot: f32::from(Space::S24.px()),
            motion: look.motion,
            shown: Rc::clone(&shown),
        };
        let scrolled = scroll(&look, container_between(under.view(), Gap::NONE, Space::S24))
            .height(crate::layout::Extent::Fill)
            .room_above(Space::S20)
            .room_below(Gap::NONE)
            .head_fade();
        let fill = color::alpha(look.colors.surface_container_low, Opacity::Well.value());
        container(
            widget::column![
                container_between(self.header, Space::S32, Space::S20),
                told(&shown, scrolled),
            ]
            .height(Length::Fill),
        )
        .width(width)
        .height(Length::Fill)
        .clip(true)
        .style(move |_theme| container::Style::default().background(Background::Color(fill)))
        .into()
    }
}

#[cfg(test)]
mod tests;
