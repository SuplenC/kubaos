//! Where a list's row sits: a live row's room, which opens, closes and glides, and the drop line
//! hung above a row.
//!
//! # Owns
//!
//! - [`Room`] and [`Hung`], each a row's box, and [`Share`], a loading line's.
//!
//! # Not here
//!
//! - How far open a room is and where it glides from: [`super::live`].

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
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

use crate::fade;
use crate::scale::Scale;

/// How a row stands in its room at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Standing {
    /// How much of its room it has, 0 to 1; with less than all of it, the room cuts it.
    pub grow: f32,
    pub opacity: f32,
    /// How far down from its place it is drawn.
    pub glide: f32,
    /// Whether it takes the pointer.
    pub live: bool,
}

impl Standing {
    pub(super) const SETTLED: Standing = Standing {
        grow: 1.0,
        opacity: 1.0,
        glide: 0.0,
        live: true,
    };
}

/// A row and the `gap` after it, as `standing` says.
pub(super) struct Room<'a, M> {
    pub row: Element<'a, M>,
    pub gap: f32,
    pub standing: Standing,
    pub scale: Scale,
}

impl<M> Room<'_, M> {
    /// The row alone, where the room has it.
    fn row(layout: Layout<'_>) -> Option<Layout<'_>> {
        layout.children().next()
    }
}

impl<M> Widget<M, Theme, Renderer> for Room<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.row)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.row));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let row = self
            .row
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits.loose());
        let size = row.size();
        let height = self.scale.snap((size.height + self.gap) * self.standing.grow);
        let glide = Point::new(0.0, self.scale.snap(self.standing.glide));
        layout::Node::with_children(Size::new(size.width, height), vec![row.move_to(glide)])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(row) = Self::row(layout)
            && self.standing.opacity > 0.0
        {
            self.row
                .as_widget_mut()
                .operate(&mut tree.children[0], row, renderer, operation);
        }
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
        let cursor = if self.standing.live {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        if let Some(row) = Self::row(layout) {
            self.row.as_widget_mut().update(
                &mut tree.children[0],
                event,
                row,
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
        Self::row(layout)
            .filter(|_| self.standing.live)
            .map_or_else(mouse::Interaction::default, |row| {
                self.row
                    .as_widget()
                    .mouse_interaction(&tree.children[0], row, cursor, viewport, renderer)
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
        let Some(row) = Self::row(layout) else {
            return;
        };
        let Standing { grow, opacity, .. } = self.standing;
        let draw = |renderer: &mut Renderer, seen: &Rectangle| {
            self.row
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, row, cursor, seen);
        };
        if grow >= 1.0 {
            // A settled row is drawn straight, so a list at rest costs no more for being live.
            if let Some(clip) = row.bounds().intersection(viewport) {
                fade::group(renderer, clip, opacity, |renderer| draw(renderer, viewport));
            }
        } else if let Some(clip) = layout.bounds().intersection(viewport) {
            fade::group(renderer, clip, opacity, |renderer| {
                renderer.with_layer(clip, |renderer| draw(renderer, &clip));
            });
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
        let row = Self::row(layout)?;
        self.row
            .as_widget_mut()
            .overlay(&mut tree.children[0], row, renderer, viewport, translation)
    }
}

/// A row with a `line` hung above it, which takes no room: `line`'s top `above` the row's, and its
/// ends `inset` in from the row's.
pub(super) struct Hung<'a, M> {
    pub row: Element<'a, M>,
    pub line: Element<'a, M>,
    pub inset: f32,
    pub above: f32,
}

impl<M> Widget<M, Theme, Renderer> for Hung<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.line), Tree::new(&self.row)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.line, &self.row].map(Element::as_widget));
    }

    fn size(&self) -> Size<Length> {
        self.row.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let row = self.row.as_widget_mut().layout(&mut tree.children[1], renderer, limits);
        let size = row.size();
        let across = (size.width - 2.0 * self.inset).max(0.0);
        let line = self
            .line
            .as_widget_mut()
            .layout(
                &mut tree.children[0],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(across, size.height)),
            )
            .move_to(Point::new(self.inset, -self.above));
        layout::Node::with_children(size, vec![line, row])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        for ((part, tree), layout) in [&mut self.line, &mut self.row]
            .into_iter()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            part.as_widget_mut().operate(tree, layout, renderer, operation);
        }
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
        if let Some(row) = layout.children().nth(1) {
            self.row.as_widget_mut().update(
                &mut tree.children[1],
                event,
                row,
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
            .nth(1)
            .map_or_else(mouse::Interaction::default, |row| {
                self.row
                    .as_widget()
                    .mouse_interaction(&tree.children[1], row, cursor, viewport, renderer)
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
        for ((part, tree), layout) in [&self.line, &self.row]
            .into_iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            part.as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }
}

/// `content` across a `share` of the room it gets, on whole device pixels.
pub(super) struct Share<'a, M> {
    pub content: Element<'a, M>,
    /// How much of the room, 0 to 1.
    pub of: f32,
    pub scale: Scale,
}

impl<M> Widget<M, Theme, Renderer> for Share<'_, M> {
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
        let factor = self.scale.factor();
        let across = (limits.max().width * self.of * factor).floor() / factor;
        let limits = layout::Limits::new(Size::ZERO, Size::new(across, limits.max().height));
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits);
        layout::Node::with_children(content.size(), vec![content])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, operation);
        }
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
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
        }
    }
}
