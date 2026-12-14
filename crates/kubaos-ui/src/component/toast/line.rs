//! A toast's words with the key that undoes them after them.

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
use crate::snap::snap;
use crate::tokens::Space;

/// `said` and `hint` side by side, 16 apart and centred down the line. The hint keeps its width and
/// the words wrap in what is left: a hint is dropped whole where it has no room, and the key that
/// undoes what happened is the one thing a toast offers.
pub(super) fn hinted<'a, M: 'a>(
    look: &Look,
    said: impl Into<Element<'a, M>>,
    hint: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let gap = f32::from(Space::S16.px());
    let line = Element::new(Hinted {
        parts: [snap(look.scale, said), snap(look.scale, hint)],
        gap,
        scale: look.scale,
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

struct Hinted<'a, M> {
    /// The words, then the hint.
    parts: [Element<'a, M>; 2],
    gap: f32,
    scale: Scale,
}

impl<M> Widget<M, Theme, Renderer> for Hinted<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let room = limits.max();
        let mut within = |part: usize, width: f32| {
            let limits = layout::Limits::new(Size::ZERO, Size::new(width.max(0.0), room.height));
            self.parts[part]
                .as_widget_mut()
                .layout(&mut tree.children[part], renderer, &limits)
        };
        let hint = within(1, room.width);
        let said = within(0, room.width - self.gap - hint.size().width);

        let height = said.size().height.max(hint.size().height);
        let after = said.size().width + self.gap;
        let width = after + hint.size().width;
        let down = |node: &layout::Node| self.scale.centre(height - node.size().height);
        let children = vec![
            said.clone().move_to(Point::new(0.0, down(&said))),
            hint.clone().move_to(Point::new(after, down(&hint))),
        ];
        layout::Node::with_children(Size::new(width, height), children)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.traverse(&mut |operation| {
            for ((part, state), layout) in self.parts.iter_mut().zip(&mut tree.children).zip(layout.children()) {
                part.as_widget_mut().operate(state, layout, renderer, operation);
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
        for ((part, state), layout) in self.parts.iter_mut().zip(&mut tree.children).zip(layout.children()) {
            part.as_widget_mut()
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
        for ((part, state), layout) in self.parts.iter().zip(&tree.children).zip(layout.children()) {
            part.as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }
}
