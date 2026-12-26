//! Text in a type style, and the fonts every app loads.
//!
//! # Owns
//!
//! - Turning a [`Type`] into an iced font, size and line height ([`text`], [`font`]), and the
//!   bundled font files ([`FONTS`]), in iced's font system before any text is measured
//!   ([`load_fonts`]).
//! - [`line`]: one line that ends in an ellipsis where it doesn't fit, for boxes whose height is
//!   fixed (a list row, a card's name); [`lines`]: a few, cut after a whole word.
//! - [`inked`] and [`widest`]: a label in the colour its control gives it ([`crate::control`]), and
//!   one as wide as the widest of the labels it changes between.
//! - Where text draws its ink ([`ink`]).
//! - Another program's words in its markup ([`markup`]).
//!
//! # Not here
//!
//! - The styles' values: [`crate::tokens`]. Icons: [`crate::icon`].

use std::ops::Range;

use iced::Color;
use iced::Element;
use iced::Font;
use iced::Length;
use iced::Pixels;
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
use iced::advanced::text::paragraph::Plain;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment;
use iced::font;
use iced::widget::text::IntoFragment;
use iced::widget::text::LineHeight;

use crate::probe::Tag;
use crate::probe::probe;
use crate::tokens::Family;
use crate::tokens::Type;
use crate::tokens::Weight;

pub(crate) mod ink;
mod lines;
mod loaded;
mod markup;
pub(crate) mod tabular;
pub(crate) mod wrapped;

pub(crate) use lines::LinesState;
pub use lines::lines;
pub(crate) use loaded::fonts;
pub use loaded::load_fonts;
pub(crate) use loaded::paragraph;
pub(crate) use loaded::plain;
pub(crate) use loaded::reshape;
pub(crate) use loaded::styled;
pub(crate) use markup::MarkupState;
pub use markup::markup;
pub use wrapped::centred;

/// Every font the type styles use, and the slants of the body's, for `iced::Settings::fonts`. An
/// app loads them at start, so it draws the same on a machine with none installed; the library's
/// own text loads them before it measures or shapes anything ([`load_fonts`]).
///
/// A static, so every crate passes iced the same bytes at the same address, by which iced knows
/// a font it has loaded: a constant is copied into each crate that names it, and each copy would
/// load again.
pub static FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/Geist-Light.ttf"),
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Geist-Italic.ttf"),
    include_bytes!("../assets/fonts/Geist-MediumItalic.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Medium.ttf"),
    include_bytes!("../assets/fonts/MPLUS1-subset.ttf"),
];

/// The font of `family` at `weight`.
pub fn family_font(family: Family, weight: Weight) -> Font {
    Font {
        family: font::Family::Name(family.name()),
        weight: match weight {
            Weight::Light => font::Weight::Light,
            Weight::Regular => font::Weight::Normal,
            Weight::Medium => font::Weight::Medium,
            Weight::Semibold => font::Weight::Semibold,
        },
        ..Font::DEFAULT
    }
}

/// The font a kana or kanji KubaOS can't know draws in at `weight`, an app's name's initial: the
/// whole M PLUS 1 the system installs, and the fallback's where a machine has none.
pub fn names_font(weight: Weight) -> Font {
    Font {
        family: font::Family::Name(crate::tokens::JP_NAMES),
        ..family_font(Family::Jp, weight)
    }
}

/// Whether `c` is a kana or a kanji, which M PLUS 1 draws and Geist doesn't: CJK's ideographs
/// through Extension G (U+3134F), its compatibility ones, and full- and half-width kana.
pub(crate) fn japanese(c: char) -> bool {
    matches!(c,
        '\u{3040}'..='\u{30ff}'
        | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}'
        | '\u{ff66}'..='\u{ff9f}'
        | '\u{20000}'..='\u{3134f}')
}

/// The font a type style draws with.
pub fn font(style: Type) -> Font {
    family_font(style.family(), style.weight())
}

/// The font apps draw with when a widget names none: body text.
pub fn default_font() -> Font {
    font(Type::Body)
}

/// Whether iced would end a line of `content` where the mockups' browser and `KubaOS.Components`
/// don't: it breaks after the slashes of a path.
fn breaks_astray(content: &str) -> bool {
    content.contains('/')
}

/// `content` in `style`, coloured `color`, on the style's line height, its lines breaking between
/// words and never inside a path.
pub fn text<'a, M: 'a>(content: impl IntoFragment<'a>, style: Type, color: Color) -> Element<'a, M> {
    let content = content.into_fragment();
    if breaks_astray(&content) {
        return wrapped::natural(content, style, Some(color));
    }
    probe(Tag::Text, styled(content, style).color(color))
}

/// [`text`], `width` wide, its lines ending or centred as `align` says where it wraps.
pub(crate) fn aligned<'a, M: 'a>(
    content: impl IntoFragment<'a>,
    style: Type,
    color: Color,
    align: alignment::Horizontal,
    width: Length,
) -> Element<'a, M> {
    let shaped = styled(content, style).align_x(align).width(width).color(color);
    probe(Tag::Text, shaped)
}

/// [`inked`], as wide as its room: words that fill their row, as a choice card's title does.
pub(crate) fn inked_filling<'a, M: 'a>(content: impl IntoFragment<'a>, style: Type) -> Element<'a, M> {
    let shaped = widget::text(content)
        .font(font(style))
        .size(f32::from(style.size()))
        .line_height(line_height(style))
        .width(Length::Fill);
    probe(Tag::Text, shaped)
}

/// A type style's line height, in absolute pixels so it stays on the grid.
pub fn line_height(style: Type) -> LineHeight {
    LineHeight::Absolute(Pixels(f32::from(style.line())))
}

/// `content` in `style` on the style's line height, in the label colour its control draws its
/// content with ([`crate::control`]), so it fades with the control as it lights.
pub fn inked<'a, M: 'a>(content: impl IntoFragment<'a>, style: Type) -> Element<'a, M> {
    let content = content.into_fragment();
    if breaks_astray(&content) {
        return wrapped::natural(content, style, None);
    }
    probe(Tag::Text, styled(content, style))
}

/// `shown` in `style`, in its control's label colour as [`inked`] is, in a box as wide as the
/// widest of `shown` and `alternatives`, centred in it: a label that changes between a few (Show
/// and Hide) keeps its width whichever it says.
pub fn widest<'a, M: 'a>(shown: impl Into<String>, alternatives: &[&str], style: Type) -> Element<'a, M> {
    probe(
        Tag::Text,
        Element::new(Widest {
            shown: shown.into(),
            alternatives: alternatives.iter().map(|&words| words.to_owned()).collect(),
            style,
        }),
    )
}

type Paragraph = <Renderer as text::Renderer>::Paragraph;

struct Widest {
    shown: String,
    alternatives: Vec<String>,
    style: Type,
}

/// A [`widest`]'s shaped label, and the width the widest of its words needs.
#[derive(Default)]
pub(crate) struct WidestState {
    shown: Plain<Paragraph>,
    words: Vec<String>,
    width: f32,
}

impl WidestState {
    /// The size the widest of its words needs, the box its shown words are centred in: the
    /// geometry check's natural size.
    pub(crate) fn min_bounds(&self) -> Size {
        Size::new(self.width, self.shown.min_bounds().height)
    }
}

impl Widest {
    fn shaped<'b>(&self, content: &'b str) -> text::Text<&'b str, Font> {
        text::Text {
            content,
            bounds: Size::INFINITE,
            size: Pixels(f32::from(self.style.size())),
            line_height: line_height(self.style),
            font: font(self.style),
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::default(),
            wrapping: text::Wrapping::None,
        }
    }

    fn words(&self) -> Vec<String> {
        std::iter::once(self.shown.clone())
            .chain(self.alternatives.iter().cloned())
            .collect()
    }
}

impl<M> Widget<M, Theme, Renderer> for Widest {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<WidestState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(WidestState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<WidestState>();
        let words = self.words();
        if state.words != words {
            reshape(&mut state.shown, self.shaped(&self.shown));
            state.width = words
                .iter()
                .map(|each| paragraph(self.shaped(each)).min_width())
                .fold(0.0, f32::max);
            state.words = words;
        }
        layout::Node::new(limits.resolve(
            Length::Shrink,
            Length::Shrink,
            Size::new(state.width, f32::from(self.style.line())),
        ))
    }

    fn operate(&mut self, _tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        operation.text(None, layout.bounds(), &self.shown);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::text::Renderer as _;
        let state = tree.state.downcast_ref::<WidestState>();
        let bounds = layout.bounds();
        let spare = (bounds.width - state.shown.min_width()).max(0.0);
        renderer.fill_paragraph(
            state.shown.raw(),
            Point::new(bounds.x + spare / 2.0, bounds.y),
            style.text_color,
            *viewport,
        );
    }
}

/// What ends a line cut short.
const ELLIPSIS: &str = "…";

/// `content` in `style` on one line, as wide as the room it gets at most: cut after the last
/// character that fits, with an ellipsis, where it is wider. Its box is the line it shows, and all
/// of the room where that cuts it, so what comes after it stays where it is whatever letter it is
/// cut at.
pub fn line<'a, M: 'a>(content: impl Into<String>, style: Type, color: Color) -> Element<'a, M> {
    probe(
        Tag::Text,
        Element::new(Line {
            content: content.into(),
            style,
            color: Some(color),
            leave: 0.0,
            marked: Vec::new(),
            mark: color,
        }),
    )
}

/// [`line`] in its control's label colour, as [`inked`] is.
pub fn inked_line<'a, M: 'a>(content: impl Into<String>, style: Type) -> Element<'a, M> {
    inked_line_leaving(content, style, 0.0)
}

/// [`inked_line`] cut so that it leaves `leave` logical pixels of its room to what comes after it.
pub(crate) fn inked_line_leaving<'a, M: 'a>(content: impl Into<String>, style: Type, leave: f32) -> Element<'a, M> {
    probe(
        Tag::Text,
        Element::new(Line {
            content: content.into(),
            style,
            color: None,
            leave,
            marked: Vec::new(),
            mark: Color::TRANSPARENT,
        }),
    )
}

/// [`line`] with the characters at `marked`, by their place in `content`, in `mark`: what a query
/// matched.
pub fn marked<'a, M: 'a>(
    content: impl Into<String>,
    style: Type,
    color: Color,
    marked: Vec<Range<usize>>,
    mark: Color,
) -> Element<'a, M> {
    probe(
        Tag::Text,
        Element::new(Line {
            content: content.into(),
            style,
            color: Some(color),
            leave: 0.0,
            marked,
            mark,
        }),
    )
}

struct Line {
    content: String,
    style: Type,
    /// None takes the colour its control draws its content with.
    color: Option<Color>,
    leave: f32,
    marked: Vec<Range<usize>>,
    mark: Color,
}

/// A [`line`]'s shaped text, and what it was fitted to: layout runs on every frame while anything
/// animates, and measuring isn't free.
#[derive(Default)]
pub(crate) struct LineState {
    shown: Plain<Paragraph>,
    /// Whether what it shows is cut short.
    cut: bool,
    /// The content and the room it was last fitted to.
    content: String,
    room: Option<u32>,
}

impl LineState {
    /// The size the text it shows needs: all of its room where that cuts it.
    pub(crate) fn min_bounds(&self) -> Size {
        let needed = self.shown.min_bounds();
        match self.room {
            Some(room) if self.cut => Size::new(f32::from_bits(room), needed.height),
            _ => needed,
        }
    }
}

impl Line {
    fn shaped<'b>(&self, content: &'b str) -> text::Text<&'b str, Font> {
        one_line(content, self.style)
    }
}

/// `content` in `style`, shaped on one line however long.
pub(crate) fn one_line(content: &str, style: Type) -> text::Text<&str, Font> {
    text::Text {
        content,
        bounds: Size::INFINITE,
        size: Pixels(f32::from(style.size())),
        line_height: line_height(style),
        font: font(style),
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Auto,
        wrapping: text::Wrapping::None,
    }
}

/// How wide `content` is in `style`, on one line.
pub(crate) fn advance(content: &str, style: Type) -> f32 {
    paragraph(one_line(content, style)).min_width()
}

/// The longest start of `content` that fits in `room` with an ellipsis after it, for content that
/// doesn't fit whole.
pub(crate) fn fit(content: &str, style: Type, room: f32) -> String {
    let chars: Vec<char> = content.chars().collect();
    let cut = |n: usize| chars[..n].iter().collect::<String>().trim_end().to_owned() + ELLIPSIS;
    let width = |content: &str| advance(content, style);
    let (mut fits, mut over) = (0, chars.len());
    while over - fits > 1 {
        let mid = usize::midpoint(fits, over);
        if width(&cut(mid)) <= room {
            fits = mid;
        } else {
            over = mid;
        }
    }
    cut(fits)
}

impl<M> Widget<M, Theme, Renderer> for Line {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<LineState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(LineState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<LineState>();
        let room = (limits.max().width - self.leave).max(0.0);
        if state.room != Some(room.to_bits()) || state.content != self.content {
            // Shaped whole first: most lines fit, and then that is the only shaping.
            reshape(&mut state.shown, self.shaped(&self.content));
            state.cut = state.shown.min_width() > room;
            if state.cut {
                let cut = fit(&self.content, self.style, room);
                reshape(&mut state.shown, self.shaped(&cut));
            }
            state.content.clone_from(&self.content);
            state.room = Some(room.to_bits());
        }
        let needed = state.shown.min_bounds();
        layout::Node::new(limits.resolve(
            Length::Shrink,
            Length::Shrink,
            Size::new(
                if state.cut { room } else { needed.width },
                f32::from(self.style.line()),
            ),
        ))
    }

    fn operate(&mut self, _tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        operation.text(None, layout.bounds(), &self.content);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        use iced::advanced::text::Renderer as _;
        let state = tree.state.downcast_ref::<LineState>();
        let bounds = layout.bounds();
        let ink = self.color.unwrap_or(style.text_color);
        let at = Point::new(bounds.x, bounds.y);
        if self.marked.is_empty() {
            renderer.fill_paragraph(state.shown.raw(), at, ink, *viewport);
            return;
        }
        // One layout of the line, drawn a stretch at a time, so its letters stay where they are
        // whichever are marked.
        for (stretch, marked) in stretches(state.shown.raw(), &self.marked, bounds.width) {
            let seen = Rectangle {
                x: at.x + stretch.start,
                width: stretch.end - stretch.start,
                ..bounds
            };
            if let Some(clip) = seen.intersection(viewport) {
                let color = if marked { self.mark } else { ink };
                renderer.with_layer(clip, |renderer| {
                    renderer.fill_paragraph(state.shown.raw(), at, color, clip);
                });
            }
        }
    }
}

/// Where the characters `marked` and those between them are along `shown`, `width` across, and
/// whether each stretch is marked.
fn stretches(shown: &Paragraph, marked: &[Range<usize>], width: f32) -> Vec<(Range<f32>, bool)> {
    let across = |place: usize| shown.grapheme_position(0, place).map_or(width, |at| at.x);
    let mut found = Vec::new();
    let mut from = 0.0;
    for place in marked {
        let (start, end) = (across(place.start), across(place.end));
        found.push((from..start, false));
        found.push((start..end, true));
        from = end;
    }
    found.push((from..width, false));
    found.retain(|(stretch, _)| stretch.end > stretch.start);
    found
}

#[cfg(test)]
mod tests;
