//! Words that break onto more lines between words alone, as the mockups' browser and
//! `KubaOS.Components` break them: never inside a path, where iced breaks after a slash.
//!
//! # Owns
//!
//! - [`centred`] and [`filling`].
//!
//! # Not here
//!
//! - Words that break where iced breaks them: [`crate::text::text`].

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
use iced::widget;

use super::aligned;
use super::one_line;
use crate::look::Look;
use crate::probe::Role;
use crate::scale::Scale;
use crate::tokens::Type;

type Paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph;

/// `content` in `style` and `color`, as wide as itself on one line and as its room once it breaks
/// onto more, each line in its middle.
pub(crate) fn centred<'a, M: 'a>(look: &Look, content: impl Into<String>, style: Type, color: Color) -> Element<'a, M> {
    wrapped(look, content.into(), style, color, Horizontal::Center)
}

/// `content` in `style` and `color`, all its room wide, its lines from the start.
pub(crate) fn filling<'a, M: 'a>(look: &Look, content: impl Into<String>, style: Type, color: Color) -> Element<'a, M> {
    wrapped(look, content.into(), style, color, Horizontal::Left)
}

fn wrapped<'a, M: 'a>(look: &Look, words: String, style: Type, color: Color, align: Horizontal) -> Element<'a, M> {
    Element::new(Wrapped {
        content: aligned(words.clone(), style, color, align, Length::Fill),
        words,
        style,
        color,
        align,
        scale: look.scale,
    })
}

struct Wrapped<'a, M> {
    content: Element<'a, M>,
    words: String,
    style: Type,
    color: Color,
    align: Horizontal,
    scale: Scale,
}

/// The words measured last, the width they need on one line, and how they break in a room: none
/// when they keep to one line.
#[derive(Default)]
struct Measured {
    words: String,
    width: f32,
    room: Option<u32>,
    broken: Option<String>,
}

fn width_of(words: &str, style: Type) -> f32 {
    Paragraph::with_text(one_line(words, style)).min_width()
}

/// `words` in pieces, cut where a line may end: after a space, and after a hyphen between a word
/// and a letter.
fn pieces(words: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut chars = words.char_indices().peekable();
    let mut before = ' ';
    while let Some((at, ch)) = chars.next() {
        let letter = chars.peek().is_some_and(|&(_, next)| next.is_alphabetic());
        let hyphen = ch == '-' && letter && !before.is_whitespace() && before != '-';
        if ch == ' ' || hyphen {
            let end = at + ch.len_utf8();
            pieces.push(&words[start..end]);
            start = end;
        }
        before = ch;
    }
    pieces.push(&words[start..]);
    pieces
}

/// `words` in lines that fit `room`: each takes pieces while they fit, and a piece wider than the
/// room has a line of its own.
fn broken(words: &str, style: Type, room: f32) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for piece in pieces(words) {
        let longer = format!("{line}{piece}");
        if !line.is_empty() && width_of(longer.trim_end(), style) > room {
            lines.push(line.trim_end().to_owned());
            piece.clone_into(&mut line);
        } else {
            line = longer;
        }
    }
    lines.push(line);
    lines.join("\n")
}

impl<'a, M: 'a> Widget<M, Theme, Renderer> for Wrapped<'a, M> {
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
        let fills = self.align == Horizontal::Left;
        Size::new(if fills { Length::Fill } else { Length::Shrink }, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let room = limits.max().width;
        let measured = tree.state.downcast_mut::<Measured>();
        let fresh = measured.words != self.words;
        if fresh {
            measured.width = width_of(&self.words, self.style);
            measured.words.clone_from(&self.words);
        }
        if fresh || measured.room != Some(room.to_bits()) {
            measured.room = Some(room.to_bits());
            measured.broken = (measured.width > room).then(|| broken(&self.words, self.style, room));
        }
        let shown = measured.broken.as_ref().unwrap_or(&self.words);
        self.content = aligned(shown.clone(), self.style, self.color, self.align, Length::Fill);
        let mut limits = limits.loose();
        if self.align == Horizontal::Center {
            limits = limits.max_width(self.scale.snap_up(measured.width));
        }
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits);
        layout::Node::with_children(content.size(), vec![content])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        // As the words it was given, without the breaks put in them.
        let shown = tree.children[0].state.downcast_ref::<widget::text::State<Paragraph>>();
        let natural = shown.min_bounds();
        let mut role = Role::Text {
            content: self.words.clone(),
            natural: kubaos_geometry::Size {
                width: natural.width,
                height: natural.height,
            },
        };
        operation.custom(None, layout.bounds(), &mut role);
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
