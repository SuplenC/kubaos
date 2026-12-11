use std::time::Duration;
use std::time::Instant;

use super::pass::Pass;
use crate::motion::Motion;

/// A pass four seconds long at 32 a second.
const TRAVEL: f32 = 128.0;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.1
}

#[test]
fn a_pass_holds_at_its_start_then_scrolls_32_a_second() {
    let start = Instant::now();
    let pass = Pass::new(false, start);

    let at = |ms| pass.offset(TRAVEL, Motion::default(), start + Duration::from_millis(ms));

    assert!(near(at(2300), 0.0));
    assert!(near(at(3400), 32.0));
}

#[test]
fn a_pass_ends_where_the_words_began_and_holds_again() {
    let start = Instant::now();
    let pass = Pass::new(false, start);

    let at = |ms| pass.offset(TRAVEL, Motion::default(), start + Duration::from_millis(ms));

    assert!(near(at(6399), TRAVEL));
    assert!(near(at(6500), 0.0));
}

#[test]
fn held_past_halfway_it_glides_on_to_the_copys_start() {
    let start = Instant::now();
    let motion = Motion::default();
    let mut pass = Pass::new(false, start);
    let held = start + Duration::from_millis(5400);

    pass.hold(true, TRAVEL, motion, held);

    assert!(pass.offset(TRAVEL, motion, held + Duration::from_millis(100)) > 96.0);
    assert!(near(pass.offset(TRAVEL, motion, held + Duration::from_secs(2)), 0.0));
}

#[test]
fn let_go_it_starts_again_from_its_hold() {
    let start = Instant::now();
    let motion = Motion::default();
    let mut pass = Pass::new(true, start);
    let free = start + Duration::from_secs(10);

    pass.hold(false, TRAVEL, motion, free);

    assert!(near(pass.offset(TRAVEL, motion, free + Duration::from_secs(1)), 0.0));
    assert!(near(
        pass.offset(TRAVEL, motion, free + Duration::from_millis(3400)),
        32.0
    ));
}

#[test]
fn the_start_fades_as_far_as_the_words_have_moved_and_less_as_their_copy_lands() {
    let start = |offset| super::edges(offset, TRAVEL).0;

    assert!(near(start(0.0).strength, 0.0));
    assert!(near(start(6.0).over, 6.0));
    assert!(near(start(64.0).over, 16.0));
    assert!(near(start(TRAVEL - 4.0).over, 4.0));
    assert!(near(super::edges(0.0, TRAVEL).1.over, 16.0));
}
