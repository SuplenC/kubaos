//! When the weather is read: at start when the last reading is old, then every
//! [`WATCHED_EVERY`] while someone can see it, every [`QUIET_EVERY`] while a power stop holds
//! background work back, never while the session is locked or asleep; at once when the places
//! change and when the network comes back. A fetch that fails tries again after a wait that
//! doubles, up to the pace's own, and says nothing: the card shows the reading's age.
//!
//! One fetch runs at a time. A change of places while one runs makes its answer stale: it is
//! dropped when it comes, and the new places are read at once.
//!
//! Every time is ms since the epoch, handed in, so the tests drive it with a clock of their own.
//!
//! # Owns
//!
//! - [`Pace`] and [`Schedule`]: when the next fetch is due, and what a finished one means.
//!
//! # Not here
//!
//! - The fetch itself and the loop that waits for it: [`crate::serve`].

/// The wait between reads while someone can see the weather: 30 minutes, in ms.
pub const WATCHED_EVERY: i64 = 30 * MINUTE;
/// The wait between reads while a power stop holds background work back: an hour, in ms, so the
/// reading still stays current.
pub const QUIET_EVERY: i64 = 60 * MINUTE;
/// The first wait after a failed fetch, in ms; each failure after it doubles it.
pub const FIRST_RETRY: i64 = MINUTE;
/// A reading this young is kept when the network comes back: 5 minutes, in ms.
pub const FRESH: i64 = 5 * MINUTE;

const MINUTE: i64 = 60_000;

/// How often the shell wants the weather read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// The screens are on and the session open: someone can see it.
    Watched,
    /// As [`Pace::Watched`], with a power stop holding background work back.
    Quiet,
    /// Locked, asleep or with the screens off: nothing is read.
    Paused,
}

impl Pace {
    /// The pace the shell names `name`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "watched" => Some(Pace::Watched),
            "quiet" => Some(Pace::Quiet),
            "paused" => Some(Pace::Paused),
            _ => None,
        }
    }

    /// The wait between reads at this pace; none while paused.
    pub fn every(self) -> Option<i64> {
        match self {
            Pace::Watched => Some(WATCHED_EVERY),
            Pace::Quiet => Some(QUIET_EVERY),
            Pace::Paused => None,
        }
    }
}

/// When the weather is next read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    pace: Pace,
    /// When the last reading was read.
    read_at: Option<i64>,
    /// The fetches that failed since the last that didn't.
    failures: u32,
    /// When the last fetch ended in a failure.
    failed_at: Option<i64>,
    /// The places' generation: each change of places makes a new one.
    generation: u64,
    /// The generation the running fetch was started for.
    running: Option<u64>,
    /// Whether a fetch is wanted at once, whatever the last reading's age.
    now: bool,
}

impl Schedule {
    /// The schedule at its start, with the last reading read at `read_at`; the shell sets the
    /// pace, so it starts paused.
    pub fn new(read_at: Option<i64>) -> Self {
        Schedule {
            pace: Pace::Paused,
            read_at,
            failures: 0,
            failed_at: None,
            generation: 0,
            running: None,
            now: false,
        }
    }

    pub fn pace(&self) -> Pace {
        self.pace
    }

    pub fn set_pace(&mut self, pace: Pace) {
        self.pace = pace;
    }

    /// Whether the last fetch failed.
    pub fn failing(&self) -> bool {
        self.failures > 0
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether a fetch is running.
    pub fn running(&self) -> bool {
        self.running.is_some()
    }

    /// The places changed: a new generation, read at once, and a running fetch's answer is stale.
    pub fn places_changed(&mut self) {
        self.generation += 1;
        self.now = true;
        self.failures = 0;
        self.failed_at = None;
    }

    /// The network came back: what failed is forgotten, and a reading older than [`FRESH`] at `at`
    /// is read again at once.
    pub fn online(&mut self, at: i64) {
        self.failures = 0;
        self.failed_at = None;
        if self.read_at.is_none_or(|read_at| at - read_at >= FRESH || read_at > at) {
            self.now = true;
        }
    }

    /// When the next fetch is due, none while paused or one runs. `at` or earlier means now.
    pub fn due(&self, at: i64) -> Option<i64> {
        let every = self.pace.every()?;
        if self.running.is_some() {
            return None;
        }
        if self.now {
            return Some(at);
        }
        if let Some(failed_at) = self.failed_at {
            let wait = FIRST_RETRY
                .saturating_mul(1 << self.failures.saturating_sub(1).min(16))
                .min(every);
            return Some(failed_at + wait);
        }
        // A reading from the future was taken while the machine's clock was wrong; waiting out its
        // pace from there could take days, and its age reads current all the while.
        Some(
            self.read_at
                .filter(|&read_at| read_at <= at)
                .map_or(at, |read_at| read_at + every),
        )
    }

    /// A fetch at `at` read the places it could but not all: the rest is tried again as a failed
    /// fetch is, backing off from [`FIRST_RETRY`], while the reading stands.
    pub fn partly_failed(&mut self, at: i64) {
        self.failures = self.failures.saturating_add(1);
        self.failed_at = Some(at);
    }

    /// A fetch starts; its generation comes back, for [`Schedule::finished`].
    pub fn start(&mut self) -> u64 {
        self.running = Some(self.generation);
        self.now = false;
        self.generation
    }

    /// The fetch of `generation` ended at `at`, `ok` or not. Whether its answer is for the places
    /// as they are, to be kept: a stale one is dropped, and the places are read at once.
    pub fn finished(&mut self, generation: u64, ok: bool, at: i64) -> bool {
        self.running = None;
        if generation != self.generation {
            self.now = true;
            return false;
        }
        if ok {
            self.read_at = Some(at);
            self.failures = 0;
            self.failed_at = None;
        } else {
            self.failures = self.failures.saturating_add(1);
            self.failed_at = Some(at);
        }
        true
    }
}

#[cfg(test)]
mod tests;
