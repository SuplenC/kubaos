//! Words wrapped across their room, a few lines of them at most.
//!
//! # Owns
//!
//! - [`lines`]: the words that fit whole, an ellipsis after the last.
//!
//! # Not here
//!
//! - One line, cut after a character: [`super::line`].

use iced::Color;
use iced::Element;
use iced::Length;
use iced::Point;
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
use iced::advanced::text::Renderer as _;
use iced::advanced::text::paragraph::Plain;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;

use super::ELLIPSIS;
use super::Paragraph;
use super::one_line;
use super::paragraph;
use super::reshape;
use crate::probe::Tag;
use crate::probe::probe;
use crate::tokens::Type;

/// `content` in `style` across all the room it gets, at most `most` lines of it: where it needs
/// more, as many whole words as fit with an ellipsis after the last, a comma, a semicolon or a
/// colon left at the cut going with it.
pub fn lines<'a, M: 'a>(content: impl Into<String>, style: Type, color: Color, most: u16) -> Element<'a, M> {
    probe(
        Tag::Text,
        Element::new(Lines {
            content: content.into(),
            style,
            color,
            most,
        }),
    )
}

struct Lines {
    content: String,
    style: Type,
    color: Color,
    most: u16,
}

/// A [`lines`]' shaped words, and what they were fitted to.
#[derive(Default)]
pub(crate) struct LinesState {
    shown: Plain<Paragraph>,
    words: String,
    content: String,
    room: Option<u32>,
}

impl LinesState {
    /// The size the words it shows need.
    pub(crate) fn min_bounds(&self) -> Size {
        self.shown.min_bounds()
    }
}

impl Lines {
    fn shaped<'b>(&self, content: &'b str, room: f32) -> text::Text<&'b str, iced::Font> {
        // An ellipsis after plain words leaves them set as they were, unkerned.
        let shaping = if self.content.is_ascii() {
            text::Shaping::Basic
        } else {
            text::Shaping::default()
        };
        text::Text {
            shaping,
            bounds: Size::new(room, f32::INFINITY),
            wrapping: text::Wrapping::WordOrGlyph,
            ..one_line(content, self.style)
        }
    }

    /// Whether `content` takes no more lines than it may, `room` wide.
    fn holds(&self, content: &str, room: f32) -> bool {
        let needed = paragraph(self.shaped(content, room)).min_height();
        needed <= f32::from(self.most * self.style.line()) + 0.5
    }

    /// What it shows, `room` wide.
    fn fitted(&self, room: f32) -> String {
        if self.holds(&self.content, room) {
            return self.content.clone();
        }
        let all: Vec<&str> = self.content.split_whitespace().collect();
        let cut = |kept: usize| {
            let words = all[..kept].join(" ");
            words.strip_suffix([',', ';', ':']).unwrap_or(&words).to_owned() + ELLIPSIS
        };
        let (mut fits, mut over) = (1, all.len());
        while over - fits > 1 {
            let middle = usize::midpoint(fits, over);
            if self.holds(&cut(middle), room) {
                fits = middle;
            } else {
                over = middle;
            }
        }
        cut(fits)
    }
}

impl<M> Widget<M, Theme, Renderer> for Lines {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<LinesState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(LinesState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<LinesState>();
        let room = limits.max().width;
        if state.room != Some(room.to_bits()) || state.content != self.content {
            state.words = self.fitted(room);
            reshape(&mut state.shown, self.shaped(&state.words, room));
            state.content.clone_from(&self.content);
            state.room = Some(room.to_bits());
        }
        layout::Node::new(limits.resolve(Length::Fill, Length::Shrink, state.shown.min_bounds()))
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        operation.text(None, layout.bounds(), &tree.state.downcast_ref::<LinesState>().words);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<LinesState>();
        let bounds = layout.bounds();
        renderer.fill_paragraph(state.shown.raw(), Point::new(bounds.x, bounds.y), self.color, *viewport);
    }
}
