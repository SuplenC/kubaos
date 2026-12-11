//! Empty states: what a place with nothing in it says, and what to do about it.

use iced::Element;
use iced::alignment::Horizontal;
use iced::widget;

use crate::icon::Icon;
use crate::icon::icon;
use crate::look::Look;
use crate::probe;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Fixed;
use crate::probe::Tag;
use crate::snap::centre_x;
use crate::snap::placed;
use crate::snap::snap;
use crate::text::wrapped::centred;
use crate::tokens::IconSize;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// `icon` over `title` and `body`, centred in a column [`Size::Column`] wide at most, with an
/// optional action under them. Its words wrap, centred.
pub fn empty_state<'a, M: 'a>(
    look: &Look,
    glyph: Icon,
    title: &'a str,
    body: &'a str,
    action: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let c = look.colors;
    let variant = if action.is_some() { "action" } else { "" };
    let words = column(
        look,
        Space::S4,
        [
            centred(look, title, Type::Subheading, c.on_surface),
            centred(look, body, Type::Body, c.on_surface_variant),
        ],
    );
    let said = column(
        look,
        Space::S12,
        [icon(look, glyph, IconSize::S32, c.on_surface_variant), words],
    );
    let whole = column(look, Space::S16, std::iter::once(said).chain(action));
    let whole = widget::container(whole).max_width(f32::from(Size::Column.px()));
    probe::component(
        "EmptyState",
        [variant, "", ""],
        Fixed::NONE,
        centre_x(look.scale, whole),
    )
}

/// `parts` one above the other, `gap` apart, each centred on a whole device pixel, in a column as
/// wide as the widest.
fn column<'a, M: 'a>(look: &Look, gap: Space, parts: impl IntoIterator<Item = Element<'a, M>>) -> Element<'a, M> {
    let column = widget::Column::with_children(parts.into_iter().map(|part| snap(look.scale, part)))
        .spacing(f32::from(gap.px()))
        .align_x(Horizontal::Center);
    let tag = Tag::Layout {
        axis: Axis::Y,
        gap: f32::from(gap.px()),
        align: Align::Centre,
    };
    probe::probe(tag, placed(look.scale, column))
}
