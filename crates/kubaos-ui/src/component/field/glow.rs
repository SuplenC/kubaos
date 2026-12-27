//! How a field's caret comes on, and the glow round it while you type.
//!
//! # Owns
//!
//! - [`Struck`]: the caret striking on as the keyboard comes in.
//! - [`Typing`]: the glow coming in with a key, holding, and fading once the keys stop.
//!
//! # Not here
//!
//! - Drawing either, and how bright the signs burn: the field.

use std::time;
use std::time::Instant;

use crate::motion::Motion;
use crate::tokens::Duration;
use crate::tokens::Easing;

/// A caret striking on, from the moment the keyboard came in; one that was there from the start
/// is lit.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Struck(Option<Instant>);

impl Struck {
    pub(super) fn on(&mut self, now: Instant) {
        self.0 = Some(now);
    }

    /// How long a strike takes: nothing with reduced motion, a short fade with the stutter off.
    pub(super) fn lasts(motion: Motion) -> time::Duration {
        if motion.is_reduced() {
            return time::Duration::ZERO;
        }
        motion.duration(if motion.strikes() {
            Duration::Medium
        } else {
            Duration::Short
        })
    }

    /// The caret's brightness at `now`, 0 to 1.
    pub(super) fn value(self, motion: Motion, now: Instant) -> f32 {
        let Some(at) = self.0 else {
            return 1.0;
        };
        let elapsed = now.saturating_duration_since(at);
        if elapsed >= Struck::lasts(motion) {
            1.0
        } else if motion.strikes() {
            motion.strike(elapsed)
        } else {
            motion.progress(Duration::Short, Easing::Standard, elapsed)
        }
    }

    pub(super) fn moving(self, motion: Motion, now: Instant) -> bool {
        self.0
            .is_some_and(|at| now.saturating_duration_since(at) < Struck::lasts(motion))
    }
}

/// The glow a key brings to the caret: in from wherever it was, held, then faded out. With reduced
/// motion it shows and hides at once.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Typing(Option<Lit>);

#[derive(Debug, Clone, Copy)]
struct Lit {
    at: Instant,
    from: f32,
    held: time::Duration,
}

impl Typing {
    /// Lights it at `now`, held for the caret's hold and `besides` more, the strike it waits out.
    pub(super) fn on(&mut self, motion: Motion, besides: time::Duration, now: Instant) {
        self.0 = Some(Lit {
            at: now,
            from: self.value(motion, now),
            // The hold isn't a move, so reduced motion doesn't shorten it.
            held: motion.no_reduced().duration(Duration::CaretHold) + besides,
        });
    }

    /// How much of the glow shows at `now`, 0 to 1.
    pub(super) fn value(self, motion: Motion, now: Instant) -> f32 {
        let Some(lit) = self.0 else {
            return 0.0;
        };
        let elapsed = now.saturating_duration_since(lit.at);
        if motion.is_reduced() {
            return if elapsed < lit.held { 1.0 } else { 0.0 };
        }
        let rise = motion.duration(Duration::CaretGlow);
        if elapsed < rise {
            let t = motion.progress(Duration::CaretGlow, Easing::Standard, elapsed);
            return lit.from + (1.0 - lit.from) * t;
        }
        let faded = elapsed.saturating_sub(rise + lit.held);
        1.0 - motion.progress(Duration::CaretFade, Easing::Standard, faded)
    }

    /// When it next looks different: at `now` while it moves, at the end of its hold, or never.
    pub(super) fn next(self, motion: Motion, now: Instant) -> Option<Instant> {
        let lit = self.0?;
        let elapsed = now.saturating_duration_since(lit.at);
        if motion.is_reduced() {
            return (elapsed < lit.held).then(|| lit.at + lit.held);
        }
        let rise = motion.duration(Duration::CaretGlow);
        let hold = rise + lit.held;
        if elapsed >= rise && elapsed < hold {
            return Some(lit.at + hold);
        }
        (elapsed < hold + motion.duration(Duration::CaretFade)).then_some(now)
    }
}
