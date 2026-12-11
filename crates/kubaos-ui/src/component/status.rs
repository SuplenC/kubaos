//! A status message's box and its rail, which a [`crate::component::banner`] is drawn in.
//!
//! The box lies flat in the page: a fill, the sunken soft hairline and the content radius. Its tone
//! is a rail of neon down its start side, from the top padding to the bottom one with round ends:
//! the tone's core with a lit control's glow round it at night while the signs are on, its glass
//! while they are off, and the tone with no glow by day.
//!
//! # Owns
//!
//! - [`status`], the box, and its [`StatusSize`].
//!
//! # Not here
//!
//! - What it holds: each component.

use iced::Background;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Padding;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::border;

use crate::color;
use crate::elevation::Sunken;
use crate::focus::Tone;
use crate::focus::rings;
use crate::look::Look;
use crate::tokens;
use crate::tokens::Mode;
use crate::tokens::Radius;
use crate::tokens::Role;
use crate::tokens::Space;

/// How much room a status message takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatusSize {
    /// A page's.
    Regular,
    /// A small box outside a card.
    Small,
    /// A line inside a card, under the row it is about: no fill, no hairline and nothing inside.
    Line,
}

impl StatusSize {
    /// The room inside the box, at its top, its end and its foot.
    fn inset(self) -> f32 {
        match self {
            StatusSize::Regular => f32::from(Space::S16.px()),
            StatusSize::Small => f32::from(Space::S12.px()),
            StatusSize::Line => 0.0,
        }
    }

    /// How far in the rail's lane starts.
    fn lane(self) -> f32 {
        match self {
            StatusSize::Regular => f32::from(Space::S12.px()),
            StatusSize::Small => f32::from(Space::S8.px()),
            StatusSize::Line => 0.0,
        }
    }

    /// How far past the lane what it holds starts.
    fn past(self) -> f32 {
        match self {
            StatusSize::Regular => f32::from(Space::S12.px()),
            StatusSize::Small | StatusSize::Line => f32::from(Space::S8.px()),
        }
    }

    /// How thick the rail is.
    fn rail(self, mode: Mode) -> u16 {
        match (self, mode) {
            (StatusSize::Regular, Mode::Dark) => tokens::BANNER_RAIL,
            (StatusSize::Regular, Mode::Light) => tokens::BANNER_RAIL_DAY,
            (_, Mode::Dark) => tokens::TABS_RAIL,
            (_, Mode::Light) => tokens::TABS_RAIL_DAY,
        }
    }

    fn padding(self) -> Padding {
        Padding {
            left: self.lane() + LANE + self.past(),
            ..Padding::new(self.inset())
        }
    }
}

/// How wide the rail's lane is.
const LANE: f32 = Space::S4.px() as f32;

/// `content` in a status message's box on `fill`, its rail lit in `tone`. A line has no fill.
pub(crate) fn status<'a, M: 'a>(
    look: &Look,
    tone: Tone,
    fill: Role,
    size: StatusSize,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    Element::new(Status {
        look: *look,
        tone,
        fill: fill.of(&look.colors),
        size,
        content: content.into(),
    })
}

struct Status<'a, M> {
    look: Look,
    tone: Tone,
    fill: Color,
    size: StatusSize,
    content: Element<'a, M>,
}

impl<M> Status<'_, M> {
    fn draw_rail(&self, renderer: &mut Renderer, bounds: Rectangle) {
        let look = &self.look;
        let width = look.scale.stroke(f32::from(self.size.rail(look.mode)));
        let inset = self.size.inset();
        let rail = Rectangle {
            x: bounds.x + self.size.lane() + look.scale.snap((LANE - width) / 2.0),
            y: bounds.y + inset,
            width,
            height: (bounds.height - 2.0 * inset).max(0.0),
        };
        let mut quad = |bounds: Rectangle, colour: Color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: border::rounded(bounds.width / 2.0),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        };
        let signs = look.signs();
        if signs > 0.0 {
            for (out, opacity) in rings(look.scale) {
                quad(rail.expand(out), color::alpha(self.tone.tube(look), opacity * signs));
            }
        }
        quad(rail, color::mix(self.tone.glass(look), self.tone.core(look), signs));
    }
}

impl<M> Widget<M, Theme, Renderer> for Status<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let content = &mut self.content;
        layout::padded(limits, Length::Fill, Length::Shrink, self.size.padding(), |limits| {
            content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
        })
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let Some(content) = layout.children().next() else {
            return;
        };
        let widget = &mut self.content;
        operation.traverse(&mut |operation| {
            widget
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |content| {
                self.content
                    .as_widget()
                    .mouse_interaction(&tree.children[0], content, cursor, viewport, renderer)
            })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if self.size != StatusSize::Line {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Sunken::SOFT.border(&self.look, Radius::Content),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(self.fill),
            );
        }
        self.draw_rail(renderer, bounds);
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let content = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], content, renderer, viewport, translation)
    }
}
