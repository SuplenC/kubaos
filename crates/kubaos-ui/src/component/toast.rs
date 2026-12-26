//! Toasts: one line that says what just happened, then goes.
//!
//! A toast arrives over [`Duration::Short`], rising into place as it fades in on
//! [`Easing::EmphasizedDecel`], stays [`DEFAULT_STAY`], and leaves over [`Duration::Medium`],
//! fading out on [`Easing::StandardAccel`]. The pointer on it holds it, and its stay starts again
//! once the pointer leaves. One shows at a time: the one another takes the place of fades out over
//! [`Duration::Micro`]. With reduce motion it doesn't rise.
//!
//! # Owns
//!
//! - [`toast`], what one looks like, built up with [`Toast`]; [`toast_at`], one at an age.
//! - [`Toasts`], the toast a surface shows and its life, which the app ticks while one shows.
//!
//! # Not here
//!
//! - The undo a toast offers: its surface's key, which the app answers.

mod line;

use std::time;
use std::time::Instant;

use iced::Element;
use iced::Length;
use iced::widget;

use crate::component::keycap::key_hints_in;
use crate::elevation::Raised;
use crate::elevation::Step;
use crate::elevation::raised;
use crate::fade;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Inset;
use crate::layout::row;
use crate::look::Look;
use crate::motion::Motion;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::centre_x;
use crate::snap::snap;
use crate::text::text;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Radius;
use crate::tokens::Space;
use crate::tokens::Type;

/// What a toast is drawn on: the inverse of the page's colours, so it reads over anything.
const SURFACE: Raised = Raised::inverse(Step::Two);

/// What a toast says, built up from [`toast`] then drawn with [`Toast::view`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    said: String,
    glyph: Option<Icon>,
    undo: Option<(&'static str, &'static str)>,
}

/// A toast saying `said`, which wraps past the room it gets.
pub fn toast(said: impl Into<String>) -> Toast {
    Toast {
        said: said.into(),
        glyph: None,
        undo: None,
    }
}

impl Toast {
    /// A symbol before the words, which says it faster.
    #[must_use]
    pub fn symbol(self, glyph: Icon) -> Toast {
        Toast {
            glyph: Some(glyph),
            ..self
        }
    }

    /// The key that undoes what it says, and what the key does: `("Ctrl+Z", "Undo")`.
    #[must_use]
    pub fn undo(self, combination: &'static str, does: &'static str) -> Toast {
        Toast {
            undo: Some((combination, does)),
            ..self
        }
    }

    /// What it says.
    #[must_use]
    pub fn said(&self) -> &str {
        &self.said
    }

    pub fn view<'a, M: 'a>(&self, look: &Look) -> Element<'a, M> {
        let ink = SURFACE.ink(look);
        let mut said = row(look, Space::S12).center();
        if let Some(glyph) = self.glyph {
            said = said.push(icon(look, glyph, Type::Body.icon(), ink));
        }
        let said = said.push(text(self.said.clone(), Type::Body, ink));
        let line = match self.undo {
            Some(undo) => line::hinted(look, said, key_hints_in(look, &[undo], ink)),
            None => row(look, Space::S16).center().push(said).into(),
        };
        let padded = widget::container(line).padding(Inset::all(Space::S12).padding());
        let shown = raised(look, SURFACE, Radius::Control, snap(look.scale, padded));
        probe::component("Toast", ["", "", ""], Fixed::HOLDS, shown)
    }

    /// The toast at `opacity`, its shadow with it, and `rise` under its place, in a box
    /// [`Space::S32`] taller than itself: it rises a whole device pixel at a time, so its edges
    /// stay sharp.
    fn placed<'a, M: 'a>(&self, look: &Look, (opacity, rise): (f32, f32)) -> Element<'a, M> {
        let rise = look.scale.snap(rise);
        widget::container(fade::at(opacity, self.view(look)))
            .padding(iced::Padding::ZERO.top(rise).bottom(RISE - rise))
            .into()
    }
}

/// How far under its place a toast arrives from.
const RISE: f32 = Space::S32.px() as f32;

/// How long a toast stays once it has arrived, before it leaves: [`Duration::Toast`], long enough
/// to read its line twice. Reduce motion caps a move, not a stay, so it is read as it is, not
/// through [`Motion::duration`].
pub const DEFAULT_STAY: time::Duration = time::Duration::from_millis(Duration::Toast.ms() as u64);

/// How a toast that started arriving `age` ago shows: its opacity, and how far under its place it
/// still is, in logical pixels.
fn arriving(motion: Motion, age: time::Duration) -> (f32, f32) {
    let arrived = motion.progress(Duration::Short, Easing::EmphasizedDecel, age);
    let rise = if motion.is_reduced() {
        0.0
    } else {
        (1.0 - arrived) * RISE
    };
    (arrived, rise)
}

/// How much of a toast that started leaving `age` ago is still there, over `leave`.
fn leaving(motion: Motion, leave: Duration, age: time::Duration) -> f32 {
    1.0 - motion.progress(leave, Easing::StandardAccel, age)
}

/// `shown` `age` into a life in which it stays `stay`, in a box [`Space::S32`] taller than itself
/// with it at the top.
pub fn toast_at<'a, M: 'a>(look: &Look, shown: &Toast, age: time::Duration, stay: time::Duration) -> Element<'a, M> {
    let (arrived, rise) = arriving(look.motion, age);
    let left = age.saturating_sub(look.motion.duration(Duration::Short) + stay);
    let there = leaving(look.motion, Duration::Medium, left);
    shown.placed(look, (arrived * there, rise))
}

/// The toast a surface shows, and the one it took the place of while that one goes. The app calls
/// [`Toasts::tick`] on every frame while one [shows](Toasts::showing).
#[derive(Debug, Clone, Default)]
pub struct Toasts {
    current: Option<Shown>,
    replaced: Option<Shown>,
    /// Whether the pointer is on the one showing.
    held: bool,
}

#[derive(Debug, Clone)]
struct Shown {
    toast: Toast,
    arrived: Instant,
    /// Since when its stay counts: once it has arrived, or the pointer has left it.
    stays: Instant,
    left: Option<(Instant, Duration)>,
}

impl Shown {
    fn leave(&mut self, over: Duration, now: Instant) {
        if self.left.is_none() {
            self.left = Some((now, over));
        }
    }

    fn gone(&self, motion: Motion, now: Instant) -> bool {
        self.left
            .is_some_and(|(at, over)| now.saturating_duration_since(at) >= motion.duration(over))
    }

    fn presence(&self, motion: Motion, now: Instant) -> (f32, f32) {
        let (arrived, rise) = arriving(motion, now.saturating_duration_since(self.arrived));
        let there = self.left.map_or(1.0, |(at, over)| {
            leaving(motion, over, now.saturating_duration_since(at))
        });
        (arrived * there, rise)
    }
}

impl Toasts {
    /// Says `toast` from `now`, in place of the one showing.
    pub fn say(&mut self, toast: Toast, motion: Motion, now: Instant) {
        if let Some(mut shown) = self.current.take() {
            shown.left = None;
            shown.leave(Duration::Micro, now);
            self.replaced = Some(shown);
        }
        self.current = Some(Shown {
            toast,
            arrived: now,
            stays: now + motion.duration(Duration::Short),
            left: None,
        });
    }

    /// The pointer on the toast showing, or off it again: on it, the toast stays.
    pub fn hold(&mut self, held: bool, now: Instant) {
        self.held = held;
        if let Some(shown) = &mut self.current
            && !held
        {
            shown.stays = now;
        }
    }

    /// Sends the one showing away once its stay is over, and drops the ones gone.
    pub fn tick(&mut self, motion: Motion, now: Instant) {
        if let Some(shown) = &mut self.current
            && !self.held
            && now.saturating_duration_since(shown.stays) >= DEFAULT_STAY
        {
            shown.leave(Duration::Medium, now);
        }
        self.current.take_if(|shown| shown.gone(motion, now));
        self.replaced.take_if(|shown| shown.gone(motion, now));
        if self.current.is_none() {
            self.held = false;
        }
    }

    /// Whether any of a toast is on the surface.
    #[must_use]
    pub fn showing(&self) -> bool {
        self.current.is_some() || self.replaced.is_some()
    }

    /// What the one showing says.
    #[must_use]
    pub fn said(&self) -> Option<&str> {
        self.current.as_ref().map(|shown| shown.toast.said())
    }

    /// The surface's toasts where they show: at its bottom, over what is there, 24 above the edge
    /// and 24 in from the sides, each in the middle on a whole device pixel. `on_hold` says the
    /// pointer came onto the one showing (true) or left it.
    pub fn view<'a, M: Clone + 'a>(&self, look: &Look, now: Instant, on_hold: impl Fn(bool) -> M) -> Element<'a, M> {
        let placed = |shown: &Shown| shown.toast.placed::<M>(look, shown.presence(look.motion, now));
        let layers = self
            .replaced
            .as_ref()
            .map(placed)
            .into_iter()
            .chain(self.current.as_ref().map(|shown| {
                match shown.left {
                    Some(_) => placed(shown),
                    None => widget::mouse_area(placed(shown))
                        .on_enter(on_hold(true))
                        .on_exit(on_hold(false))
                        .into(),
                }
            }));
        // A toast's box is the rise taller than it, so it reaches past the edge its toast is above.
        let edge = f32::from(Space::S24.px());
        let inset = iced::Padding::new(edge).bottom(edge - RISE);
        widget::Stack::with_children(layers.map(|layer| {
            widget::container(centre_x(look.scale, layer))
                .width(Length::Fill)
                .align_bottom(Length::Fill)
                .padding(inset)
                .into()
        }))
        .into()
    }
}

#[cfg(test)]
mod tests;
