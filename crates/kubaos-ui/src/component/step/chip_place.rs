//! Where a step's chip stands: beside its words, or under them where the row is too narrow.
//!
//! # Owns
//!
//! - [`chip_place`], one step's content either way, and [`in_column`], which puts every step's chip
//!   under its words once one step's must be.
//!
//! # Not here
//!
//! - What either way looks like: [`super`].

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;
use std::slice;

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Id;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;

/// `beside`, or `under` where its words would have less than `least` to themselves. `room` is the
/// room the words of `beside` are given, written as it is laid out.
pub(super) fn chip_place<'a, M: 'a>(
    beside: impl Into<Element<'a, M>>,
    under: impl Into<Element<'a, M>>,
    least: f32,
    room: Rc<Cell<Size>>,
) -> Element<'a, M> {
    Element::new(ChipPlace {
        ways: [beside.into(), under.into()],
        least,
        room,
    })
}

/// `steps`, one under the other, with their chips in one column: one step too narrow for its chip
/// beside its words takes every step's under them.
pub fn in_column<'a, M: 'a>(steps: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(InColumn { steps: steps.into() })
}

struct ChipPlace<'a, M> {
    /// The chip beside the words, then under them.
    ways: [Element<'a, M>; 2],
    least: f32,
    room: Rc<Cell<Size>>,
}

/// Where a step's chip stands, as last laid out.
#[derive(Debug, Clone, Copy, Default)]
struct Place {
    /// The row is too narrow for the chip beside its words.
    narrow: bool,
    /// Another step of its column is.
    with_another: bool,
}

impl Place {
    fn way(self) -> usize {
        usize::from(self.narrow || self.with_another)
    }
}

impl<M> Widget<M, Theme, Renderer> for ChipPlace<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Place>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Place::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.ways.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.ways);
    }

    fn size(&self) -> Size<Length> {
        self.ways[0].as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let beside = self.ways[0]
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let place = tree.state.downcast_mut::<Place>();
        place.narrow = self.room.get().width + 1e-3 < self.least;
        let shown = if place.way() == 0 {
            beside
        } else {
            self.ways[1]
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, limits)
        };
        layout::Node::with_children(shown.size(), vec![shown])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let place = tree.state.downcast_mut::<Place>();
        let way = place.way();
        operation.custom(None, layout.bounds(), place);
        let Some(shown) = layout.children().next() else {
            return;
        };
        self.ways[way]
            .as_widget_mut()
            .operate(&mut tree.children[way], shown, renderer, operation);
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
        let way = tree.state.downcast_ref::<Place>().way();
        if let Some(shown) = layout.children().next() {
            self.ways[way]
                .as_widget()
                .draw(&tree.children[way], renderer, theme, style, shown, cursor, viewport);
        }
    }
}

struct InColumn<'a, M> {
    steps: Element<'a, M>,
}

/// Counts the steps too narrow for their chip beside their words, and puts every step's with them.
#[derive(Debug, Default)]
struct Gather {
    /// Whether to put them all under; `None` only looks.
    under: Option<bool>,
    narrow: bool,
    /// Whether a step stands another way than the rest.
    apart: bool,
}

impl Operation for Gather {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        let Some(place) = state.downcast_mut::<Place>() else {
            return;
        };
        self.narrow |= place.narrow;
        if let Some(under) = self.under {
            self.apart |= place.way() != usize::from(under);
            place.with_another = under;
        }
    }
}

impl<M> Widget<M, Theme, Renderer> for InColumn<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.steps)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(slice::from_ref(&self.steps));
    }

    fn size(&self) -> Size<Length> {
        self.steps.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.steps.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let steps = self.steps.as_widget_mut();
        let tree = &mut tree.children[0];
        let mut node = steps.layout(tree, renderer, limits);
        let mut found = Gather::default();
        steps.operate(tree, Layout::new(&node), renderer, &mut found);
        let mut set = Gather {
            under: Some(found.narrow),
            ..Gather::default()
        };
        steps.operate(tree, Layout::new(&node), renderer, &mut set);
        if set.apart {
            node = steps.layout(tree, renderer, limits);
        }
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(steps) = layout.children().next() {
            self.steps
                .as_widget_mut()
                .operate(&mut tree.children[0], steps, renderer, operation);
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
        if let Some(steps) = layout.children().next() {
            self.steps.as_widget_mut().update(
                &mut tree.children[0],
                event,
                steps,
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
            .map_or_else(mouse::Interaction::default, |steps| {
                self.steps
                    .as_widget()
                    .mouse_interaction(&tree.children[0], steps, cursor, viewport, renderer)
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
        if let Some(steps) = layout.children().next() {
            self.steps
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, steps, cursor, viewport);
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
        let steps = layout.children().next()?;
        self.steps
            .as_widget_mut()
            .overlay(&mut tree.children[0], steps, renderer, viewport, translation)
    }
}
