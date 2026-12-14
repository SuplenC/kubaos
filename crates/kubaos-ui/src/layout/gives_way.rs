//! Parts that give way to a short room: a [`super::backdrop`]'s picture over its words, Kōbō's
//! sign, which goes first where the screen can't hold all of them.
//!
//! # Owns
//!
//! - [`gives_way`], which marks a part, and [`fit`], which lays content out with as many of its
//!   marked parts as its room holds.
//!
//! # Not here
//!
//! - How much room there is: [`super::backdrop`].

use std::any::Any;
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
use iced::widget;

use super::gap;
use crate::look::Look;
use crate::snap::centre_x;
use crate::tokens::Space;

/// `part` in the middle of the width, `after` above what follows, gone with that gap where the
/// [`super::backdrop`] it is in can't hold it. The parts of one backdrop go in their order.
pub fn gives_way<'a, M: 'a>(look: &Look, part: impl Into<Element<'a, M>>, after: Space) -> Element<'a, M> {
    Element::new(GivesWay {
        part: widget::column![centre_x(look.scale, part), centre_x(look.scale, gap(after))].into(),
    })
}

struct GivesWay<'a, M> {
    part: Element<'a, M>,
}

/// Whether the part is gone, as the backdrop last laid out found it must be.
#[derive(Debug, Clone, Copy, Default)]
struct Gone(bool);

/// Sets the first `going` parts gone and the rest back, counting them and how many were gone.
#[derive(Debug, Default)]
struct Going {
    /// How many go; `None` only counts them.
    going: Option<usize>,
    parts: usize,
    were_gone: usize,
}

impl Operation for Going {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        let Some(gone) = state.downcast_mut::<Gone>() else {
            return;
        };
        self.were_gone += usize::from(gone.0);
        if let Some(going) = self.going {
            gone.0 = self.parts < going;
        }
        self.parts += 1;
    }
}

/// `content` laid out within `limits`, its parts that give way gone one after another until it is
/// no taller than `most`.
pub(super) fn fit<M>(
    content: &mut Element<'_, M>,
    tree: &mut Tree,
    renderer: &Renderer,
    limits: &layout::Limits,
    most: f32,
) -> layout::Node {
    let mut node = content.as_widget_mut().layout(tree, renderer, limits);
    let mark = |content: &mut Element<'_, M>, tree: &mut Tree, node: &layout::Node, going: Option<usize>| {
        let mut marked = Going {
            going,
            ..Going::default()
        };
        content
            .as_widget_mut()
            .operate(tree, Layout::new(node), renderer, &mut marked);
        marked
    };
    let found = mark(content, tree, &node, None);
    if found.parts == 0 || (node.size().height <= most && found.were_gone == 0) {
        return node;
    }
    for going in 0..=found.parts {
        mark(content, tree, &node, Some(going));
        node = content.as_widget_mut().layout(tree, renderer, limits);
        if node.size().height <= most {
            break;
        }
    }
    node
}

impl<M> Widget<M, Theme, Renderer> for GivesWay<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Gone>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Gone::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.part)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(slice::from_ref(&self.part));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.part.as_widget().size().width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        if tree.state.downcast_ref::<Gone>().0 {
            return layout::Node::new(Size::ZERO);
        }
        let part = self
            .part
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = part.size();
        layout::Node::with_children(Size::new(size.width, size.height), vec![part])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.custom(None, layout.bounds(), tree.state.downcast_mut::<Gone>());
        let Some(part) = layout.children().next() else {
            return;
        };
        self.part
            .as_widget_mut()
            .operate(&mut tree.children[0], part, renderer, operation);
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
        if let Some(part) = layout.children().next() {
            self.part.as_widget_mut().update(
                &mut tree.children[0],
                event,
                part,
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
            .map_or_else(mouse::Interaction::default, |part| {
                self.part
                    .as_widget()
                    .mouse_interaction(&tree.children[0], part, cursor, viewport, renderer)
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
        if let Some(part) = layout.children().next() {
            self.part
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, part, cursor, viewport);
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
        let part = layout.children().next()?;
        self.part
            .as_widget_mut()
            .overlay(&mut tree.children[0], part, renderer, viewport, translation)
    }
}
