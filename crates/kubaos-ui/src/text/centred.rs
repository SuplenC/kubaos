//! Words centred in their room: as wide as themselves on one line, as wide as the room once they
//! break onto more, each line in its middle.
//!
//! # Owns
//!
//! - [`centred`].
//!
//! # Not here
//!
//! - Words that start at their box's edge: [`crate::text::text`].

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
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::text::Paragraph as _;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment::Horizontal;

use super::aligned;
use super::one_line;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Type;

type Paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph;

/// `content` in `style` and `color`, wrapping, its lines centred.
pub(crate) fn centred<'a, M: 'a>(look: &Look, content: impl Into<String>, style: Type, color: Color) -> Element<'a, M> {
    let words = content.into();
    let shown = aligned(words.clone(), style, color, Horizontal::Center, Length::Fill);
    Element::new(Centred {
        content: shown,
        words,
        style,
        scale: look.scale,
    })
}

struct Centred<'a, M> {
    content: Element<'a, M>,
    words: String,
    style: Type,
    scale: Scale,
}

/// The words measured last, and the width they need on one line.
#[derive(Default)]
struct Measured {
    words: String,
    width: f32,
}

impl<M> Widget<M, Theme, Renderer> for Centred<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Measured>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Measured::default())
    }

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
        let measured = tree.state.downcast_mut::<Measured>();
        if measured.words != self.words {
            measured.width = Paragraph::with_text(one_line(&self.words, self.style)).min_width();
            measured.words.clone_from(&self.words);
        }
        let limits = limits.loose().max_width(self.scale.snap_up(measured.width));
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
