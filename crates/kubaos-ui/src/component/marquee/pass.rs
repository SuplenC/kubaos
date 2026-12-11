//! Where a marquee's words are along their pass.
//!
//! # Owns
//!
//! - [`Pass`]: the hold at the start, the scroll to the copy, over and over, and the glide back to
//!   a start when it is held.
//!
//! # Not here
//!
//! - How far a pass travels, and drawing the words: [`super`].

use std::time;
use std::time::Instant;

use crate::motion::Motion;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Space;

/// A pass under way, or held.
#[derive(Debug, Clone, Copy)]
pub(super) enum Pass {
    /// Passing since then, each pass from its hold.
    Runs { since: Instant },
    /// Held: gliding since then from one place to a start, and at rest there after.
    Held { from: f32, to: f32, since: Instant },
}

impl Pass {
    /// A pass whose first hold starts at `now`, or one held at its start.
    pub(super) fn new(held: bool, now: Instant) -> Self {
        if held {
            Pass::Held {
                from: 0.0,
                to: 0.0,
                since: now,
            }
        } else {
            Pass::Runs { since: now }
        }
    }

    /// Holds it or lets it go at `now`, its pass `travel` long: held, it glides to the nearer
    /// start, the words' or the copy's; let go, it starts again from its hold.
    pub(super) fn hold(&mut self, held: bool, travel: f32, motion: Motion, now: Instant) {
        match (held, *self) {
            (true, Pass::Runs { .. }) => {
                let from = self.offset(travel, motion, now);
                let to = if from > travel / 2.0 { travel } else { 0.0 };
                *self = Pass::Held { from, to, since: now };
            }
            (false, Pass::Held { .. }) => *self = Pass::Runs { since: now },
            _ => {}
        }
    }

    /// How far the words have scrolled at `now`, a pass `travel` long.
    pub(super) fn offset(self, travel: f32, motion: Motion, now: Instant) -> f32 {
        match self {
            Pass::Runs { since } => {
                let hold = motion.duration(Duration::MarqueeHold).as_secs_f32();
                let scroll = travel / speed(motion);
                let gone = now.saturating_duration_since(since).as_secs_f32() % (hold + scroll);
                (gone - hold).max(0.0) * speed(motion)
            }
            Pass::Held { from, to, since } => {
                let t = motion.progress(Duration::Medium, Easing::Standard, now.saturating_duration_since(since));
                // The copy at its start is the words at theirs.
                if t >= 1.0 { 0.0 } else { from + (to - from) * t }
            }
        }
    }

    /// When the words are next drawn elsewhere, as they move a device pixel, `pixel` logical ones,
    /// at a time; `None` once they rest.
    pub(super) fn next(self, pixel: f32, motion: Motion, now: Instant) -> Option<Instant> {
        match self {
            Pass::Runs { since } => {
                let first = since + motion.duration(Duration::MarqueeHold);
                let step = time::Duration::from_secs_f32(pixel / speed(motion));
                Some(if now < first { first } else { now + step })
            }
            Pass::Held { from, to, since } => {
                let glides = from.to_bits() != to.to_bits();
                let ends = since + motion.duration(Duration::Medium);
                (glides && now < ends).then_some(now)
            }
        }
    }
}

/// How far the words scroll a second, in logical pixels.
fn speed(motion: Motion) -> f32 {
    f32::from(Space::S32.px()) / motion.duration(Duration::MarqueePace).as_secs_f32()
}
