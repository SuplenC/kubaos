use std::time::Duration;
use std::time::Instant;

use super::Clock;
use super::RingSize;
use super::ring;

const MINUTE: Duration = Duration::from_mins(1);

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_running_ring_empties_as_its_timer_runs_out() {
    let now = Instant::now();
    let timer = ring(RingSize::Lead, 0.5).of(MINUTE);

    let clock = Clock::new(&timer, now);

    assert!(near(clock.left(&timer, false, now + Duration::from_secs(15)), 0.25));
    assert!(near(clock.left(&timer, false, now + MINUTE), 0.0));
}

#[test]
fn reduced_motion_steps_the_ring_once_a_second() {
    let now = Instant::now();
    let timer = ring(RingSize::Lead, 1.0).of(MINUTE);

    let clock = Clock::new(&timer, now);

    let at = |ms| clock.left(&timer, true, now + Duration::from_millis(ms));
    assert!(near(at(900), 1.0));
    assert!(near(at(1100), 59.0 / 60.0));
}

#[test]
fn a_ring_paused_stays_where_it_had_run_to() {
    let now = Instant::now();
    let timer = ring(RingSize::Lead, 1.0).of(MINUTE);
    let mut clock = Clock::new(&timer, now);
    let halfway = now + MINUTE / 2;

    clock.take(&timer.paused(), false, halfway);

    let later = halfway + MINUTE;
    assert!(near(clock.left(&timer.paused(), false, later), 0.5));
    assert!(near(clock.lit.value(later), 0.0));
}

#[test]
fn a_ring_with_no_length_holds_still() {
    let now = Instant::now();
    let timer = ring(RingSize::Pill, 0.8);

    let clock = Clock::new(&timer, now);

    assert!(near(clock.left(&timer, false, now + MINUTE), 0.8));
}
