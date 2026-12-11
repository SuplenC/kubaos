//! A pill's row: its items a gap apart, each in its own room as it leaves or arrives, and one
//! item's capsule in it.

use std::cell::Cell;
use std::rc::Rc;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;

use super::change::Way;
use crate::color;
use crate::control::state_layer;
use crate::look::Look;
use crate::look::radius;
use crate::tokens;
use crate::tokens::Radius;
use crate::tokens::Space;

/// How far a pill's press and its fill have gone, 0 to 1, as its control last drew them.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Pressed {
    pub rise: f32,
    pub press: f32,
}

/// [`Pressed`], written by the control as it draws its face and read by the content drawn after.
pub(super) type Shared = Rc<Cell<Pressed>>;

/// Draws a capsule's `fill` over `bounds`, the state layer over it as far as `rise`.
pub(super) fn draw_capsule(renderer: &mut Renderer, look: &Look, bounds: Rectangle, fill: Color, rise: f32) {
    for colour in [
        fill,
        color::alpha(state_layer(look, rise), state_layer(look, rise).a * fill.a),
    ] {
        if colour.a > 0.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default().rounded(radius(Radius::Full)),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        }
    }
}

/// A row of items, each with what it does.
pub(super) struct Rooms<'a, M> {
    pub look: Look,
    pub gap: f32,
    pub items: Vec<(Element<'a, M>, Way)>,
    /// How far the change has gone, 0 to 1: a room arriving is this open, and one leaving has this
    /// far closed.
    pub open: f32,
}

impl<M> Rooms<'_, M> {
    fn opened(&self, way: Way) -> f32 {
        match way {
            Way::Stays => 1.0,
            Way::Leaves => 1.0 - self.open,
            Way::Arrives => self.open,
        }
    }
}

impl<M> Widget<M, Theme, Renderer> for Rooms<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.items.iter().map(|(item, _)| Tree::new(item)).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let items: Vec<_> = self.items.iter().map(|(item, _)| item).collect();
        tree.diff_children(&items);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    // Each room is a node of its own around its item: as wide as the item times how open it is,
    // rounded up to a device pixel, the gap beside it closing with it.
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        let scale = self.look.scale;
        let opened: Vec<f32> = self.items.iter().map(|&(_, way)| self.opened(way)).collect();
        let nodes: Vec<layout::Node> = self
            .items
            .iter_mut()
            .zip(&mut tree.children)
            .map(|((item, _), tree)| item.as_widget_mut().layout(tree, renderer, &layout::Limits::NONE))
            .collect();
        let height = nodes
            .iter()
            .map(|node| scale.snap_up(node.size().height))
            .fold(0.0, f32::max);
        let mut x = 0.0;
        let mut rooms = Vec::with_capacity(nodes.len());
        for (index, (node, open)) in nodes.into_iter().zip(opened).enumerate() {
            let size = node.size();
            let closed = self.gap * (open - 1.0);
            if index > 0 {
                x += self.gap + closed;
            }
            let room = Size::new(scale.snap_up(size.width * open), scale.snap_up(size.height));
            let down = scale.centre(height - room.height);
            rooms.push(layout::Node::with_children(room, vec![node]).move_to(Point::new(scale.snap(x), down)));
            x += room.width;
            if index == 0 {
                x += closed;
            }
        }
        layout::Node::with_children(Size::new(scale.snap_up(x.max(0.0)), height), rooms)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        for (((item, _), tree), room) in self.items.iter_mut().zip(&mut tree.children).zip(layout.children()) {
            // A closed room shows nothing.
            if room.bounds().width > 0.0
                && let Some(inside) = room.children().next()
            {
                item.as_widget_mut().operate(tree, inside, renderer, operation);
            }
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
        for (((item, way), tree), room) in self.items.iter().zip(&tree.children).zip(layout.children()) {
            let Some(inside) = room.children().next() else {
                continue;
            };
            let open = self.opened(*way);
            if *way == Way::Stays {
                item.as_widget()
                    .draw(tree, renderer, theme, style, inside, cursor, viewport);
            } else if let Some(cut) = room.bounds().intersection(viewport) {
                let faded = renderer::Style {
                    text_color: color::alpha(style.text_color, style.text_color.a * open),
                };
                renderer.with_layer(cut, |renderer| {
                    item.as_widget()
                        .draw(tree, renderer, theme, &faded, inside, cursor, &cut);
                });
            }
        }
    }
}

/// One item's capsule in a pill's row: `content` on `fill` in `ink`, taking the pill's state
/// layer.
pub(super) struct Capsule<'a, M> {
    pub look: Look,
    pub content: Element<'a, M>,
    pub fill: Color,
    pub ink: Color,
    pub pressed: Shared,
}

impl<M> Widget<M, Theme, Renderer> for Capsule<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let end = f32::from(Space::S8.px());
        let height = f32::from(tokens::Size::BarCapsule.px());
        let size = Size::new(node.size().width + end * 2.0, height);
        let down = self.look.scale.centre(height - node.size().height);
        layout::Node::with_children(size, vec![node.move_to(Point::new(end, down))])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, operation);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        draw_capsule(
            renderer,
            &self.look,
            layout.bounds(),
            self.fill,
            self.pressed.get().rise,
        );
        if let Some(content) = layout.children().next() {
            let inked = renderer::Style { text_color: self.ink };
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, &inked, content, cursor, viewport);
        }
    }
}
