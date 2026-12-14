//! Words that break onto more lines between words alone, as the mockups' browser and
//! `KubaOS.Components` break them: never inside a path, where iced breaks after a slash.
//!
//! # Owns
//!
//! - [`centred`], [`filling`] and [`natural`], and what one of them [`shown`] in its place holds.
//!
//! # Not here
//!
//! - Words iced breaks itself, which hold no path: [`crate::text::text`].

use std::ops::Range;

use iced::Color;
use iced::Element;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Layout;
use iced::advanced::Widget;
use iced::advanced::graphics::text::cosmic_text::Cursor;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment::Horizontal;
use iced::widget;

use super::advance;
use super::font;
use super::line_height;
use crate::look::Look;
use crate::probe::Role;
use crate::scale::Scale;
use crate::tokens::Family;
use crate::tokens::Type;

type Paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph;

/// `content` in `style` and `color`, as wide as itself on one line and as its room once it breaks
/// onto more, each line in its middle.
pub fn centred<'a, M: 'a>(look: &Look, content: impl Into<String>, style: Type, color: Color) -> Element<'a, M> {
    wrapped(content.into(), style, Some(color), Fit::Centred(look.scale))
}

/// `content` in `style` and `color`, all its room wide, its lines from the start.
pub(crate) fn filling<'a, M: 'a>(content: impl Into<String>, style: Type, color: Color) -> Element<'a, M> {
    wrapped(content.into(), style, Some(color), Fit::Filling)
}

/// `content` in `style`, as wide as its longest line, in `color` or the colour its control draws
/// its content with.
pub(crate) fn natural<'a, M: 'a>(content: impl Into<String>, style: Type, color: Option<Color>) -> Element<'a, M> {
    wrapped(content.into(), style, color, Fit::Natural)
}

fn wrapped<'a, M: 'a>(words: String, style: Type, color: Option<Color>, fit: Fit) -> Element<'a, M> {
    Element::new(Wrapped {
        content: set(words.clone(), style, color, fit),
        words,
        style,
        color,
        fit,
    })
}

/// How words take the room they are given.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fit {
    /// As wide as they are on one line, up to the room, each line in the middle, on whole device
    /// pixels at this scale.
    Centred(Scale),
    /// All of it, each line from the start.
    Filling,
    /// As wide as their longest line, each from the start.
    Natural,
}

/// `words`, their lines already broken, as iced draws them.
fn set<'a, M: 'a>(words: String, style: Type, color: Option<Color>, fit: Fit) -> Element<'a, M> {
    let (align, width) = match fit {
        Fit::Centred(_) => (Horizontal::Center, Length::Fill),
        Fit::Filling => (Horizontal::Left, Length::Fill),
        Fit::Natural => (Horizontal::Left, Length::Shrink),
    };
    widget::text(words)
        .font(font(style))
        .size(f32::from(style.size()))
        .line_height(line_height(style))
        .align_x(align)
        .width(width)
        .color_maybe(color)
        .into()
}

struct Wrapped<'a, M> {
    content: Element<'a, M>,
    words: String,
    style: Type,
    color: Option<Color>,
    fit: Fit,
}

/// The words measured last, the width they need on one line, and how they break in a room.
#[derive(Default)]
struct Measured {
    words: String,
    width: f32,
    room: Option<u32>,
    /// Which of the words each line holds; none when they keep to one line.
    lines: Option<Vec<Range<usize>>>,
}

/// What a text of this module draws: its shaped lines, and where each is in the words it was given.
pub(crate) struct Shown<'t> {
    pub(crate) paragraph: &'t Paragraph,
    lines: Option<&'t [Range<usize>]>,
}

/// What the text whose state `tree` is draws.
pub(crate) fn shown(tree: &Tree) -> Shown<'_> {
    let content = &tree.children[0].state;
    Shown {
        paragraph: content.downcast_ref::<widget::text::State<Paragraph>>().raw(),
        lines: tree.state.downcast_ref::<Measured>().lines.as_deref(),
    }
}

impl Shown<'_> {
    /// Where byte `at` of the words is in the paragraph. A space lost at a break is its line's end.
    pub(crate) fn cursor(&self, at: usize) -> Cursor {
        let Some(lines) = self.lines else {
            return Cursor::new(0, at);
        };
        let index = lines.partition_point(|line| line.start <= at).saturating_sub(1);
        let line = &lines[index];
        Cursor::new(index, at.min(line.end) - line.start)
    }

    /// The byte of the words `cursor` is at in the paragraph.
    pub(crate) fn byte(&self, cursor: Cursor) -> usize {
        let line = self.lines.and_then(|lines| lines.get(cursor.line));
        line.map_or(0, |line| line.start) + cursor.index
    }
}

/// Measures words in a style on one line.
struct Ruler {
    style: Type,
    /// How wide a character of a monospaced style is. Each of a log's hundreds of lines is measured
    /// again at every piece as it breaks, and counting takes the place of shaping it each time.
    figure: Option<f32>,
}

impl Ruler {
    fn new(style: Type) -> Ruler {
        let figure = (style.family() == Family::Mono).then(|| advance("0", style));
        Ruler { style, figure }
    }

    fn width(&self, words: &str) -> f32 {
        let printable = words.bytes().all(|byte| (b' '..=b'~').contains(&byte));
        match self.figure {
            Some(figure) if printable => figure * words.len() as f32,
            _ => advance(words, self.style),
        }
    }

    /// How many bytes of `words`, wider than `room`, fit in it: one character at least. None where
    /// they fit whole.
    fn overflow(&self, words: &str, room: f32) -> Option<usize> {
        if self.width(words.trim_end()) <= room {
            return None;
        }
        let ends: Vec<usize> = words.char_indices().map(|(at, _)| at).skip(1).collect();
        let fits = ends.partition_point(|&end| self.width(&words[..end]) <= room);
        ends.get(fits.saturating_sub(1)).copied()
    }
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

/// Which of `words` each of their lines in `room` holds: each takes pieces while they fit, and a
/// piece wider than the room starts a line of its own and runs on, cut after the last character
/// that fits.
fn broken(words: &str, ruler: &Ruler, room: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    for paragraph in words.split('\n') {
        let mut line = start..start;
        for piece in pieces(paragraph) {
            let longer = line.start..line.end + piece.len();
            if !line.is_empty() && ruler.width(words[longer.clone()].trim_end()) > room {
                lines.push(line.start..line.start + words[line.clone()].trim_end().len());
                line = line.end..longer.end;
            } else {
                line = longer;
            }
            while let Some(fits) = ruler.overflow(&words[line.clone()], room) {
                lines.push(line.start..line.start + fits);
                line.start += fits;
            }
        }
        lines.push(line);
        start += paragraph.len() + 1;
    }
    lines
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
        let width = if self.fit == Fit::Filling {
            Length::Fill
        } else {
            Length::Shrink
        };
        Size::new(width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let room = limits.max().width;
        let measured = tree.state.downcast_mut::<Measured>();
        let fresh = measured.words != self.words;
        if fresh || measured.room != Some(room.to_bits()) {
            let ruler = Ruler::new(self.style);
            if fresh {
                measured.width = self.words.split('\n').map(|line| ruler.width(line)).fold(0.0, f32::max);
                measured.words.clone_from(&self.words);
            }
            measured.room = Some(room.to_bits());
            measured.lines = (measured.width > room).then(|| broken(&self.words, &ruler, room));
        }
        if let Some(lines) = &measured.lines {
            let lines: Vec<&str> = lines.iter().map(|line| &self.words[line.clone()]).collect();
            self.content = set(lines.join("\n"), self.style, self.color, self.fit);
        } else {
            self.content = set(self.words.clone(), self.style, self.color, self.fit);
        }
        let mut limits = limits.loose();
        if let Fit::Centred(scale) = self.fit {
            limits = limits.max_width(scale.snap_up(measured.width));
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
