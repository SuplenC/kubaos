//! A scroll's thumb: where it is and how it is drawn.
//!
//! # Owns
//!
//! - [`Thumb`], its colours, [`Rail`], what it runs along, and [`Place`], where the content is and
//!   so where the thumb is.
//!
//! # Not here
//!
//! - The pointer on it: [`super::view`].

use iced::Border;
use iced::Color;
use iced::Rectangle;
use iced::Renderer;
use iced::advanced::Renderer as _;
use iced::advanced::renderer;

use crate::color;
use crate::look::Look;
use crate::look::radius;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;

/// What a thumb runs along, in its scroll's box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rail {
    /// How far in from the box's right edge.
    end: f32,
    /// How far in from its top and its bottom.
    inset: f32,
    /// The thumb's least length.
    least: f32,
}

impl Rail {
    /// A page's scroll's: its box's whole edge.
    pub(super) const PAGE: Rail = Rail {
        end: 0.0,
        inset: 0.0,
        least: 0.0,
    };

    /// A list's well's: in the well's padding, clear of the rows and of the well's corners.
    pub(super) fn well() -> Rail {
        Rail {
            end: f32::from(Space::S4.px()),
            inset: f32::from(Space::S8.px()),
            least: f32::from(Space::S24.px()),
        }
    }

    /// Where it is in a scroll's `bounds`.
    fn along(self, bounds: Rectangle) -> Rectangle {
        Rectangle {
            y: bounds.y + self.inset,
            width: bounds.width - self.end,
            height: (bounds.height - 2.0 * self.inset).max(0.0),
            ..bounds
        }
    }
}

/// Where a scroll's content is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Place {
    /// How far down it is scrolled.
    pub top: f32,
    /// How much of it shows.
    pub shown: f32,
    /// How tall it is.
    pub height: f32,
}

impl Place {
    /// How far down it can be scrolled.
    pub(super) fn overflow(self) -> f32 {
        self.height - self.shown
    }

    /// Whether any of it is above what shows.
    pub(super) fn scrolled(self) -> bool {
        self.top >= 1.0
    }

    /// Whether any of it is below what shows.
    pub(super) fn more(self) -> bool {
        self.overflow() - self.top >= 1.0
    }

    /// The thumb along `rail` in `bounds`, the scroll's box; none where all of the content shows.
    pub(super) fn thumb(self, bounds: Rectangle, rail: Rail) -> Option<Rectangle> {
        let overflow = self.overflow();
        if overflow <= 1.0 {
            return None;
        }
        let track = rail.along(bounds);
        let width = f32::from(Size::Scrollbar.px());
        let height = (track.height * self.shown / self.height).max(rail.least).round();
        let top = ((track.height - height) * self.top / overflow).round();
        Some(Rectangle {
            x: track.x + track.width - width,
            y: track.y + top,
            width,
            height,
        })
    }

    /// How far down the content is once the thumb is dragged `by` from where it stood with the
    /// content at `from`.
    pub(super) fn dragged(self, bounds: Rectangle, rail: Rail, from: f32, by: f32) -> f32 {
        let room = self
            .thumb(bounds, rail)
            .map_or(1.0, |thumb| (rail.along(bounds).height - thumb.height).max(1.0));
        (from + by / room * self.overflow()).clamp(0.0, self.overflow().max(0.0))
    }
}

/// A thumb's colours.
#[derive(Debug, Clone, Copy)]
pub(super) struct Thumb {
    rest: Color,
    lit: Color,
}

impl Thumb {
    pub(super) fn new(look: &Look) -> Thumb {
        Thumb {
            rest: look.colors.outline_variant,
            lit: look.colors.outline,
        }
    }

    /// Lit whatever the pointer does.
    pub(super) fn held_lit(self) -> Thumb {
        Thumb { rest: self.lit, ..self }
    }

    /// Draws it at `bounds`, `lit` of the way to its colour under the pointer, over everything the
    /// scroll drew, cut at `viewport`.
    pub(super) fn draw(self, renderer: &mut Renderer, bounds: Rectangle, viewport: &Rectangle, lit: f32) {
        let Some(clip) = bounds.expand(1.0).intersection(viewport) else {
            return;
        };
        renderer.with_layer(clip, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default().rounded(radius(Radius::Full)),
                    snap: true,
                    ..renderer::Quad::default()
                },
                color::mix(self.rest, self.lit, lit),
            );
        });
    }
}
