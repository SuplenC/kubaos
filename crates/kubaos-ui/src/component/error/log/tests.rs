use iced::Vector;
use iced::keyboard::Modifiers;

use super::At;
use super::State;
use crate::motion::Tween;
use crate::tokens::Duration;
use crate::tokens::Easing;

/// A log 100 tall of five lines of 40, at its newest.
fn state() -> State {
    State {
        offset: Vector::new(0.0, 100.0),
        reach: Vector::new(0.0, 100.0),
        shown: 100.0,
        height: 200.0,
        follows: true,
        placed: true,
        first: 0,
        heights: vec![40.0; 5],
        selected: None,
        selecting: false,
        grip: None,
        lit: Tween::new(0.0, Duration::Micro, Easing::Standard),
        modifiers: Modifiers::empty(),
    }
}

#[test]
fn scrolled_up_it_stops_following_and_back_at_its_end_it_follows_again() {
    let mut state = state();

    state.scroll_to(60.0);
    assert!(!state.follows);

    state.scroll_to(500.0);
    assert!(state.follows);
    assert!((state.offset.y - 100.0).abs() < 1e-4);
}

#[test]
fn lines_that_leave_its_top_give_their_room_back_without_moving_what_is_read() {
    let mut state = state();
    state.scroll_to(90.0);

    state.drop_before(2);

    assert!((state.offset.y - 10.0).abs() < 1e-4);
}

#[test]
fn a_selection_moves_up_with_its_lines_and_starts_at_the_first_kept() {
    let mut state = state();
    state.selected = Some((At { line: 1, byte: 7 }, At { line: 4, byte: 3 }));

    state.drop_before(2);

    assert_eq!(state.selection(), Some((At::default(), At { line: 2, byte: 3 })));
}

#[test]
fn a_press_that_drags_nowhere_selects_nothing() {
    let mut state = state();
    let at = At { line: 1, byte: 7 };

    state.selected = Some((at, at));

    assert_eq!(state.selection(), None);
}
