use std::time::Duration as Time;
use std::time::Instant;

use super::DEFAULT_STAY;
use super::RISE;
use super::Toasts;
use super::arriving;
use super::toast;
use crate::motion::Motion;
use crate::tokens::Duration;

const FRAME: Time = Time::from_millis(1);

fn said(motion: Motion, at: Instant) -> Toasts {
    let mut toasts = Toasts::default();
    toasts.say(toast("Copied."), motion, at);
    toasts
}

#[test]
fn a_toast_stays_once_it_has_arrived_then_goes() {
    let motion = Motion::default();
    let start = Instant::now();
    let over = start + motion.duration(Duration::Short) + DEFAULT_STAY;
    let mut toasts = said(motion, start);

    toasts.tick(motion, over);
    assert!(toasts.showing(), "it is leaving");
    toasts.tick(motion, over + motion.duration(Duration::Medium));
    assert!(!toasts.showing(), "it has left");
}

#[test]
fn the_pointer_holds_a_toast_and_its_stay_starts_again_once_it_leaves() {
    let motion = Motion::default();
    let start = Instant::now();
    let let_go = start + DEFAULT_STAY * 3;
    let mut toasts = said(motion, start);

    toasts.hold(true, start + FRAME);
    toasts.tick(motion, let_go);
    toasts.hold(false, let_go);
    toasts.tick(motion, let_go + DEFAULT_STAY.saturating_sub(FRAME));
    assert!(toasts.current.as_ref().is_some_and(|shown| shown.left.is_none()));

    toasts.tick(motion, let_go + DEFAULT_STAY);
    assert!(toasts.current.as_ref().is_some_and(|shown| shown.left.is_some()));
}

#[test]
fn another_takes_the_place_of_the_one_showing() {
    let motion = Motion::default();
    let start = Instant::now();
    let next = start + DEFAULT_STAY / 2;
    let mut toasts = said(motion, start);

    toasts.say(toast("Saved."), motion, next);
    assert_eq!(toasts.said(), Some("Saved."));
    assert!(toasts.replaced.is_some());

    toasts.tick(motion, next + motion.duration(Duration::Micro));
    assert!(toasts.replaced.is_none());
    assert_eq!(toasts.said(), Some("Saved."));
}

#[test]
fn a_toast_rises_as_it_arrives_unless_motion_is_reduced() {
    assert_eq!(arriving(Motion::default(), Time::ZERO), (0.0, RISE));
    assert_eq!(arriving(Motion::default().reduced(), Time::ZERO), (0.0, 0.0));
}
