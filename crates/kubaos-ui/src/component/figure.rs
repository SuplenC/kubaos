//! Numbers that tick: a time, a timer, a stopwatch.
//!
//! # Owns
//!
//! - [`figure`].
//!
//! # Not here
//!
//! - A count that rolls to its next value: [`crate::component::rolling`].

use iced::Color;
use iced::Element;
use iced::Font;
use iced::Length;
use iced::Pixels;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Layout;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::text;
use iced::advanced::text::Paragraph as _;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment;

use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::snap::snap;
use crate::text::font;
use crate::text::line_height;
use crate::tokens::Type;

type Paragraph = <Renderer as text::Renderer>::Paragraph;

/// `words` in `style` and `color`, in a box as wide as the same words with every digit a 0, Geist's
/// widest, starting at its left edge: what sits beside it holds still as its digits change. Only
/// the digits are held; a colon, a sign or a unit takes its own width, so the box grows only when
/// the words' shape does (59:59 to 1:00:00).
pub fn figure<'a, M: 'a>(look: &Look, words: impl Into<String>, style: Type, color: Color) -> Element<'a, M> {
    let words = words.into();
    let held = Element::new(Held {
        widest: widest(&words),
        content: snap(look.scale, crate::text::text(words, style, color)),
        style,
        scale: look.scale,
    });
    probe::component("Figure", [style.name(), "", ""], Fixed::HEIGHT, held)
}

/// `words` with every digit a 0: the widest the same shape gets.
fn widest(words: &str) -> String {
    words
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect()
}

struct Held<'a, M> {
    content: Element<'a, M>,
    widest: String,
    style: Type,
    scale: Scale,
}

/// The widest words measured last, and the width they need.
#[derive(Default)]
struct Measured {
    words: String,
    width: f32,
}

impl<M> Widget<M, Theme, Renderer> for Held<'_, M> {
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
        tree.diff_children(&[&self.content]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let measured = tree.state.downcast_mut::<Measured>();
        if measured.words != self.widest {
            let shaped: text::Text<&str, Font> = text::Text {
                content: &self.widest,
                bounds: Size::INFINITE,
                size: Pixels(f32::from(self.style.size())),
                line_height: line_height(self.style),
                font: font(self.style),
                align_x: text::Alignment::Default,
                align_y: alignment::Vertical::Top,
                shaping: text::Shaping::default(),
                wrapping: text::Wrapping::None,
            };
            measured.width = Paragraph::with_text(shaped).min_width();
            measured.words.clone_from(&self.widest);
        }
        let width = self.scale.snap_up(measured.width);
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits.loose());
        layout::Node::with_children(Size::new(width, f32::from(self.style.line())), vec![content])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            if let Some(content) = layout.children().next() {
                self.content
                    .as_widget_mut()
                    .operate(&mut tree.children[0], content, renderer, operation);
            }
        });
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

#[cfg(test)]
mod tests;
