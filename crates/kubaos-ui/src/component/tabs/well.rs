//! The well a row of tabs shares: a pill as tall as a small control, its choices laid out equally
//! along it.

use iced::Background;
use iced::Border;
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

use crate::color;
use crate::grid;
use crate::grid::Span;
use crate::look::Look;
use crate::look::radius;
use crate::scale::Scale;
use crate::tokens;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Space;

/// How far in from the well's edge its choices lie.
pub(super) const INSET: Space = Space::S4;

/// As tall as a small control.
fn height() -> f32 {
    f32::from(tokens::Size::ControlSm.px())
}

/// Each choice's share of a well `width` wide at `scale`, from the well's left edge: equal, the
/// device pixels left over one each to the first.
pub(super) fn shares(width: f32, count: usize, scale: Scale) -> Vec<Span> {
    let inset = f32::from(INSET.px());
    grid::shares((width - 2.0 * inset).max(0.0), count, scale)
        .into_iter()
        .map(|span| Span {
            x: span.x + inset,
            ..span
        })
        .collect()
}

/// `choices` sharing the well, its fill at `dim` of its own opacity.
pub(super) struct Well<'a, M> {
    choices: Vec<Element<'a, M>>,
    look: Look,
    dim: f32,
    fills: bool,
}

impl<'a, M> Well<'a, M> {
    pub(super) fn new(look: &Look, choices: Vec<Element<'a, M>>, dim: f32) -> Well<'a, M> {
        Well {
            choices,
            look: *look,
            dim,
            fills: true,
        }
    }

    /// Whether it takes the room it is given, rather than its choices' own.
    pub(super) fn fills(self, fills: bool) -> Self {
        Well { fills, ..self }
    }
}

impl<M> Widget<M, Theme, Renderer> for Well<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.choices.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.choices);
    }

    fn size(&self) -> Size<Length> {
        let width = if self.fills { Length::Fill } else { Length::Shrink };
        Size::new(width, Length::Fixed(height()))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let scale = self.look.scale;
        let inset = f32::from(INSET.px());
        let tall = height() - 2.0 * inset;
        let loose = layout::Limits::new(Size::ZERO, Size::new(f32::INFINITY, tall));
        let widest = self
            .choices
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(choice, tree)| choice.as_widget_mut().layout(tree, renderer, &loose).size().width)
            .fold(0.0, f32::max);
        // No narrower than its widest choice's share for each, so no words are cut.
        let least = scale.snap_up(widest) * self.choices.len() as f32 + 2.0 * inset;
        let room = limits.max().width;
        let width = if self.fills && room.is_finite() {
            room.max(least)
        } else {
            least
        };
        let nodes = shares(width, self.choices.len(), scale)
            .into_iter()
            .zip(self.choices.iter_mut().zip(&mut tree.children))
            .map(|(span, (choice, tree))| {
                let size = Size::new(span.width, tall);
                choice
                    .as_widget_mut()
                    .layout(tree, renderer, &layout::Limits::new(size, size))
                    .move_to(Point::new(span.x, inset))
            })
            .collect();
        layout::Node::with_children(Size::new(width, height()), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let children = self.choices.iter_mut().zip(&mut tree.children).zip(layout.children());
        for ((choice, tree), layout) in children {
            choice.as_widget_mut().operate(tree, layout, renderer, operation);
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
        let children = self.choices.iter_mut().zip(&mut tree.children).zip(layout.children());
        for ((choice, tree), layout) in children {
            choice
                .as_widget_mut()
                .update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        self.choices
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((choice, tree), layout)| {
                choice
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let fill = color::alpha(
            self.look.colors.surface_container_highest,
            Opacity::Track.value() * self.dim,
        );
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: Border::default().rounded(radius(Radius::Full)),
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(fill),
        );
        for ((choice, tree), layout) in self.choices.iter().zip(&tree.children).zip(layout.children()) {
            choice
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        overlay::from_children(&mut self.choices, tree, layout, renderer, viewport, translation)
    }
}

impl<'a, M: 'a> From<Well<'a, M>> for Element<'a, M> {
    fn from(well: Well<'a, M>) -> Self {
        Element::new(well)
    }
}
