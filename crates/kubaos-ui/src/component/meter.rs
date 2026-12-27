//! Meters and sparklines: readings at a glance, as the system monitor shows them.
//!
//! A meter is a reading split into parts (memory as used and cache, a disk as used), on a progress
//! bar's track, each part easing to a new reading. A live one is a microphone's level as it comes,
//! with a tick at its latest peak. A sparkline is the last minute of a reading as a line, filled
//! under it.
//!
//! Each moves on its own: a meter asks for the next frame only while a part or its tick is on its
//! way, with nothing laid out again, and a sparkline keeps its drawing until its readings change.
//!
//! # Owns
//!
//! - [`meter`] and [`compact_meter`], [`live_meter`] and its [`Hearing`], and [`sparkline`], built
//!   up with [`Sparkline`].
//!
//! # Not here
//!
//! - Work that knows how far it is: [`crate::component::progress`].

use std::cell::RefCell;
use std::time::Instant;

use iced::Background;
use iced::Border;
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
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::renderer;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::mouse;
use iced::widget;
use iced::widget::canvas;
use iced::widget::canvas::Path;
use iced::widget::canvas::Stroke;
use iced::widget::canvas::stroke;
use iced::window;

use crate::color;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::motion::Tween;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Type;

/// A bar 8 tall split into `parts`, each a share from 0 to 1 and its colour, left to right; what
/// they leave is the track. Every part keeps the bar's rounded ends, and eases to a new reading
/// over [`Duration::Short`] on [`Easing::Linear`].
pub fn meter<'a, M: 'a>(look: &Look, parts: &[(f32, Color)]) -> Element<'a, M> {
    let mut end = 0.0_f32;
    let reaches = parts
        .iter()
        .map(|&(share, colour)| {
            end = (end + share.max(0.0)).min(1.0);
            (end, colour)
        })
        .collect();
    drawn(look, reaches, None)
}

/// [`meter`] a small control wide, for the bar's pill beside its symbol.
pub fn compact_meter<'a, M: 'a>(look: &Look, parts: &[(f32, Color)]) -> Element<'a, M> {
    widget::container(meter(look, parts))
        .width(f32::from(Size::ControlSm.px()))
        .into()
}

/// What a [`live_meter`] hears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hearing {
    /// The microphone's level, 0 to 1.
    Level(f32),
    /// The level with its peak tick held where it is said, a sample's.
    Held { level: f32, peak: f32 },
    /// Nothing, muted: the bar is empty, and starts again from nothing.
    Muted,
    /// Nothing, with no microphone: empty, its track dimmed as a disabled control's.
    Disabled,
}

/// A microphone's level as it comes, in the accent with no easing, and a tick at its latest peak:
/// it holds there for [`Duration::PeakHold`], then falls the whole bar per [`Duration::PeakFall`],
/// never under the level. The same with reduced motion: it is a reading.
pub fn live_meter<'a, M: 'a>(look: &Look, hearing: Hearing) -> Element<'a, M> {
    let level = match hearing {
        Hearing::Level(level) | Hearing::Held { level, .. } => level.clamp(0.0, 1.0),
        Hearing::Muted | Hearing::Disabled => 0.0,
    };
    drawn(look, vec![(level, look.colors.primary)], Some(hearing))
}

fn drawn<'a, M: 'a>(look: &Look, reaches: Vec<(f32, Color)>, hearing: Option<Hearing>) -> Element<'a, M> {
    let dim = if hearing == Some(Hearing::Disabled) {
        Opacity::DisabledContent.value()
    } else {
        1.0
    };
    let bar = Meter {
        reaches,
        hearing,
        track: color::alpha(look.colors.surface_container_highest, Opacity::Track.value() * dim),
        tick: look.colors.primary,
        motion: look.motion.no_reduced(),
        scale: look.scale,
    };
    probe::component("Meter", ["", "", ""], Fixed::HEIGHT, Element::new(bar))
}

struct Meter {
    /// Where each part ends, from the bar's left edge, and its colour.
    reaches: Vec<(f32, Color)>,
    /// What it hears, when it is live.
    hearing: Option<Hearing>,
    track: Color,
    tick: Color,
    motion: Motion,
    scale: Scale,
}

/// Where a meter's parts and its tick stand.
struct Standing {
    ends: Vec<Tween>,
    peak: Peak,
}

/// The highest level lately, and when it was heard; none until one is.
#[derive(Debug, Clone, Copy, Default)]
struct Peak {
    top: f32,
    since: Option<Instant>,
    /// Held where a sample puts it.
    held: bool,
}

impl Peak {
    /// When it starts to fall.
    fn falls(self, motion: Motion) -> Option<Instant> {
        self.since.map(|since| since + motion.duration(Duration::PeakHold))
    }

    /// Where it is at `now`, with the level at `under`.
    fn at(self, now: Instant, under: f32, motion: Motion) -> f32 {
        if self.held {
            return self.top.max(under);
        }
        let fallen = self.falls(motion).map_or(0.0, |falls| {
            now.saturating_duration_since(falls).as_secs_f32() / motion.duration(Duration::PeakFall).as_secs_f32()
        });
        (self.top - fallen).max(under)
    }

    /// `hearing` at `now`: a level as high as it stands holds it there.
    fn hear(&mut self, hearing: Hearing, now: Instant, motion: Motion) {
        match hearing {
            Hearing::Level(level) => {
                let level = level.clamp(0.0, 1.0);
                if self.held || level >= self.at(now, 0.0, motion) {
                    *self = Peak {
                        top: level,
                        since: Some(now),
                        held: false,
                    };
                }
            }
            Hearing::Held { level, peak } => {
                *self = Peak {
                    top: peak.max(level).clamp(0.0, 1.0),
                    since: None,
                    held: true,
                };
            }
            Hearing::Muted | Hearing::Disabled => *self = Peak::default(),
        }
    }
}

impl Meter {
    /// How far each part reaches, as an easing one starts.
    fn ends(&self) -> Vec<Tween> {
        self.reaches
            .iter()
            .map(|&(reach, _)| Tween::new(reach, Duration::Short, Easing::Linear))
            .collect()
    }
}

/// The part of `bounds`' pill inside `clip`, in `colour`.
fn fill_clipped(renderer: &mut Renderer, bounds: Rectangle, clip: Rectangle, colour: Color) {
    renderer.with_layer(clip, |renderer| fill(renderer, bounds, colour));
}

/// A bar's part in `bounds`, a pill in `colour`.
fn fill(renderer: &mut Renderer, bounds: Rectangle, colour: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border::default().rounded(radius(Radius::Full)),
            snap: true,
            ..renderer::Quad::default()
        },
        Background::Color(colour),
    );
}

impl<M> Widget<M, Theme, Renderer> for Meter {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Standing>()
    }

    fn state(&self) -> tree::State {
        let mut peak = Peak::default();
        if let Some(hearing) = self.hearing {
            peak.hear(hearing, Instant::now(), self.motion);
        }
        tree::State::new(Standing {
            ends: self.ends(),
            peak,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let now = Instant::now();
        let standing = tree.state.downcast_mut::<Standing>();
        if self.hearing.is_some() || standing.ends.len() != self.reaches.len() {
            standing.ends = self.ends();
        }
        for (end, &(reach, _)) in standing.ends.iter_mut().zip(&self.reaches) {
            end.to(reach, now);
        }
        if let Some(hearing) = self.hearing {
            standing.peak.hear(hearing, now, self.motion);
        }
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Fill, Length::Fixed(f32::from(Size::Progress.px())))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fill,
            Length::Fixed(f32::from(Size::Progress.px())),
            IcedSize::ZERO,
        ))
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
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let standing = tree.state.downcast_ref::<Standing>();
        if standing.ends.iter().any(|end| end.moving(*now)) {
            shell.request_redraw();
        }
        let level = self.reaches.first().map_or(0.0, |&(reach, _)| reach);
        if let Some(falls) = standing.peak.falls(self.motion)
            && standing.peak.at(*now, level, self.motion) > level
        {
            shell.request_redraw_at(falls.max(*now));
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
        let now = Instant::now();
        let standing = tree.state.downcast_ref::<Standing>();
        let bounds = layout.bounds();
        fill(renderer, bounds, self.track);
        // The last part first, so each one's rounded end shows over the one after it.
        for (&(reach, colour), end) in self.reaches.iter().zip(&standing.ends).rev() {
            // At rest a part is where its reading is: a tween's target may be a hair off it.
            let reach = if end.moving(now) { end.value(now) } else { reach };
            let width = self.scale.snap_up(bounds.width * reach).min(bounds.width);
            let part = Rectangle { width, ..bounds };
            if width <= 0.0 {
                continue;
            }
            // Too short to hold both round ends, a live part is cut by the bar's.
            match part.intersection(viewport) {
                Some(clip) if self.hearing.is_some() && width < bounds.height => {
                    fill_clipped(renderer, bounds, clip, colour);
                }
                _ => fill(renderer, part, colour),
            }
        }
        if self.hearing.is_none() {
            return;
        }
        let level = self.reaches.first().map_or(0.0, |&(reach, _)| reach);
        let peak = standing.peak.at(now, level, self.motion);
        if peak <= 0.0 {
            return;
        }
        let width = self.scale.thin();
        let tick = Rectangle {
            x: bounds.x + (self.scale.snap(bounds.width * peak) - width).max(0.0),
            width,
            ..bounds
        };
        if let Some(clip) = tick.intersection(viewport) {
            fill_clipped(renderer, bounds, clip, self.tick);
        }
    }
}

/// One reading: when, in milliseconds, and what it was.
pub type Sample = (f64, f32);

/// The time across a sparkline, in milliseconds: the last minute.
pub const SPAN: f64 = 60_000.0;

/// A sparkline of `samples`, oldest first, each as far across as its time is into the last minute,
/// the newest at the right edge, built up then drawn with [`Sparkline::view`].
#[derive(Debug, Clone)]
pub struct Sparkline {
    samples: Vec<Sample>,
    second: Vec<Sample>,
    max: f32,
    colour: Option<Color>,
    inline: bool,
}

/// The last minute of a reading as a line in the accent, filled under it with the accent's tint,
/// on a scale from 0 to 100, as wide as its room and [`Size::Sparkline`] tall.
#[must_use]
pub fn sparkline(samples: Vec<Sample>) -> Sparkline {
    Sparkline {
        samples,
        second: Vec::new(),
        max: DEFAULT_MAX,
        colour: None,
        inline: false,
    }
}

impl Sparkline {
    /// A second reading over the first, unfilled, in the tertiary colour: upload over download.
    #[must_use]
    pub fn second(self, second: Vec<Sample>) -> Self {
        Sparkline { second, ..self }
    }

    /// The top of the scale, or 0 to fit the highest sample with room above it.
    #[must_use]
    pub fn max(self, max: f32) -> Self {
        Sparkline { max, ..self }
    }

    /// The line's colour in place of the accent: a reading near its limit, in the warning colour.
    #[must_use]
    pub fn colour(self, colour: Color) -> Self {
        Sparkline {
            colour: Some(colour),
            ..self
        }
    }

    /// Inline in the bar: a line of small text tall and a small control wide.
    #[must_use]
    pub fn inline(self) -> Self {
        Sparkline { inline: true, ..self }
    }

    pub fn view<'a, M: 'a>(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let top = if self.max > 0.0 {
            self.max
        } else {
            // Fitted, the highest sample sits a little under the top, so the line never runs
            // along the graph's edge.
            let values = self.samples.iter().chain(&self.second).map(|&(_, value)| value);
            values.fold(1.0_f32, f32::max) * FIT_HEADROOM
        };
        let (width, height, variant) = if self.inline {
            let width = f32::from(Size::ControlSm.px());
            (Length::Fixed(width), f32::from(Type::Small.line()), "inline")
        } else {
            (Length::Fill, f32::from(Size::Sparkline.px()), "")
        };
        let graph = Graph {
            samples: self.samples,
            second: self.second,
            top,
            colour: self.colour.unwrap_or(c.primary),
            second_colour: c.tertiary,
            line: look.scale.thin(),
        };
        let drawn = canvas(graph).width(width).height(height);
        probe::component("Sparkline", [variant, "", ""], Fixed::HEIGHT, drawn)
    }
}

/// The top of a sparkline's scale unless set: a percentage's.
pub const DEFAULT_MAX: f32 = 100.0;

/// How far above the highest sample a fitted scale's top is.
const FIT_HEADROOM: f32 = 1.15;

#[derive(Debug, Clone, PartialEq)]
struct Graph {
    samples: Vec<Sample>,
    second: Vec<Sample>,
    top: f32,
    colour: Color,
    second_colour: Color,
    /// The thin stroke, whole device pixels at the scale.
    line: f32,
}

impl Graph {
    /// `series` as a line across `size`, its area down to the foot when `closed`.
    fn path(&self, series: &[Sample], size: IcedSize, closed: bool) -> Path {
        let newest = |series: &[Sample]| series.last().map_or(0.0, |&(time, _)| time);
        let end = newest(&self.samples).max(newest(&self.second));
        let across = |time: f64| size.width * (1.0 - ((end - time) / SPAN) as f32);
        let points = series.iter().map(|&(time, value)| {
            let share = (value / self.top).clamp(0.0, 1.0);
            let y = size.height - self.line / 2.0 - share * (size.height - self.line);
            Point::new(across(time), y)
        });
        Path::new(|b| {
            for (i, point) in points.enumerate() {
                if i == 0 {
                    b.move_to(point);
                } else {
                    b.line_to(point);
                }
            }
            if closed && let (Some(first), Some(last)) = (series.first(), series.last()) {
                b.line_to(Point::new(across(last.0), size.height));
                b.line_to(Point::new(across(first.0), size.height));
                b.close();
            }
        })
    }

    fn draw_series(&self, frame: &mut canvas::Frame, series: &[Sample], colour: Color, filled: bool) {
        if series.len() < 2 {
            return;
        }
        let size = frame.size();
        if filled {
            frame.fill(
                &self.path(series, size, true),
                color::alpha(colour, Opacity::Tint.value()),
            );
        }
        frame.stroke(
            &self.path(series, size, false),
            Stroke::default()
                .with_color(colour)
                .with_width(self.line)
                .with_line_join(stroke::LineJoin::Round),
        );
    }
}

/// A sparkline's drawing, kept until what it draws changes.
#[derive(Debug, Default)]
struct Kept {
    drawing: canvas::Cache,
    drawn: RefCell<Option<Graph>>,
}

impl<M> canvas::Program<M> for Graph {
    type State = Kept;

    fn draw(
        &self,
        kept: &Kept,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut drawn = kept.drawn.borrow_mut();
        if drawn.as_ref() != Some(self) {
            kept.drawing.clear();
            *drawn = Some(self.clone());
        }
        vec![kept.drawing.draw(renderer, bounds.size(), |frame| {
            self.draw_series(frame, &self.samples, self.colour, true);
            self.draw_series(frame, &self.second, self.second_colour, false);
        })]
    }
}

#[cfg(test)]
mod tests;
