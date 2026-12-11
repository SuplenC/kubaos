//! A count that rolls as it changes, as an odometer does.
//!
//! Its figures are tabular whatever its style, each in the middle of a slot as wide as the style's
//! own proportional 0 and the style's line tall that cuts what leaves it, rounded up to a whole
//! device pixel, so each slot starts on one. The box is as wide as its figures, never under the
//! widest value it is given, its figures held to its end, so nothing beside it moves as the count
//! grows a figure. A mark between figures (a clock's colon) has a slot as wide as its own advance.
//!
//! Only the figures that change roll. Going up, the new one comes in from below as the old one
//! leaves upward; going down, from above as the old one leaves downward, the pair moving together
//! over `short` on `standard`. A figure the count grows comes in from nothing, and one it sheds
//! leaves into nothing, just before the figures that stay, outside the box and uncut by it. The
//! box's width eases from the old figures' to the new over the same time, so an owner that centres
//! it moves it smoothly. A mark never rolls. With reduce motion the figures and the width change in
//! place.
//!
//! # Owns
//!
//! - [`rolling_number`], built up with [`RollingNumber`].
//!
//! # Not here
//!
//! - The count, and the buttons that change it: the app's. Shaping a figure: [`glyph`]. Where its
//!   ink sits: [`crate::text::ink`].

mod glyph;

use std::collections::HashMap;
use std::time::Instant;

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
use iced::advanced::widget::tree;
use kubaos_geometry::Role;

use self::glyph::Glyph;
use crate::look::Look;
use crate::motion::Motion;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::text::font;
use crate::text::ink;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Type;

/// Every digit: what a number's figures are unless it is given others, and what each is centred
/// for, so they share one baseline.
const DIGITS: &str = "0123456789";

/// A count of `value`, built up then drawn with [`RollingNumber::view`].
#[derive(Debug, Clone, Copy)]
pub struct RollingNumber<'a> {
    value: i64,
    widest: &'a str,
    format: fn(i64) -> String,
    figures: &'a str,
    centre: Option<(Type, &'a str)>,
    style: Type,
    color: Option<Color>,
}

/// `value` in `mono_large`, `on_surface`, in a box one figure wide until it is given a wider one.
pub fn rolling_number<'a>(value: i64) -> RollingNumber<'a> {
    RollingNumber {
        value,
        widest: "0",
        format: count,
        figures: DIGITS,
        centre: None,
        style: Type::MonoLarge,
        color: None,
    }
}

impl<'a> RollingNumber<'a> {
    /// The widest value it shows, its figures all 0: `"000"` for a count up to 999, `"0:00:00"` for
    /// a clock. A value wider than it widens the box.
    #[must_use]
    pub fn widest(self, widest: &'a str) -> Self {
        RollingNumber { widest, ..self }
    }

    /// How a value is written, figures and the marks between them: a clock's `1:02:10`. A count,
    /// never grouped or padded, until it is given another.
    #[must_use]
    pub fn format(self, format: fn(i64) -> String) -> Self {
        RollingNumber { format, ..self }
    }

    /// The glyphs that roll, one to a slot as wide as the widest of them, where they are not the
    /// digits: a kanji numeral's, 一 to 十. Anything else it writes is a mark.
    #[must_use]
    pub fn figures(self, figures: &'a str) -> Self {
        RollingNumber { figures, ..self }
    }

    /// Centres its figures for the mass of `words` in `style` rather than every figure's in its
    /// own, so a number set among others stands on their baseline.
    #[must_use]
    pub fn centre(self, style: Type, words: &'a str) -> Self {
        RollingNumber {
            centre: Some((style, words)),
            ..self
        }
    }

    /// The type style its figures are in.
    #[must_use]
    pub fn style(self, style: Type) -> Self {
        RollingNumber { style, ..self }
    }

    #[must_use]
    pub fn color(self, color: Color) -> Self {
        RollingNumber {
            color: Some(color),
            ..self
        }
    }

    pub fn view<M: 'a>(self, look: &Look) -> Element<'a, M> {
        let rolling = Element::new(Rolling {
            shown: (self.format)(self.value).chars().collect(),
            color: self.color.unwrap_or(look.colors.on_surface),
            scale: look.scale,
            motion: look.motion,
            number: self,
        });
        probe::component("RollingNumber", [self.style.name(), "", ""], Fixed::HEIGHT, rolling)
    }
}

/// `value` as a count: an integer is the same in every locale this formats for.
fn count(value: i64) -> String {
    value.to_string()
}

struct Rolling<'a> {
    number: RollingNumber<'a>,
    /// The value as it is written.
    shown: Vec<char>,
    color: Color,
    scale: Scale,
    motion: Motion,
}

/// One slot's figure or mark, the figure rolling out of it, and whether it rolls on the last
/// change. A slot with no figure is one the value shed, rolling its last out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Slot {
    figure: Option<char>,
    leaving: Option<char>,
    rolls: bool,
}

impl Slot {
    fn still(figure: char) -> Self {
        Slot {
            figure: Some(figure),
            ..Slot::default()
        }
    }
}

/// The slots going from `was` to `now`, the ends of the two lined up: a slot whose figure differs
/// rolls, the old figure leaving it. A slot that held a mark or takes one changes in place, as
/// every slot does where motion is `reduced`.
fn changed(was: &[char], now: &[char], is_mark: impl Fn(char) -> bool, reduced: bool) -> Vec<Slot> {
    let count = was.len().max(now.len());
    let at = |shown: &[char], index: usize| (index + shown.len()).checked_sub(count).map(|i| shown[i]);
    (0..count)
        .filter_map(|index| {
            let (old, figure) = (at(was, index), at(now, index));
            let in_place = reduced || old.is_some_and(&is_mark) || figure.is_some_and(&is_mark);
            let rolls = old != figure && !in_place;
            let slot = Slot {
                figure,
                leaving: old.filter(|_| rolls),
                rolls,
            };
            (figure.is_some() || rolls).then_some(slot)
        })
        .collect()
}

/// What a rolling number shows, and how far its last change has rolled.
struct State {
    value: i64,
    /// Every slot, from the first, the shed ones before those that stay.
    slots: Vec<Slot>,
    /// Which way the last change went: 1 up, -1 down.
    way: f32,
    started: Option<Instant>,
    /// When the box was last laid out, as the width it eases through is.
    now: Instant,
    /// The width the box eases from, until a change has rolled.
    from: Option<f32>,
    /// The width it was last laid out at.
    width: f32,
    glyphs: Glyphs,
}

/// The glyphs shown, shaped, and what their slots need, for one style.
#[derive(Default)]
struct Glyphs {
    style: Option<(Type, String)>,
    /// A figure's advance.
    figure: f32,
    /// Each mark's own advance.
    marks: HashMap<char, f32>,
    shaped: HashMap<char, Glyph>,
}

impl Glyphs {
    /// Shapes every glyph `slots` show in `number`'s style, and measures the slots its figures and
    /// the marks in `shown` and in its widest value need.
    fn hold(&mut self, number: &RollingNumber<'_>, shown: &[char], slots: &[Slot]) {
        let style = number.style;
        if self
            .style
            .as_ref()
            .is_none_or(|(s, f)| *s != style || f != number.figures)
        {
            self.figure = if number.figures == DIGITS {
                glyph::advance(style, '0')
            } else {
                number
                    .figures
                    .chars()
                    .map(|figure| glyph::advance(style, figure))
                    .fold(0.0, f32::max)
            };
            self.shaped.clear();
            self.marks.clear();
            self.style = Some((style, number.figures.to_owned()));
        }
        for mark in number.widest.chars().chain(shown.iter().copied()) {
            if !number.figures.contains(mark) {
                self.marks.entry(mark).or_insert_with(|| glyph::advance(style, mark));
            }
        }
        for shown in slots.iter().flat_map(|slot| [slot.figure, slot.leaving]).flatten() {
            self.shaped.entry(shown).or_insert_with(|| Glyph::new(style, shown));
        }
    }
}

impl Rolling<'_> {
    fn is_mark(&self, shown: char) -> bool {
        !self.number.figures.contains(shown)
    }

    /// The width of the slot `shown` sits in: a figure's, or a mark's own advance, rounded up to a
    /// whole device pixel.
    fn room(&self, glyphs: &Glyphs, shown: char) -> f32 {
        self.scale
            .snap_up(glyphs.marks.get(&shown).copied().unwrap_or(glyphs.figure))
    }

    /// The box's width at rest: its figures', never under its widest value's.
    fn across(&self, glyphs: &Glyphs) -> f32 {
        let wide = |shown: &mut dyn Iterator<Item = char>| shown.map(|each| self.room(glyphs, each)).sum::<f32>();
        wide(&mut self.shown.iter().copied()).max(wide(&mut self.number.widest.chars()))
    }

    /// How far the last change has rolled at `now`, 0 to 1.
    fn rolled(&self, state: &State, now: Instant) -> f32 {
        state.started.map_or(1.0, |at| {
            self.motion
                .progress(Duration::Short, Easing::Standard, now.saturating_duration_since(at))
        })
    }

    /// Where a glyph's baseline is under its line's top, in whole device pixels: where the mass of
    /// every figure, or of the words it is centred for, lands in the middle of the line. A mark is
    /// centred for its own.
    fn baseline(&self, shown: char) -> f32 {
        let number = &self.number;
        let own = font(number.style);
        let mass = if self.is_mark(shown) {
            ink::mass(own, shown.encode_utf8(&mut [0; 4]))
        } else {
            match number.centre {
                Some((style, words)) => ink::mass(font(style), words),
                None if number.figures == DIGITS => ink::digits(number.style),
                None => ink::mass(own, number.figures),
            }
        };
        let middle = self.scale.to_device(f32::from(number.style.line()) / 2.0);
        (middle + mass * self.scale.to_device(f32::from(number.style.size())) + 0.5).floor()
    }

    /// Each slot of `state` in `bounds`, its figures held to the end.
    fn placed<'b>(&'b self, state: &'b State, bounds: Rectangle) -> impl Iterator<Item = (Slot, Rectangle)> + 'b {
        let mut x = bounds.x + bounds.width;
        state.slots.iter().rev().map(move |slot| {
            let width = match slot.figure {
                Some(shown) => self.room(&state.glyphs, shown),
                None => self.scale.snap_up(state.glyphs.figure),
            };
            x -= width;
            (*slot, Rectangle { x, width, ..bounds })
        })
    }
}

impl<M> Widget<M, Theme, Renderer> for Rolling<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            value: self.number.value,
            slots: self.shown.iter().copied().map(Slot::still).collect(),
            way: 1.0,
            started: None,
            now: Instant::now(),
            from: None,
            width: 0.0,
            glyphs: Glyphs::default(),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        let was: Vec<char> = state.slots.iter().filter_map(|slot| slot.figure).collect();
        if was == self.shown {
            state.value = self.number.value;
            return;
        }
        let reduced = self.motion.is_reduced();
        let now = Instant::now();
        state.slots = changed(&was, &self.shown, |shown| self.is_mark(shown), reduced);
        state.way = if self.number.value > state.value { 1.0 } else { -1.0 };
        state.value = self.number.value;
        state.now = now;
        state.started = (!reduced).then_some(now);
        state.from = (!reduced).then_some(state.width);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        state.glyphs.hold(&self.number, &self.shown, &state.slots);
        let rest = self.across(&state.glyphs);
        state.from = state.from.filter(|from| (from - rest).abs() > f32::EPSILON);
        state.width = match state.from {
            Some(from) => self.scale.snap(from + (rest - from) * self.rolled(state, state.now)),
            None => rest,
        };
        layout::Node::new(limits.resolve(
            Length::Shrink,
            Length::Shrink,
            Size::new(state.width, f32::from(self.number.style.line())),
        ))
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        let state = tree.state.downcast_ref::<State>();
        let mut shown: Vec<(char, Rectangle)> = self
            .placed(state, layout.bounds())
            .filter_map(|(slot, bounds)| Some((slot.figure?, bounds)))
            .collect();
        shown.reverse();
        for (figure, bounds) in shown {
            let content = figure.to_string();
            let mut role = Role::Text {
                content: content.clone(),
                natural: kubaos_geometry::Size {
                    width: glyph::natural(self.number.style, figure),
                    height: bounds.height,
                },
            };
            operation.custom(None, bounds, &mut role);
            operation.traverse(&mut |operation| operation.text(None, bounds, &content));
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(iced::window::Event::RedrawRequested(at)) = event else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        if state.started.is_none() {
            return;
        }
        state.now = *at;
        if state.from.is_some() {
            shell.invalidate_layout();
        }
        if self.rolled(state, *at) < 1.0 {
            shell.request_redraw();
            return;
        }
        state.started = None;
        state.from = None;
        state.slots = self.shown.iter().copied().map(Slot::still).collect();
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
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let rolled = self.rolled(state, Instant::now());
        let top = self.scale.to_device(bounds.y).round();
        let line = self.scale.to_device(bounds.height);
        let mut draw = |shown: char, cell: Rectangle, down: f32, clip: Rectangle| {
            if let Some(glyph) = state.glyphs.shaped.get(&shown) {
                let x = cell.x + (cell.width - glyph.advance()) / 2.0;
                let baseline = top + self.baseline(shown) + (down * line).round();
                let y = glyph.top_for(baseline, self.scale);
                glyph.draw(renderer, Point::new(x, y), self.color, clip);
            }
        };
        for (slot, cell) in self.placed(state, bounds) {
            let Some(clip) = cell.intersection(viewport) else {
                continue;
            };
            let rolling = slot.rolls && rolled < 1.0;
            if let Some(leaving) = slot.leaving.filter(|_| rolling) {
                draw(leaving, cell, -rolled * state.way, clip);
            }
            if let Some(shown) = slot.figure {
                let down = if rolling { (1.0 - rolled) * state.way } else { 0.0 };
                draw(shown, cell, down, clip);
            }
        }
    }
}

#[cfg(test)]
mod tests;
