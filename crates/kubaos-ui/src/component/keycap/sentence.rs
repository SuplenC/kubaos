//! A sentence that names keys as it goes.

use std::mem;

use iced::Color;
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

use super::keycap;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::whole;
use crate::text::text;
use crate::tokens;
use crate::tokens::Space;
use crate::tokens::Type;

/// `words` in `style`, each `[Key]` in them a keycap where it stands in the line (`Hold [Super] and
/// drag`), wrapping. One that names keys sets its lines a keycap and 4 apart, so they are as tall
/// whether they hold a key or not and two keys one over the other never touch; one that doesn't is
/// plain wrapped text.
pub fn sentence<'a, M: 'a>(look: &Look, words: &str, style: Type, color: Color) -> Element<'a, M> {
    if pieces(words).iter().any(|piece| matches!(piece, Piece::Key(_))) {
        keyed(look, words, style, color)
    } else {
        text(words.to_owned(), style, color)
    }
}

/// [`sentence`], its lines a keycap and 4 apart whether it names a key or not.
pub(crate) fn keyed<'a, M: 'a>(look: &Look, words: &str, style: Type, color: Color) -> Element<'a, M> {
    runs(look, pieces(words), style, color)
}

/// `words` as they are, a `[…]` in them words and never a key, on lines a keycap and 4 apart as a
/// [`keyed`] sentence's are: words from outside, such as a feed's, in a line beside keyed ones.
pub(crate) fn even<'a, M: 'a>(look: &Look, words: &str, style: Type, color: Color) -> Element<'a, M> {
    runs(look, split_words(words), style, color)
}

/// `pieces` laid out one after another, each line a keycap and 4 tall.
fn runs<'a, M: 'a>(look: &Look, pieces: Vec<Piece>, style: Type, color: Color) -> Element<'a, M> {
    let middle = |tall: u16| look.scale.snap(f32::from(LINE - tall) / 2.0);
    let runs = pieces
        .into_iter()
        .map(|piece| match piece {
            Piece::Key(key) => Run {
                down: middle(tokens::Size::Keycap.px()),
                content: keycap(look, key),
            },
            Piece::Word(word) => Run {
                down: middle(style.line()),
                content: whole(look.scale, text(word, style, color)),
            },
        })
        .collect();
    probe::component("Sentence", ["", "", ""], Fixed::HOLDS, Element::new(Runs { runs }))
}

/// How tall a line of runs is.
const LINE: u16 = tokens::Size::Keycap.px() + Space::S4.px();

/// What a sentence is laid out from.
#[derive(Debug, PartialEq, Eq)]
enum Piece {
    /// A word, with the space after it.
    Word(String),
    Key(String),
}

/// `words` cut at its keys and after each space.
fn pieces(words: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut rest = words;
    while let Some((before, key, after)) = next_key(rest) {
        found.extend(split_words(before));
        found.push(Piece::Key(key.to_owned()));
        rest = after;
    }
    found.extend(split_words(rest));
    found
}

/// The first `[Key]` in `words`, between what is before it and what is after.
fn next_key(words: &str) -> Option<(&str, &str, &str)> {
    let (before, opened) = words.split_once('[')?;
    let (key, after) = opened.split_once(']')?;
    Some((before, key, after))
}

/// `words` cut where a space ends and a word starts, each word keeping the space after it.
fn split_words(words: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut word = String::new();
    for c in words.chars() {
        if !c.is_whitespace() && word.ends_with(char::is_whitespace) {
            found.push(Piece::Word(mem::take(&mut word)));
        }
        word.push(c);
    }
    if !word.is_empty() {
        found.push(Piece::Word(word));
    }
    found
}

/// A word or a key, and how far down its line it stands.
struct Run<'a, M> {
    down: f32,
    content: Element<'a, M>,
}

/// Runs one after another, on as many lines as they need, across all the room there is.
struct Runs<'a, M> {
    runs: Vec<Run<'a, M>>,
}

impl<M> Widget<M, Theme, Renderer> for Runs<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.runs.iter().map(|run| Tree::new(&run.content)).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let contents: Vec<_> = self.runs.iter().map(|run| &run.content).collect();
        tree.diff_children(&contents);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let room = limits.max().width;
        let unbounded = layout::Limits::new(Size::ZERO, Size::INFINITE);
        let line = f32::from(LINE);
        let (mut x, mut y, mut widest) = (0.0_f32, 0.0_f32, 0.0_f32);
        let mut nodes = Vec::with_capacity(self.runs.len());
        for (run, state) in self.runs.iter_mut().zip(&mut tree.children) {
            let node = run.content.as_widget_mut().layout(state, renderer, &unbounded);
            let width = node.size().width;
            // Every width is whole device pixels, so a hair over is float error, not a pixel.
            if x > 0.0 && x + width > room + 1e-3 {
                x = 0.0;
                y += line;
            }
            nodes.push(node.move_to(Point::new(x, y + run.down)));
            x += width;
            widest = widest.max(x);
        }
        let width = if room.is_finite() { room } else { widest };
        layout::Node::with_children(Size::new(width, y + line), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.traverse(&mut |operation| {
            for ((run, state), layout) in self.runs.iter_mut().zip(&mut tree.children).zip(layout.children()) {
                run.content.as_widget_mut().operate(state, layout, renderer, operation);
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
        for ((run, state), layout) in self.runs.iter_mut().zip(&mut tree.children).zip(layout.children()) {
            run.content
                .as_widget_mut()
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
        for ((run, state), layout) in self.runs.iter().zip(&tree.children).zip(layout.children()) {
            run.content
                .as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Piece;
    use super::pieces;
    use super::split_words;

    fn word(said: &str) -> Piece {
        Piece::Word(said.to_owned())
    }

    fn key(name: &str) -> Piece {
        Piece::Key(name.to_owned())
    }

    #[test]
    fn a_sentence_is_cut_at_its_keys_and_after_each_space() {
        let cut = pieces("Hold [Super] [Tab] to go.");

        assert_eq!(
            cut,
            [
                word("Hold "),
                key("Super"),
                word(" "),
                key("Tab"),
                word(" "),
                word("to "),
                word("go."),
            ]
        );
    }

    #[test]
    fn plain_words_keep_their_brackets_as_words() {
        assert_eq!(
            split_words("Gusts [Bft 8] now."),
            [word("Gusts "), word("[Bft "), word("8] "), word("now.")]
        );
    }

    #[test]
    fn a_bracket_never_closed_is_words() {
        assert_eq!(pieces("a [b"), [word("a "), word("[b")]);
    }
}
