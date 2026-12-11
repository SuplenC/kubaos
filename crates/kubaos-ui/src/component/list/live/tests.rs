#![expect(clippy::float_cmp, reason = "Whole logical pixels, exact in a float.")]

use std::time::Duration;
use std::time::Instant;

use super::Held;
use super::Item;
use super::Live;
use super::Stage;
use crate::motion::Motion;

const ROOM: f32 = 60.0;

fn rows(keys: &[&'static str]) -> Vec<(&'static str, Item)> {
    keys.iter().map(|key| (*key, Item::TwoLine)).collect()
}

fn keys(live: &Live<&'static str>) -> Vec<&'static str> {
    live.kept.iter().map(|kept| kept.key).collect()
}

fn later(now: Instant) -> Instant {
    now + Duration::from_secs(10)
}

#[test]
fn a_row_that_arrives_opens_its_room_and_settles() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b"]));

    live.update(rows(&["a", "new", "b"]), None, motion, now);

    assert_eq!(live.above(&"b", motion, now), ROOM);
    assert!(live.moving());
    live.settle(motion, later(now));
    assert_eq!(live.above(&"b", motion, later(now)), 2.0 * ROOM);
    assert!(!live.moving());
}

#[test]
fn a_row_that_leaves_keeps_its_place_until_it_has_gone() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b", "c"]));

    live.update(rows(&["a", "c"]), None, motion, now);

    assert_eq!(keys(&live), ["a", "b", "c"]);
    live.settle(motion, later(now));
    assert_eq!(keys(&live), ["a", "c"]);
}

#[test]
fn rows_that_change_places_glide_from_where_they_were() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b", "c"]));

    live.update(rows(&["a", "c", "b"]), None, motion, now);

    let from: Vec<f32> = live
        .kept
        .iter()
        .map(|kept| kept.glide.map_or(0.0, |glide| glide.from))
        .collect();
    assert_eq!(from, [0.0, ROOM, -ROOM]);
}

#[test]
fn nothing_glides_under_reduced_motion() {
    let (motion, now) = (Motion::default().reduced(), Instant::now());
    let mut live = Live::new(rows(&["a", "b"]));

    live.update(rows(&["b", "a"]), None, motion, now);

    assert!(!live.moving());
}

#[test]
fn a_row_found_again_as_it_leaves_comes_back() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b"]));
    live.update(rows(&["a"]), None, motion, now);

    live.update(rows(&["a", "b"]), None, motion, now);

    assert_eq!(keys(&live), ["a", "b"]);
    assert_eq!(live.kept[1].stage, Stage::Arriving(now));
}

#[test]
fn an_update_above_the_held_row_waits_where_the_list_cannot_scroll() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b"]));
    let held = Held {
        key: &"b",
        top: 0.0,
        shown: 320.0,
    };

    live.update(rows(&["a", "new", "b"]), Some(held), motion, now);

    assert!(live.waits());
    assert_eq!(keys(&live), ["a", "b"]);
    live.release(motion, now);
    assert!(!live.waits());
    assert_eq!(keys(&live), ["a", "new", "b"]);
}

#[test]
fn an_update_above_the_held_row_plays_where_the_list_can_follow() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b", "c", "d", "e"]));
    let held = Held {
        key: &"c",
        top: 60.0,
        shown: 200.0,
    };

    live.update(rows(&["a", "new", "b", "c", "d", "e"]), Some(held), motion, now);

    assert!(!live.waits());
}

#[test]
fn the_held_row_leaving_waits() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b"]));
    let held = Held {
        key: &"b",
        top: 0.0,
        shown: 100.0,
    };

    live.update(rows(&["a"]), Some(held), motion, now);

    assert!(live.waits());
}

#[test]
fn the_keyboard_goes_to_the_nearest_row_after_one_that_leaves() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b", "c"]));

    live.update(rows(&["a", "c"]), None, motion, now);

    assert_eq!(live.heir(&"b"), Some(&"c"));
}

#[test]
fn the_keyboard_goes_to_the_last_row_where_none_is_after_the_one_that_leaves() {
    let (motion, now) = (Motion::default(), Instant::now());
    let mut live = Live::new(rows(&["a", "b", "c"]));

    live.update(rows(&["a", "b"]), None, motion, now);

    assert_eq!(live.heir(&"c"), Some(&"b"));
}
