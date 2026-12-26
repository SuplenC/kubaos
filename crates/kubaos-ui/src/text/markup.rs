//! Another program's words in Pango's markup, as `zenity` sends them.
//!
//! # Owns
//!
//! - [`markup`]: its words drawn, [`runs`]: its tags and entities read, and [`lay_out`]: its lines.
//!
//! # Not here
//!
//! - Plain text: [`super::text`].

use iced::Background;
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
use iced::advanced::Renderer as _;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::text;
use iced::advanced::text::Paragraph as _;
use iced::advanced::text::Renderer as _;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment;
use iced::font;

use super::font as style_font;
use super::line_height;
use super::paragraph;
use crate::look::Look;
use crate::probe::Tag;
use crate::probe::probe;
use crate::scale::Scale;
use crate::tokens::Type;

/// `words` in Pango's markup, in `style` across all the room they are given: `<b>` in
/// `body_strong`'s weight and the text's own colour, `<i>` slanted, `<a href>` in `cold`,
/// underlined, and the entities as their characters; any other tag shows as written. Their line
/// breaks are kept.
pub fn markup<'a, M: 'a>(look: &Look, words: &str, style: Type, color: Color) -> Element<'a, M> {
    let c = look.colors;
    let drawn = Markup {
        runs: runs(words),
        style,
        own: color,
        strong: c.on_surface,
        link: c.cold,
        scale: look.scale,
    };
    probe(Tag::Text, Element::new(drawn))
}

/// What colours a run: the innermost tag that has a colour of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Ink {
    #[default]
    Own,
    Strong,
    Link,
}

/// A run of words of one look.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Run {
    words: String,
    strong: bool,
    slanted: bool,
    link: bool,
    ink: Ink,
}

/// `words` in runs of one look each, the tags and entities read. A closing tag closes whichever is
/// open last.
fn runs(words: &str) -> Vec<Run> {
    let mut found: Vec<Run> = Vec::new();
    let mut open = vec![Run::default()];
    let mut rest = words;
    let mut written = String::new();
    while let Some(next) = rest.chars().next() {
        if let Some((tag, after)) = tag(rest) {
            flush(&mut found, &open, &mut written);
            let within = open.last().cloned().unwrap_or_default();
            match tag {
                Tagged::Closes => {
                    if open.len() > 1 {
                        open.pop();
                    }
                }
                Tagged::Strong => open.push(Run {
                    strong: true,
                    ink: Ink::Strong,
                    ..within
                }),
                Tagged::Slanted => open.push(Run {
                    slanted: true,
                    ..within
                }),
                Tagged::Link => open.push(Run {
                    link: true,
                    ink: Ink::Link,
                    ..within
                }),
            }
            rest = after;
        } else if let Some((character, after)) = entity(rest) {
            written.push(character);
            rest = after;
        } else {
            written.push(next);
            rest = &rest[next.len_utf8()..];
        }
    }
    flush(&mut found, &open, &mut written);
    found
}

/// Ends the run being `written`, in the look of the tag `open` last.
fn flush(found: &mut Vec<Run>, open: &[Run], written: &mut String) {
    if written.is_empty() {
        return;
    }
    let look = open.last().cloned().unwrap_or_default();
    found.push(Run {
        words: std::mem::take(written),
        ..look
    });
}

enum Tagged {
    Strong,
    Slanted,
    Link,
    Closes,
}

/// The tag `rest` starts with, and what follows it.
fn tag(rest: &str) -> Option<(Tagged, &str)> {
    let inside = rest.strip_prefix('<')?;
    let (closes, inside) = match inside.strip_prefix('/') {
        Some(inside) => (true, inside),
        None => (false, inside),
    };
    let opened = match inside.chars().next()? {
        'b' => Tagged::Strong,
        'i' => Tagged::Slanted,
        'a' => Tagged::Link,
        _ => return None,
    };
    let after = end(&inside[1..])?;
    Some((if closes { Tagged::Closes } else { opened }, after))
}

/// What follows the `>` that ends a tag, past the `href` it may have.
fn end(after_name: &str) -> Option<&str> {
    if let Some(after) = after_name.strip_prefix('>') {
        return Some(after);
    }
    let attribute = after_name.trim_start();
    if attribute.len() == after_name.len() {
        return None;
    }
    let (_, after) = attribute.strip_prefix("href=\"")?.split_once('"')?;
    after.strip_prefix('>')
}

/// The character the entity `rest` starts with stands for, and what follows it.
fn entity(rest: &str) -> Option<(char, &str)> {
    [
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&apos;", '\''),
        ("&amp;", '&'),
    ]
    .into_iter()
    .find_map(|(written, character)| Some((character, rest.strip_prefix(written)?)))
}

type Paragraph = <Renderer as text::Renderer>::Paragraph;

/// HAZARD: each run of a line is shaped on its own, not the whole as iced's rich text, which
/// always kerns: plain ASCII is drawn unkerned everywhere else, and the lines break elsewhere.
struct Markup {
    runs: Vec<Run>,
    style: Type,
    own: Color,
    strong: Color,
    link: Color,
    scale: Scale,
}

/// Words of one run on one line.
#[derive(Debug, Clone, PartialEq)]
struct Part {
    run: usize,
    words: String,
    width: f32,
}

type Line = Vec<Part>;

/// A [`markup`]'s lines, and what they were laid out from.
#[derive(Default)]
pub(crate) struct MarkupState {
    lines: Vec<Vec<(Part, Paragraph)>>,
    runs: Vec<Run>,
    room: f32,
    size: Size,
}

impl MarkupState {
    /// The size its words need.
    pub(crate) fn min_bounds(&self) -> Size {
        self.size
    }
}

impl Markup {
    /// The font of `run`.
    fn font(&self, run: &Run) -> Font {
        let font = style_font(if run.strong { Type::BodyStrong } else { self.style });
        let style = if run.slanted {
            font::Style::Italic
        } else {
            font::Style::Normal
        };
        Font { style, ..font }
    }

    fn color(&self, run: &Run) -> Color {
        match run.ink {
            Ink::Own => self.own,
            Ink::Strong => self.strong,
            Ink::Link => self.link,
        }
    }

    /// `words` shaped in `run`'s look, all of the text's as its whole needs.
    fn shape(&self, run: &Run, words: &str) -> Paragraph {
        let plain = self.runs.iter().all(|run| run.words.is_ascii());
        paragraph(text::Text {
            content: words,
            bounds: Size::INFINITE,
            size: Pixels(f32::from(self.style.size())),
            line_height: line_height(self.style),
            font: self.font(run),
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: if plain {
                text::Shaping::Basic
            } else {
                text::Shaping::Advanced
            },
            wrapping: text::Wrapping::None,
        })
    }

    fn lay_out(&self, room: f32) -> Vec<Line> {
        lay_out(&self.runs, room, |run, words| self.shape(run, words).min_width())
    }
}

fn width(line: &[Part]) -> f32 {
    line.iter().map(|part| part.width).sum()
}

/// `words` of run `run` after `line`, joined to what is before them when it is the same run's.
fn join(line: &mut Line, run: usize, words: &str, runs: &[Run], measure: &impl Fn(&Run, &str) -> f32) {
    let mut words = words.to_owned();
    if let Some(last) = line.pop_if(|last| last.run == run) {
        words.insert_str(0, &last.words);
    }
    let width = measure(&runs[run], &words);
    line.push(Part { run, words, width });
}

/// `runs` in lines no wider than `room`, broken at spaces and at the words' own line breaks; a
/// word wider than the room has a line of its own.
fn lay_out(runs: &[Run], room: f32, measure: impl Fn(&Run, &str) -> f32) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut line: Line = Vec::new();
    // The spaces since the line's last word, then the word they come before, in pieces of a run.
    let mut spaces: Vec<(usize, &str)> = Vec::new();
    let mut word: Vec<(usize, &str)> = Vec::new();
    let place = |lines: &mut Vec<Line>, line: &mut Line, spaces: &mut Vec<_>, word: &mut Vec<_>| {
        if word.is_empty() {
            return;
        }
        let mut longer = line.clone();
        for &(run, words) in spaces.iter().chain(word.iter()) {
            join(&mut longer, run, words, runs, &measure);
        }
        if !line.is_empty() && width(&longer) > room {
            lines.push(std::mem::take(line));
            for &(run, words) in word.iter() {
                join(line, run, words, runs, &measure);
            }
        } else {
            *line = longer;
        }
        spaces.clear();
        word.clear();
    };
    for (index, run) in runs.iter().enumerate() {
        for piece in pieces(&run.words) {
            if piece == "\n" {
                place(&mut lines, &mut line, &mut spaces, &mut word);
                lines.push(std::mem::take(&mut line));
                spaces.clear();
            } else if piece.starts_with(' ') {
                place(&mut lines, &mut line, &mut spaces, &mut word);
                spaces.push((index, piece));
            } else {
                word.push((index, piece));
            }
        }
    }
    place(&mut lines, &mut line, &mut spaces, &mut word);
    lines.push(line);
    lines
}

/// `words` in pieces: a line break, spaces, or neither.
fn pieces(words: &str) -> Vec<&str> {
    let kind = |c: char| match c {
        '\n' => 0,
        ' ' => 1,
        _ => 2,
    };
    let mut found = Vec::new();
    let mut from = 0;
    let mut before = None;
    for (at, character) in words.char_indices() {
        let this = kind(character);
        if before.is_some_and(|before| before != this || this == 0) {
            found.push(&words[from..at]);
            from = at;
        }
        before = Some(this);
    }
    if from < words.len() {
        found.push(&words[from..]);
    }
    found
}

impl<M> Widget<M, Theme, Renderer> for Markup {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<MarkupState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(MarkupState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<MarkupState>();
        layout::sized(limits, Length::Fill, Length::Shrink, |limits| {
            let room = limits.max().width;
            if state.lines.is_empty() || state.runs != self.runs || (state.room - room).abs() > f32::EPSILON {
                let lines = self.lay_out(room);
                let widest = lines.iter().map(|line| width(line)).fold(0.0, f32::max);
                let tall = lines.iter().map(|_| f32::from(self.style.line())).sum();
                state.size = Size::new(widest, tall);
                state.lines = lines
                    .into_iter()
                    .map(|line| {
                        line.into_iter()
                            .map(|part| {
                                let shaped = self.shape(&self.runs[part.run], &part.words);
                                (part, shaped)
                            })
                            .collect()
                    })
                    .collect();
                state.runs.clone_from(&self.runs);
                state.room = room;
            }
            state.size
        })
    }

    fn operate(&mut self, _tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        let shown: String = self.runs.iter().map(|run| run.words.as_str()).collect();
        operation.text(None, layout.bounds(), &shown);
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
        let state = tree.state.downcast_ref::<MarkupState>();
        let mut at = layout.position();
        for line in &state.lines {
            at.x = layout.position().x;
            for (part, shaped) in line {
                let Some(run) = self.runs.get(part.run) else {
                    continue;
                };
                let color = self.color(run);
                if run.link {
                    let under = Rectangle {
                        x: at.x,
                        y: self.scale.snap(at.y + under(self.style)),
                        width: part.width,
                        height: self.scale.hairline(),
                    };
                    let quad = renderer::Quad {
                        bounds: under,
                        snap: true,
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(quad, Background::Color(color));
                }
                renderer.fill_paragraph(shaped, at, color, *viewport);
                at.x += part.width;
            }
            at.y += f32::from(self.style.line());
        }
    }
}

/// How far under a line's top a link's underline is: under the baseline, as far as Geist sets it,
/// a tenth of its size.
fn under(style: Type) -> f32 {
    let (size, line) = (f32::from(style.size()), f32::from(style.line()));
    // Geist's ascent and descent, of its size, centred as a pair in the line.
    let (ascent, descent) = (1.005, 0.295);
    (line - (ascent + descent) * size) / 2.0 + ascent * size + 0.1 * size
}

#[cfg(test)]
mod tests;
