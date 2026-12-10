use std::time::Duration as Elapsed;
use std::time::Instant;

use super::hum;
use crate::motion::Motion;
use crate::tokens::Duration;

#[test]
fn a_breath_rises_over_hum_and_falls_back_over_it() {
    let half = Elapsed::from_millis(u64::from(Duration::Hum.ms()));
    let start = Instant::now();
    let at = |elapsed| hum(Motion::default(), start + elapsed);

    assert!(at(Elapsed::ZERO) < 1e-3);
    assert!(at(half) > 0.999);
    assert!(at(half * 2) < 1e-3);
    assert!((at(half / 2) - at(half * 3 / 2)).abs() < 1e-3);
}
