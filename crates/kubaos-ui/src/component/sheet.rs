//! Sheets: a card floating on the desktop, as every shell panel is.
//!
//! A card is the shell's glass, a surface of its own over the desktop, as large as its content,
//! which keeps its own padding; its corners are the surface radius, a window's. The card under a
//! bar item echoes the edge light the item carries, along its own top edge between its corners.
//!
//! # Owns
//!
//! - [`sheet`], the card, how far open it is drawn and the light it echoes.
//! - [`above`], how far above its place it stands while it opens or closes.
//!
//! # Not here
//!
//! - Where a card stands, twins taking it over from each other, and the light on the bar: the
//!   shell's, `Sheet` and `Desk` in `KubaOS.Components`.

use std::fmt;
use std::ops::Range;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Layout;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::renderer;
use iced::advanced::renderer::Renderer as _;
use iced::advanced::widget::Tree;
use iced::mouse;
use iced::widget;

use crate::color;
use crate::elevation::glass;
use crate::focus::ContentGlow;
use crate::focus::stroke_glow;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::tokens;
use crate::tokens::Mode;
use crate::tokens::Radius;
use crate::tokens::Space;

/// The card's corners: a window's, so every surface on the desktop has one corner.
const CORNER: Radius = Radius::Surface;

/// A card, built up and then turned into an element.
pub struct Sheet<'a, M> {
    look: Look,
    content: Element<'a, M>,
    lit: Option<Range<f32>>,
    shown: f32,
}

impl<M> fmt::Debug for Sheet<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sheet")
            .field("lit", &self.lit)
            .field("shown", &self.shown)
            .finish_non_exhaustive()
    }
}

/// `content` on an open card.
pub fn sheet<'a, M: 'a>(look: &Look, content: impl Into<Element<'a, M>>) -> Sheet<'a, M> {
    Sheet {
        look: *look,
        content: content.into(),
        lit: None,
        shown: 1.0,
    }
}

/// How far above its place a card under the bar stands when `shown` of it shows, in logical pixels
/// on whole device pixels: it settles `space.s8` down as it opens. Nothing with reduce motion. A
/// card by the screen's bottom edge stands as far under its place.
#[must_use]
pub fn above(look: &Look, shown: f32) -> f32 {
    if look.motion.is_reduced() {
        return 0.0;
    }
    look.scale.snap((1.0 - shown) * f32::from(Space::S8.px()))
}

impl<M> Sheet<'_, M> {
    /// Echoes the light under the card's item: `along`, its ends from the card's left edge in
    /// logical pixels, kept out of the card's rounded corners.
    #[must_use]
    pub fn lit(self, along: Range<f32>) -> Self {
        Sheet {
            lit: Some(along),
            ..self
        }
    }

    /// How much of the card shows, 0 to 1: what it opens by over `long` on `emphasized_decel` and
    /// closes by over `medium` on `emphasized_accel`. The app builds the content with `look` as
    /// faded, and places the card [`above`] where it goes.
    #[must_use]
    pub fn shown(self, shown: f32) -> Self {
        Sheet {
            shown: shown.clamp(0.0, 1.0),
            ..self
        }
    }
}

impl<'a, M: 'a> From<Sheet<'a, M>> for Element<'a, M> {
    fn from(sheet: Sheet<'a, M>) -> Self {
        let look = sheet.look.faded(sheet.shown);
        let surface: Element<'a, M> = glass(&look, CORNER, sheet.content).fading(sheet.shown).into();
        let card = match sheet.lit {
            Some(along) => widget::Stack::with_children([surface, Element::new(Echo { look, along })]).into(),
            None => surface,
        };
        probe::component("Sheet", ["", "", ""], Fixed::HOLDS, card)
    }
}

/// The bar's edge light echoed along the top edge of the card it is laid over: the Tabs' lit rail
/// with no unlit rail under it, its ends square. By night it glows; by day it is `primary`, a step
/// thicker, with no glow.
struct Echo {
    look: Look,
    along: Range<f32>,
}

impl Echo {
    /// Where the light lies on a card at `card`, or `None` where the corners leave it no room.
    fn line(&self, card: Rectangle) -> Option<Rectangle> {
        let scale = self.look.scale;
        let corner = radius(CORNER);
        let from = scale.snap(self.along.start).max(corner);
        let to = scale.snap(self.along.end).min(card.width - corner);
        let thick = match self.look.mode {
            Mode::Dark => tokens::TABS_RAIL,
            Mode::Light => tokens::TABS_RAIL_DAY,
        };
        (to > from).then(|| Rectangle {
            x: card.x + from,
            y: card.y,
            width: to - from,
            height: scale.stroke(f32::from(thick)),
        })
    }
}

impl<M> Widget<M, Theme, Renderer> for Echo {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(line) = self.line(layout.bounds()) else {
            return;
        };
        let look = &self.look;
        let c = &look.colors;
        let signs = look.signs();
        renderer.with_layer(*viewport, |renderer| {
            if signs > 0.0 {
                for (out, opacity) in stroke_glow(look.scale, ContentGlow::Content) {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: line.expand(out),
                            border: Border {
                                color: color::alpha(c.primary, opacity * signs),
                                width: out,
                                radius: out.into(),
                            },
                            snap: true,
                            ..renderer::Quad::default()
                        },
                        Background::Color(Color::TRANSPARENT),
                    );
                }
            }
            let colour = match look.mode {
                Mode::Light => c.primary,
                Mode::Dark => color::mix(
                    color::recipe(c, look.mode, &tokens::PRIMARY_GLASS),
                    color::derived(c, tokens::PRIMARY_CORE),
                    signs,
                ),
            };
            renderer.fill_quad(
                renderer::Quad {
                    bounds: line,
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        });
    }
}

#[cfg(test)]
mod tests;
