//! Words in a room of fixed width that scroll when they run past it, so nothing beside them moves
//! when they change.
//!
//! Words that fit sit still at the room's start. Words that run past it fade to nothing at the edge
//! that cuts them, `space.s16` in. Words that run past it hold at their start for
//! `marquee_hold`, then scroll left at `space.s32` per `marquee_pace`, a copy `space.s32` behind
//! them, until the copy stands where they began: the first frame again, so the loop never jumps,
//! and it holds again. Held, they glide to the nearer start over `medium` and stay there. New
//! words come in as the old ones fade where they stand. With reduce motion nothing scrolls: the
//! words that cross the room's edge end in an ellipsis.
//!
//! # Owns
//!
//! - [`marquee`], built up with [`Marquee`], and the pass its words run.
//!
//! # Not here
//!
//! - Whether what it names is paused, which holds it: the app's.

mod pass;

use std::time::Instant;

use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size as IcedSize;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::text;
use iced::advanced::text::paragraph::Plain;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment;
use iced::widget;
use kubaos_geometry::Role;

use self::pass::Pass;
use crate::color;
use crate::fade::Edge;
use crate::fade::mask_sides;
use crate::look::Look;
use crate::motion::Motion;
use crate::probe;
use crate::probe::Fixed;
use crate::probe::Sideways;
use crate::scale::Scale;
use crate::text::font;
use crate::text::line;
use crate::text::line_height;
use crate::text::plain;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

type Paragraph = <Renderer as text::Renderer>::Paragraph;

/// One run of words in its style and colour: a song, a separator, an artist.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub words: String,
    pub style: Type,
    pub color: Color,
}

/// The size token a marquee's room is as wide as, named by its owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Room {
    /// [`Size::NowPlaying`]: the bar's song and artist.
    NowPlaying,
}

impl Room {
    fn px(self) -> f32 {
        f32::from(match self {
            Room::NowPlaying => Size::NowPlaying.px(),
        })
    }

    fn word(self) -> &'static str {
        match self {
            Room::NowPlaying => "now_playing",
        }
    }
}

/// Words in a room, built up then drawn with [`Marquee::view`].
#[derive(Debug, Clone)]
pub struct Marquee {
    room: Room,
    parts: Vec<Part>,
    held: bool,
    pinned: Option<u16>,
}

/// `parts`, one after another, in a room `room` wide.
pub fn marquee(room: Room, parts: impl IntoIterator<Item = Part>) -> Marquee {
    Marquee {
        room,
        parts: parts.into_iter().collect(),
        held: false,
        pinned: None,
    }
}

impl Marquee {
    /// Held at its start when `held`: nothing scrolls until it is let go.
    #[must_use]
    pub fn held(self, held: bool) -> Self {
        Marquee { held, ..self }
    }

    /// Still `steps` times [`Space::S32`] along its pass: a sample of one under way.
    #[must_use]
    pub fn pinned(self, steps: u16) -> Self {
        Marquee {
            pinned: Some(steps),
            ..self
        }
    }

    pub fn view<'a, M: 'a>(self, look: &Look) -> Element<'a, M> {
        let variant = [self.room.word(), "", ""];
        let fixed = Fixed {
            holds: true,
            ..Fixed::BOTH
        };
        let shown = if look.motion.is_reduced() {
            self.cut(look)
        } else {
            Element::new(Scrolling {
                marquee: self,
                scale: look.scale,
                motion: look.motion,
            })
        };
        probe::component("Marquee", variant, fixed, shown)
    }

    /// The tallest of its parts' lines.
    fn height(&self) -> f32 {
        self.parts
            .iter()
            .map(|part| f32::from(part.style.line()))
            .fold(0.0, f32::max)
    }

    /// The words still, the part that crosses the room's edge ending in an ellipsis and those
    /// after it gone.
    fn cut<'a, M: 'a>(self, look: &Look) -> Element<'a, M> {
        let (room, height) = (self.room.px(), self.height());
        let mut left = room;
        let mut shown = widget::Row::new();
        for part in self.parts {
            if left <= 0.0 {
                break;
            }
            let natural = shaped(&part).min_width();
            let width = look.scale.snap_up(natural).min(left);
            let words = line(part.words, part.style, part.color);
            shown = shown.push(widget::container(words).width(width));
            left -= if natural > left { left } else { width };
        }
        widget::container(shown).width(room).height(height).clip(true).into()
    }
}

/// `part` shaped on one line.
fn shaped(part: &Part) -> Plain<Paragraph> {
    plain(text::Text {
        content: part.words.clone(),
        bounds: IcedSize::INFINITE,
        size: iced::Pixels(f32::from(part.style.size())),
        line_height: line_height(part.style),
        font: font(part.style),
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Auto,
        wrapping: text::Wrapping::None,
    })
}

/// The room's fades, at its start and its end, with the words `offset` along a pass `travel` long:
/// the start's grows as far as the words have moved and shrinks as their copy lands.
fn edges(offset: f32, travel: f32) -> (Edge, Edge) {
    let over = f32::from(Space::S16.px());
    let fade = |over: f32| Edge {
        clear: 0.0,
        over,
        strength: if over > 0.0 { 1.0 } else { 0.0 },
    };
    (fade(over.min(offset).min(travel - offset).max(0.0)), fade(over))
}

struct Scrolling {
    marquee: Marquee,
    scale: Scale,
    motion: Motion,
}

/// Words laid out: each part shaped, and where it starts.
struct Words {
    parts: Vec<Part>,
    shaped: Vec<(Plain<Paragraph>, f32)>,
    width: f32,
}

impl Words {
    /// `parts` one after another, each box rounded up to whole device pixels at `scale`.
    fn new(parts: &[Part], scale: Scale) -> Self {
        let mut width = 0.0;
        let shaped = parts
            .iter()
            .map(|part| {
                let shown = shaped(part);
                let x = width;
                width += scale.snap_up(shown.min_width());
                (shown, x)
            })
            .collect();
        Words {
            parts: parts.to_vec(),
            shaped,
            width,
        }
    }

    /// Whether they are `parts`' words, in their styles, whatever their colours.
    fn say(&self, parts: &[Part]) -> bool {
        self.parts
            .iter()
            .map(|part| (&part.words, part.style))
            .eq(parts.iter().map(|part| (&part.words, part.style)))
    }

    /// Draws the words from `at`, their opacity times `shown`.
    fn draw(&self, renderer: &mut Renderer, at: Point, shown: f32, clip: Rectangle) {
        use iced::advanced::text::Renderer as _;
        for (part, (words, x)) in self.parts.iter().zip(&self.shaped) {
            let start = Point::new(at.x + x, at.y);
            renderer.fill_paragraph(words.raw(), start, color::alpha(part.color, shown), clip);
        }
    }
}

/// The words it shows, the old ones leaving, and where its pass is.
struct State {
    words: Option<Words>,
    /// The scale the words were laid out at.
    laid: Option<Scale>,
    /// The words that left last, and how far they had scrolled.
    leaving: Option<(Words, f32)>,
    /// When the words last changed.
    changed: Option<Instant>,
    pass: Pass,
}

impl Scrolling {
    /// How far a pass travels, from the words' start to their copy's; `None` for words that fit.
    fn travel(&self, words: &Words) -> Option<f32> {
        (words.width > self.marquee.room.px()).then(|| words.width + f32::from(Space::S32.px()))
    }

    /// How far the words have scrolled at `now`, on a whole device pixel.
    fn offset(&self, state: &State, now: Instant) -> f32 {
        let Some(travel) = state.words.as_ref().and_then(|words| self.travel(words)) else {
            return 0.0;
        };
        let along = match self.marquee.pinned {
            Some(steps) => f32::from(steps) * f32::from(Space::S32.px()),
            None => state.pass.offset(travel, self.motion, now),
        };
        self.scale.snap(along)
    }

    /// How far into their arrival new words are: the share faded in and the share risen.
    fn arrived(&self, state: &State, now: Instant) -> (f32, f32) {
        let Some(changed) = state.changed else {
            return (1.0, 1.0);
        };
        let gone = now.saturating_duration_since(changed);
        let since = gone.saturating_sub(self.motion.duration(Duration::Micro));
        (
            self.motion.progress(Duration::Short, Easing::Standard, since),
            self.motion.progress(Duration::Medium, Easing::EmphasizedDecel, since),
        )
    }

    /// How much of the words that left still shows.
    fn left(&self, state: &State, now: Instant) -> f32 {
        let Some(changed) = state.changed else {
            return 0.0;
        };
        let gone = now.saturating_duration_since(changed);
        1.0 - self.motion.progress(Duration::Micro, Easing::StandardAccel, gone)
    }
}

impl<M> Widget<M, Theme, Renderer> for Scrolling {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            words: None,
            laid: None,
            leaving: None,
            changed: None,
            pass: Pass::new(self.marquee.held, Instant::now()),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        let now = Instant::now();
        // A colour changes with the theme, where the words stand.
        if let Some(words) = state.words.as_mut().filter(|words| words.say(&self.marquee.parts)) {
            words.parts.clone_from(&self.marquee.parts);
        } else if state.words.is_some() {
            let offset = self.offset(state, now);
            state.leaving = state.words.take().map(|words| (words, offset));
            state.changed = Some(now);
            let arrives = self.motion.duration(Duration::Micro) + self.motion.duration(Duration::Medium);
            state.pass = Pass::new(self.marquee.held, now + arrives);
            return;
        }
        let travel = state.words.as_ref().and_then(|words| self.travel(words)).unwrap_or(0.0);
        state.pass.hold(self.marquee.held, travel, self.motion, now);
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(
            Length::Fixed(self.marquee.room.px()),
            Length::Fixed(self.marquee.height()),
        )
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        if state.words.is_none() || state.laid != Some(self.scale) {
            state.words = Some(Words::new(&self.marquee.parts, self.scale));
            state.laid = Some(self.scale);
        }
        let size = IcedSize::new(self.marquee.room.px(), self.marquee.height());
        layout::Node::new(limits.resolve(Length::Fixed(size.width), Length::Fixed(size.height), size))
    }

    /// Its words, and where they run past the room, the scroll they are in: at rest every word and
    /// the copy's, under way what shows.
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        let state = tree.state.downcast_ref::<State>();
        let Some(words) = &state.words else {
            return;
        };
        let bounds = layout.bounds();
        let offset = self.offset(state, Instant::now());
        let report = |operation: &mut dyn Operation, start: f32| {
            for (part, (shown, x)) in words.parts.iter().zip(&words.shaped) {
                let natural = shown.min_width();
                let place = Rectangle {
                    x: bounds.x - offset + start + x,
                    width: self.scale.snap_up(natural),
                    height: f32::from(part.style.line()),
                    ..bounds
                };
                if offset > 0.0 && place.intersection(&bounds).is_none() {
                    continue;
                }
                let mut role = Role::Text {
                    content: part.words.clone(),
                    natural: kubaos_geometry::Size {
                        width: natural,
                        height: place.height,
                    },
                };
                operation.custom(None, place, &mut role);
                operation.traverse(&mut |operation| operation.text(None, place, &part.words));
            }
        };
        let Some(travel) = self.travel(words) else {
            report(operation, 0.0);
            return;
        };
        operation.custom(None, bounds, &mut Sideways);
        operation.traverse(&mut |operation| {
            report(operation, 0.0);
            report(operation, travel);
        });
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
        let Event::Window(iced::window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        if state.changed.is_some() {
            if self.arrived(state, *now) != (1.0, 1.0) {
                shell.request_redraw();
                return;
            }
            state.changed = None;
            state.leaving = None;
        }
        let travels = state.words.as_ref().is_some_and(|words| self.travel(words).is_some());
        if !travels || self.marquee.pinned.is_some() {
            return;
        }
        let pixel = self.scale.hairline();
        if let Some(at) = state.pass.next(pixel, self.motion, *now) {
            shell.request_redraw_at(at);
        }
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
        use iced::advanced::Renderer as _;
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let (Some(words), Some(clip)) = (&state.words, bounds.intersection(viewport)) else {
            return;
        };
        let now = Instant::now();
        let offset = self.offset(state, now);
        let (faded, risen) = self.arrived(state, now);
        let rise = self.scale.snap(f32::from(Space::S8.px()) * (1.0 - risen));
        let words_in_room = |renderer: &mut Renderer| {
            let start = Point::new(bounds.x - offset, bounds.y + rise);
            words.draw(renderer, start, faded, clip);
            if let Some(travel) = self.travel(words) {
                words.draw(renderer, Point::new(start.x + travel, start.y), faded, clip);
            }
            if let Some((old, scrolled)) = &state.leaving {
                let shown = self.left(state, now);
                let start = Point::new(bounds.x - scrolled, bounds.y);
                old.draw(renderer, start, shown, clip);
                if let Some(travel) = self.travel(old) {
                    old.draw(renderer, Point::new(start.x + travel, start.y), shown, clip);
                }
            }
        };
        match self.travel(words) {
            Some(travel) => {
                let (start, end) = edges(offset, travel);
                mask_sides(renderer, bounds, viewport, start, end, words_in_room);
            }
            None => renderer.with_layer(clip, words_in_room),
        }
    }
}

#[cfg(test)]
mod tests;
