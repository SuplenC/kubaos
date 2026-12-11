//! How much of a timer is left: an arc that empties clockwise from the top over a faint full
//! track, the spinner's ring and stroke.
//!
//! # Owns
//!
//! - [`ring`], built up with [`Ring`], and gliding its arc to empty while the timer runs.
//!
//! # Not here
//!
//! - The timer: the app's. Work of unknown length, and a share of work done: [`super::progress`].

use std::f32::consts::PI;
use std::time::Duration;
use std::time::Instant;

use iced::Color;
use iced::Element;
use iced::Event;
use iced::Point;
use iced::Radians;
use iced::Rectangle;
use iced::Renderer;
use iced::Theme;
use iced::mouse;
use iced::widget::Action;
use iced::widget::canvas;
use iced::widget::canvas::Path;
use iced::widget::canvas::Stroke;

use crate::color;
use crate::focus::ContentGlow;
use crate::focus::Tone;
use crate::focus::stroke_glow;
use crate::look::Look;
use crate::motion::Tween;
use crate::probe;
use crate::probe::Fixed;
use crate::tokens;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Size;

/// How many times the arc is drawn per device pixel its end travels, so a long timer redraws a
/// few times a second rather than at every frame.
const STEPS_PER_PIXEL: f32 = 4.0;

/// The ring's two sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingSize {
    /// [`IconSize::S16`]: a pill's symbol's place, before the time left.
    Pill,
    /// [`Size::ControlMd`]: the lead of a timer's row, in its tile's place.
    Lead,
}

impl RingSize {
    fn px(self) -> f32 {
        f32::from(match self {
            RingSize::Pill => IconSize::S16.px(),
            RingSize::Lead => Size::ControlMd.px(),
        })
    }

    fn word(self) -> &'static str {
        match self {
            RingSize::Pill => "pill",
            RingSize::Lead => "lead",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Running,
    Paused,
    Ended,
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::Running => "running",
            State::Paused => "paused",
            State::Ended => "ended",
        }
    }
}

/// A timer's ring, built up then drawn with [`Ring::view`].
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    size: RingSize,
    left: f32,
    /// The whole timer's length, `None` for a ring that holds still.
    total: Option<Duration>,
    state: State,
    tone: Tone,
}

/// A running timer's ring with `left` of it to go, 1 to 0. It holds still until
/// [`Ring::of`] says how long the whole timer is.
pub fn ring(size: RingSize, left: f32) -> Ring {
    Ring {
        size,
        left: left.clamp(0.0, 1.0),
        total: None,
        state: State::Running,
        tone: Tone::Accent,
    }
}

impl Ring {
    /// The whole timer's length: the arc glides from where it is given to empty in its share of
    /// it.
    #[must_use]
    pub fn of(self, total: Duration) -> Self {
        Ring {
            total: Some(total),
            ..self
        }
    }

    /// Held where it stands, its arc dimmed.
    #[must_use]
    pub fn paused(self) -> Self {
        Ring {
            state: State::Paused,
            ..self
        }
    }

    /// Rung: the track alone.
    #[must_use]
    pub fn ended(self) -> Self {
        Ring {
            state: State::Ended,
            ..self
        }
    }

    /// The tone its arc is lit in: the accent until it is given another.
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        Ring { tone, ..self }
    }

    pub fn view<'a, M: 'a>(self, look: &Look) -> Element<'a, M> {
        let night = look.mode == Mode::Dark;
        let tube = self.tone.tube(look);
        let px = self.size.px();
        let drawn: Element<'a, M> = canvas(Drawn {
            ring: self,
            track: color::alpha(tube, Opacity::SpinnerTrack.value()),
            arc: if night { self.tone.core(look) } else { tube },
            tube,
            glow: if night {
                stroke_glow(look.scale, ContentGlow::Content)
            } else {
                Vec::new()
            },
            width: look.scale.thin(),
            device: look.scale.hairline(),
            reduced: look.motion.is_reduced(),
        })
        .width(px)
        .height(px)
        .into();
        probe::component("Ring", [self.size.word(), self.state.word(), ""], Fixed::BOTH, drawn)
    }

    /// How long the arc takes to run out from `left` while it runs, `None` for one that stands.
    fn runs_out(&self, left: f32) -> Option<Duration> {
        let total = self.total.filter(|_| self.state == State::Running)?;
        (left > 0.0).then(|| total.mul_f32(left))
    }
}

/// The arc's clock: what it was last given, and where it ran from.
#[derive(Debug, Clone, Copy)]
struct Clock {
    /// The share and the length the app last gave, and the state it gave them in.
    given: (f32, Option<Duration>, State),
    from: f32,
    since: Instant,
    /// How lit the arc is: 1 running, 0 paused.
    lit: Tween,
}

impl Clock {
    fn new(ring: &Ring, now: Instant) -> Self {
        Clock {
            given: (ring.left, ring.total, ring.state),
            from: ring.left,
            since: now,
            lit: Tween::new(lit(ring.state), tokens::Duration::Short, Easing::Standard),
        }
    }

    /// Takes what `ring` gives at `now`: a share given again leaves the arc where it has run to,
    /// unless the timer had ended.
    fn take(&mut self, ring: &Ring, reduced: bool, now: Instant) {
        let given = (ring.left, ring.total, ring.state);
        if given == self.given {
            return;
        }
        let (left, total, state) = self.given;
        let was = Ring {
            left,
            total,
            state,
            ..*ring
        };
        let same = ring.left.to_bits() == left.to_bits() && state != State::Ended;
        self.from = if same { self.left(&was, reduced, now) } else { ring.left };
        self.since = now;
        self.lit.to(lit(ring.state), now);
        self.given = given;
    }

    /// The share left at `now`: gliding, or with `reduced` motion a step a second.
    fn left(&self, ring: &Ring, reduced: bool, now: Instant) -> f32 {
        let Some(length) = ring.runs_out(self.from) else {
            return self.from;
        };
        let gone = now.saturating_duration_since(self.since).as_secs_f32();
        let seconds = length.as_secs_f32();
        let run = if reduced {
            let steps = seconds.ceil().max(1.0);
            (gone / seconds * steps).floor() / steps
        } else {
            gone / seconds
        };
        self.from * (1.0 - run).max(0.0)
    }
}

/// How lit `state` leaves the arc, 0 to 1.
fn lit(state: State) -> f32 {
    if state == State::Paused { 0.0 } else { 1.0 }
}

struct Drawn {
    ring: Ring,
    track: Color,
    arc: Color,
    /// The glow's colour.
    tube: Color,
    /// The glow round the arc, as bands out from its stroke: each one's reach and opacity.
    glow: Vec<(f32, f32)>,
    width: f32,
    /// A device pixel, in logical ones.
    device: f32,
    reduced: bool,
}

impl Drawn {
    fn radius(&self) -> f32 {
        self.ring.size.px() / 2.0 - self.width
    }

    /// How long until the arc is drawn anew, `None` once it stands.
    fn next(&self, clock: &Clock, now: Instant) -> Option<Duration> {
        let length = self.ring.runs_out(clock.from)?;
        if self.ring.state != State::Running || clock.left(&self.ring, self.reduced, now) <= 0.0 {
            return None;
        }
        if self.reduced {
            return Some(length.div_f32(length.as_secs_f32().ceil().max(1.0)));
        }
        let travel = 2.0 * PI * self.radius() * clock.from / self.device;
        Some(length.div_f32((travel * STEPS_PER_PIXEL).max(1.0)))
    }
}

impl<M> canvas::Program<M> for Drawn {
    type State = Option<Clock>;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<Action<M>> {
        let Event::Window(iced::window::Event::RedrawRequested(now)) = event else {
            return None;
        };
        let clock = state.get_or_insert_with(|| Clock::new(&self.ring, *now));
        clock.take(&self.ring, self.reduced, *now);
        if clock.lit.moving(*now) {
            return Some(Action::request_redraw());
        }
        self.next(clock, *now)
            .map(|wait| Action::request_redraw_at(*now + wait))
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let now = Instant::now();
        let first = Clock::new(&self.ring, now);
        let clock = state.as_ref().unwrap_or(&first);
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let centre = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        frame.stroke(
            &Path::circle(centre, self.radius()),
            Stroke::default().with_width(self.width).with_color(self.track),
        );
        let left = clock.left(&self.ring, self.reduced, now);
        if self.ring.state != State::Ended && left > 0.0 {
            self.burn(&mut frame, centre, left, clock.lit.value(now));
        }
        vec![frame.into_geometry()]
    }
}

impl Drawn {
    /// The arc, from where the hand has reached round to the top, `lit` of the way from dimmed.
    fn burn(&self, frame: &mut canvas::Frame, centre: Point, left: f32, lit: f32) {
        let top = -PI / 2.0;
        let arc = Path::new(|b| {
            b.arc(canvas::path::Arc {
                center: centre,
                radius: self.radius(),
                start_angle: Radians(top + 2.0 * PI * (1.0 - left)),
                end_angle: Radians(top + 2.0 * PI),
            });
        });
        let round = |width, color| {
            Stroke::default()
                .with_width(width)
                .with_color(color)
                .with_line_cap(canvas::LineCap::Round)
        };
        for &(reach, opacity) in &self.glow {
            frame.stroke(
                &arc,
                round(self.width + 2.0 * reach, color::alpha(self.tube, opacity * lit)),
            );
        }
        let dim = Opacity::DisabledContent.value();
        frame.stroke(&arc, round(self.width, color::alpha(self.arc, dim + (1.0 - dim) * lit)));
    }
}

#[cfg(test)]
mod tests;
