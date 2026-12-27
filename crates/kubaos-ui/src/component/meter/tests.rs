use std::time;
use std::time::Instant;

use super::Hearing;
use super::Peak;
use crate::motion::Motion;

#[test]
fn a_peak_holds_then_falls_the_whole_bar_and_never_under_the_level() {
    let motion = Motion::default();
    let start = Instant::now();
    let after = |ms: u64| start + time::Duration::from_millis(ms);
    let mut peak = Peak::default();
    peak.hear(Hearing::Level(0.8), start, motion);

    assert!((peak.at(after(800), 0.1, motion) - 0.8).abs() < 1e-4);
    assert!((peak.at(after(1400), 0.1, motion) - 0.3).abs() < 1e-3);
    assert!((peak.at(after(9000), 0.1, motion) - 0.1).abs() < 1e-4);
}

#[test]
fn a_level_under_the_peak_leaves_it_and_one_as_high_holds_it_again() {
    let motion = Motion::default();
    let start = Instant::now();
    let after = |ms: u64| start + time::Duration::from_millis(ms);
    let mut peak = Peak::default();
    peak.hear(Hearing::Level(0.8), start, motion);

    peak.hear(Hearing::Level(0.2), after(700), motion);
    assert!((peak.at(after(1400), 0.0, motion) - 0.3).abs() < 1e-3);

    peak.hear(Hearing::Level(0.6), after(1400), motion);
    assert!((peak.at(after(2200), 0.0, motion) - 0.6).abs() < 1e-3);
}

#[test]
fn muted_it_starts_again_from_nothing() {
    let motion = Motion::default();
    let now = Instant::now();
    let mut peak = Peak::default();
    peak.hear(Hearing::Level(0.8), now, motion);

    peak.hear(Hearing::Muted, now, motion);

    assert!(peak.at(now, 0.0, motion) <= 0.0);
}
