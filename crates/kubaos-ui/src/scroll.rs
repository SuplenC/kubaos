//! Scrolling: content taller than its room, with a thin thumb that says where you are.
//!
//! A scroll clips what it scrolls, a focused control's glow included, only at an edge you can see.
//! A page's scroll has no edge of its own, so it reaches past its box into the room around it, as
//! far as a glow reaches ([`tokens::FOCUS_FAR`]) and, above and below, up to the part of the page
//! there, with its content that far in: the content lines up with what is around the scroll, a
//! resting control at its edge keeps its whole glow, and the panel's or window's own edge cuts
//! what passes it.
//!
//! Under a header it can fade at its top ([`Scroll::head_fade`]) and over a footer band at its foot
//! ([`Scroll::foot_fade`]): a mask, so whatever lies behind it shows through, and the thumb, over
//! the content, stays whole.
//!
//! # Owns
//!
//! - [`scroll`], its thumb, its fades, and the room a page's scroll reaches into.
//! - [`Clear`], how far in from its edges a control scrolled into view is whole.
//!
//! # Not here
//!
//! - A list's scroll, inside its well, whose outline is its edge:
//!   [`crate::component::list::scrolling_list`].
//! - The mask itself: [`crate::fade::mask`].

use std::fmt;

use iced::Background;
use iced::Border;
use iced::Element;
use iced::Length;
use iced::Padding;
use iced::Shadow;
use iced::widget;
use iced::widget::container;
use iced::widget::scrollable;

use crate::layout::Extent;
use crate::look::Look;
use crate::look::radius;
use crate::probe::Fixed;
use crate::probe::Reach;
use crate::probe::Tag;
use crate::probe::component;
use crate::probe::probe;
use crate::tokens;
use crate::tokens::Radius;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;

/// How far a fade runs, past what it hides, to where the content shows whole.
const FADE: Space = Space::S16;

/// How far in from its well's edges a list's row scrolled into view stops: the well's padding.
const LIST_CLEAR: Space = Space::S12;

/// How far a wheel's notch scrolls a list: a one-line row and its gap.
fn notch() -> f32 {
    f32::from(SizeToken::Row.px() + Space::S4.px())
}

/// Which fades a scroll has.
#[derive(Debug, Clone, Copy, Default)]
struct Fades {
    head: bool,
    foot: bool,
}

/// How far in from a scroll's edges, top and bottom, its fades reach: a control scrolled into view
/// stops that far in. A page's scroll reports it through [`Operation::custom`].
///
/// [`Operation::custom`]: iced::advanced::widget::Operation::custom
#[derive(Debug, Clone, PartialEq)]
pub struct Clear {
    /// The scroll's id.
    pub id: Option<widget::Id>,
    pub above: f32,
    pub below: f32,
}

/// `content` scrolled when it is taller than its room: a page's scroll. Its thumb is
/// [`SizeToken::Scrollbar`] wide, on its box's right edge and along that box alone, floating over
/// the content so it never takes width; content that runs to the edge leaves [`Space::S16`] on its
/// right for it.
///
/// It reaches past its box as far as a glow does on every side. [`Scroll::room_above`] and
/// [`Scroll::room_below`] set how far it reaches toward what the page draws above and below it,
/// when that is farther.
pub fn scroll<'a, M: 'a>(look: &Look, content: impl Into<Element<'a, M>>) -> Scroll<'a, M> {
    Scroll {
        reach: Some(Padding::new(f32::from(tokens::FOCUS_FAR))),
        gap: f32::from(tokens::FOCUS_FAR),
        ..flush(look, content)
    }
}

/// `content` scrolled in a box no larger than itself: a list's rows, inside their well, whose
/// outline is the edge a glow is cut at.
pub(crate) fn flush<'a, M: 'a>(look: &Look, content: impl Into<Element<'a, M>>) -> Scroll<'a, M> {
    Scroll {
        look: *look,
        content: content.into(),
        reach: None,
        gap: 0.0,
        band: None,
        fades: Fades::default(),
        thumb: true,
        id: None,
        height: None,
        anchor_bottom: false,
        moved: None,
    }
}

/// `content` scrolled between a fixed head and a fixed foot, held to its box: a dialog's middle.
/// It fades at either edge while there is more past it, and `band` is the room its content keeps
/// clear over the foot, all of it hidden with that fade.
pub(crate) fn between<'a, M: 'a>(look: &Look, content: impl Into<Element<'a, M>>, band: f32) -> Scroll<'a, M> {
    Scroll {
        band: Some(band),
        ..flush(look, content)
    }
    .head_fade()
    .foot_fade()
    .no_thumb()
}

/// iced's scrollable with the thumb's look.
pub(crate) fn styled<'a, M: 'a>(look: &Look, content: impl Into<Element<'a, M>>) -> scrollable::Scrollable<'a, M> {
    let c = look.colors;
    let thumb = f32::from(SizeToken::Scrollbar.px());
    let bar = scrollable::Scrollbar::new()
        .width(thumb)
        .scroller_width(thumb)
        .margin(f32::from(Space::S4.px()));
    widget::scrollable(content)
        .direction(scrollable::Direction::Vertical(bar))
        .width(Length::Fill)
        .style(move |_theme, status| {
            let hot = matches!(
                status,
                scrollable::Status::Hovered {
                    is_vertical_scrollbar_hovered: true,
                    ..
                } | scrollable::Status::Dragged {
                    is_vertical_scrollbar_dragged: true,
                    ..
                }
            );
            let rail = scrollable::Rail {
                background: None,
                border: Border::default(),
                scroller: scrollable::Scroller {
                    background: Background::Color(if hot { c.outline } else { c.outline_variant }),
                    border: Border::default().rounded(radius(Radius::Full)),
                },
            };
            scrollable::Style {
                container: container::Style::default(),
                vertical_rail: rail,
                horizontal_rail: rail,
                gap: None,
                auto_scroll: scrollable::AutoScroll {
                    background: Background::Color(c.surface_container_high),
                    border: Border::default().rounded(radius(Radius::Full)),
                    shadow: Shadow::default(),
                    icon: c.on_surface,
                },
            }
        })
}

/// See [`scroll`].
pub struct Scroll<'a, M> {
    look: Look,
    content: Element<'a, M>,
    /// How far past its own box it reaches on each side; `None` for a scroll held to its box.
    reach: Option<Padding>,
    /// The room above it, a header fade's.
    gap: f32,
    /// Between a head and a foot, the room at the content's end that its foot's fade hides; `None`
    /// for a list's rows.
    band: Option<f32>,
    fades: Fades,
    thumb: bool,
    id: Option<widget::Id>,
    height: Option<Extent>,
    anchor_bottom: bool,
    moved: Option<Box<dyn Fn(scrollable::Viewport) -> M + 'a>>,
}

impl<M> fmt::Debug for Scroll<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scroll")
            .field("reach", &self.reach)
            .field("height", &self.height)
            .field("anchor_bottom", &self.anchor_bottom)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> Scroll<'a, M> {
    /// The id the app scrolls it by.
    #[must_use]
    pub fn id(self, id: impl Into<widget::Id>) -> Self {
        Scroll {
            id: Some(id.into()),
            ..self
        }
    }

    #[must_use]
    pub fn height(self, height: Extent) -> Self {
        Scroll {
            height: Some(height),
            ..self
        }
    }

    /// Held to its end: content that grows keeps its newest line in view.
    #[must_use]
    pub fn anchor_bottom(self) -> Self {
        Scroll {
            anchor_bottom: true,
            ..self
        }
    }

    /// `on_scroll` with where it is scrolled to, each time it moves.
    #[must_use]
    pub fn on_scroll(self, on_scroll: impl Fn(scrollable::Viewport) -> M + 'a) -> Self {
        Scroll {
            moved: Some(Box::new(on_scroll)),
            ..self
        }
    }

    /// The room between it and what the page draws above it, all of which it reaches into, and
    /// never less than a glow's reach: content scrolled up shows in that room and stops at that
    /// part, never over it.
    #[must_use]
    pub fn room_above(mut self, room: Space) -> Self {
        self.gap = f32::from(room.px());
        self.reaching(|reach| reach.top = reached(room))
    }

    /// The room between it and what the page draws below it, as [`Scroll::room_above`].
    #[must_use]
    pub fn room_below(self, room: Space) -> Self {
        self.reaching(|reach| reach.bottom = reached(room))
    }

    /// Under a header: while it is scrolled from its top, its content is hidden over the room
    /// above its box and fades back in over the next [`FADE`], coming and going over `micro`.
    #[must_use]
    pub fn head_fade(self) -> Self {
        let fades = Fades {
            head: true,
            ..self.fades
        };
        Scroll { fades, ..self }
    }

    /// Over a footer band, the head fade's mirror: while more is below, its content fades out over
    /// the last [`FADE`] of its box and is hidden over the room under it.
    #[must_use]
    pub fn foot_fade(self) -> Self {
        let fades = Fades {
            foot: true,
            ..self.fades
        };
        Scroll { fades, ..self }
    }

    /// With no thumb: a dialog's middle, whose fades alone say there is more.
    #[must_use]
    pub fn no_thumb(self) -> Self {
        Scroll { thumb: false, ..self }
    }

    fn reaching(mut self, set: impl FnOnce(&mut Padding)) -> Self {
        if let Some(reach) = self.reach.as_mut() {
            set(reach);
        }
        self
    }
}

/// How far a scroll reaches into `room`: all of it, and a glow's reach at the least, so a lit
/// control at its edge keeps its glow.
fn reached(room: Space) -> f32 {
    f32::from(room.px().max(tokens::FOCUS_FAR))
}

impl<'a, M: 'a> From<Scroll<'a, M>> for Element<'a, M> {
    fn from(scroll: Scroll<'a, M>) -> Self {
        let look = scroll.look;
        let mut inner = match scroll.reach {
            Some(reach) => widget::scrollable(widget::container(scroll.content).padding(reach)),
            None => widget::scrollable(scroll.content),
        }
        // Its thumb is drawn over it, so iced's own is hidden.
        .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::hidden()))
        .width(Length::Fill);
        if let Some(id) = scroll.id.clone() {
            inner = inner.id(id);
        }
        // A set height is the box's, so the room it reaches into is added to it.
        if let Some(height) = scroll.height {
            inner = inner.height(match (height.length(), scroll.reach) {
                (Length::Fixed(box_height), Some(reach)) => Length::Fixed(box_height + reach.y()),
                (length, _) => length,
            });
        }
        if scroll.anchor_bottom {
            inner = inner.anchor_bottom();
        }
        if let Some(moved) = scroll.moved {
            inner = inner.on_scroll(moved);
        }
        let view = |reach: Padding, rail, clear: Space, notch, inner: Element<'a, M>| {
            Element::new(view::View {
                content: inner,
                id: scroll.id,
                reach,
                gap: scroll.gap,
                band: scroll.band.unwrap_or_default(),
                fades: scroll.fades,
                thumb: scroll.thumb.then(|| thumb::Thumb::new(&look)),
                rail,
                clear: f32::from(clear.px()),
                notch,
                anchor_bottom: scroll.anchor_bottom,
            })
        };
        let Some(reach) = scroll.reach else {
            let (clear, notch) = match scroll.band {
                Some(_) => (FADE, None),
                None => (LIST_CLEAR, Some(notch())),
            };
            return view(Padding::ZERO, thumb::Rail::well(), clear, notch, inner.into());
        };
        let tag = Tag::Scroll(Reach {
            above: reach.top,
            below: reach.bottom,
            left: reach.left,
        });
        let view = view(reach, thumb::Rail::PAGE, FADE, None, inner.into());
        component("Scroll", ["", "", ""], Fixed::NONE, probe(tag, view))
    }
}

mod thumb;
mod view;

#[cfg(test)]
mod tests;
