//! A line of key hints kept to the width it is given.

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;

use crate::look::Look;
use crate::probe;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Tag;
use crate::scale::Scale;
use crate::tokens::Space;

/// `hints` side by side, 16 apart and centred down the line, as many as fit the width the line is
/// given, from the first: the one that would pass it is left out, and every one after it.
pub(super) fn fitting<'a, M: 'a>(look: &Look, hints: Vec<Element<'a, M>>) -> Element<'a, M> {
    let gap = f32::from(Space::S16.px());
    let line = Element::new(Room {
        hints,
        gap,
        scale: look.scale,
        shown: 0,
    });
    probe::probe(
        Tag::Layout {
            axis: Axis::X,
            gap,
            align: Align::Centre,
        },
        line,
    )
}

struct Room<'a, M> {
    hints: Vec<Element<'a, M>>,
    gap: f32,
    scale: Scale,
    /// How many hints the last layout found room for.
    shown: usize,
}

impl<M> Widget<M, Theme, Renderer> for Room<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.hints.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.hints);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let room = limits.max().width;
        // A hint is one line that never wraps: it takes the width it needs, whatever the room.
        let unbounded = layout::Limits::new(Size::ZERO, Size::INFINITE);
        let mut nodes = Vec::new();
        let mut end: f32 = 0.0;
        for (hint, state) in self.hints.iter_mut().zip(&mut tree.children) {
            let node = hint.as_widget_mut().layout(state, renderer, &unbounded);
            let x = if nodes.is_empty() { 0.0 } else { end + self.gap };
            // Every width is whole device pixels, so a hair over is float error, not a pixel.
            if x + node.size().width > room + 1e-3 {
                break;
            }
            end = x + node.size().width;
            nodes.push((x, node));
        }
        self.shown = nodes.len();
        let height = nodes.iter().map(|(_, node)| node.size().height).fold(0.0, f32::max);
        let children = nodes
            .into_iter()
            .map(|(x, node)| {
                let down = self.scale.centre(height - node.size().height);
                node.move_to(Point::new(x, down))
            })
            .collect();
        layout::Node::with_children(Size::new(end, height), children)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let shown = self.shown;
        operation.traverse(&mut |operation| {
            for ((hint, state), layout) in self
                .hints
                .iter_mut()
                .zip(&mut tree.children)
                .take(shown)
                .zip(layout.children())
            {
                hint.as_widget_mut().operate(state, layout, renderer, operation);
            }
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
        let shown = self.shown;
        for ((hint, state), layout) in self
            .hints
            .iter_mut()
            .zip(&mut tree.children)
            .take(shown)
            .zip(layout.children())
        {
            hint.as_widget_mut()
                .update(state, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        for ((hint, state), layout) in self
            .hints
            .iter()
            .zip(&tree.children)
            .take(self.shown)
            .zip(layout.children())
        {
            hint.as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }
}
