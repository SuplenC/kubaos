use super::Direction;
use super::Mark;
use super::Track;
use super::Value;
use super::stick;

/// A regular slider 336 wide whose label starts at 280: the value's centre runs from 18 to 318.
fn track() -> Track {
    Track {
        width: 336.0,
        height: 36.0,
        stop: 6.0,
        anchor: 10.0,
        gap: 4.0,
        label: 280.0,
        knob: false,
    }
}

fn xs(marks: &[Mark]) -> Vec<f32> {
    marks.iter().map(|mark| mark.x).collect()
}

#[test]
fn the_value_is_the_centre_of_the_fills_round_end() {
    let t = track();

    assert!((t.centre(0.0) - 18.0).abs() < 1e-4);
    assert!((t.centre(0.5) - 168.0).abs() < 1e-4);
    assert!((t.centre(1.0) - 318.0).abs() < 1e-4);
}

#[test]
fn the_pointer_maps_to_that_centre() {
    let t = track();

    assert!((t.fraction_at(168.0) - 0.5).abs() < 1e-4);
    assert!(t.fraction_at(4.0).abs() < 1e-4);
    assert!((t.fraction_at(400.0) - 1.0).abs() < 1e-4);
}

#[test]
fn steps_show_on_both_sides_of_the_fill_in_each_sides_colour() {
    let t = track();

    let marks = t.marks(&[0.25, 0.75], 0.5, None);

    assert_eq!(
        marks,
        [
            Mark {
                x: 93.0,
                on_fill: true,
                anchor: false
            },
            Mark {
                x: 243.0,
                on_fill: false,
                anchor: false
            },
        ]
    );
}

#[test]
fn the_step_the_value_rests_on_is_the_anchor() {
    let t = track();

    let marks = t.marks(&[0.25, 0.5, 0.75], 0.5, Some(0.5));

    assert_eq!(marks.iter().filter(|mark| mark.anchor).count(), 1);
    assert!(marks.iter().any(|mark| mark.anchor && (mark.x - 168.0).abs() < 1e-4));
}

#[test]
fn no_mark_is_drawn_under_the_icon() {
    let t = track();

    let marks = t.marks(&[0.0, 0.25], 0.0, Some(0.0));

    assert_eq!(xs(&marks), [93.0]);
}

#[test]
fn no_mark_is_drawn_under_the_label() {
    let t = track();

    let marks = t.marks(&[0.25, 1.0], 1.0, Some(1.0));

    assert_eq!(xs(&marks), [93.0]);
}

#[test]
fn a_step_beside_the_label_shows_while_one_it_would_touch_hides() {
    let t = track();

    // 0.85 stands at 273: its dot ends at 276, clear of the label's 4 of room.
    assert_eq!(t.marks(&[0.85], 0.0, None).len(), 1);
    // 0.86 stands at 276: its dot would end at 279, inside the room.
    assert!(t.marks(&[0.86], 0.0, None).is_empty());
}

#[test]
fn a_step_the_moving_value_passes_over_hides_under_its_end() {
    let t = track();

    assert!(t.marks(&[0.5], 0.505, None).is_empty());
}

#[test]
fn a_step_the_fills_edge_crosses_hides_rather_than_take_one_sides_colour() {
    let t = track();

    // The value at 0.44 stands at 150: the fill ends at 168, across the step at 0.5.
    assert!(t.marks(&[0.5], 0.44, None).is_empty());
    // At 0.41 the fill ends at 159, clear of the step's dot from 165 to 171.
    assert_eq!(t.marks(&[0.5], 0.41, None).len(), 1);
}

fn stop(index: u16, count: u16) -> Value {
    Value::Stop { index, count }
}

#[test]
fn a_stepped_slider_settles_on_the_nearest_stop_when_released() {
    let power = stop(0, 5);

    assert_eq!(power.at(0.0), stop(0, 5));
    assert_eq!(power.at(0.12), stop(0, 5));
    assert_eq!(power.at(0.13), stop(1, 5));
    assert_eq!(power.at(0.6), stop(2, 5));
    assert_eq!(power.at(0.9), stop(4, 5));
}

#[test]
fn a_release_past_either_end_settles_on_that_end() {
    let power = stop(2, 5);

    assert_eq!(power.at(-0.4), stop(0, 5));
    assert_eq!(power.at(1.7), stop(4, 5));
}

#[test]
fn a_continuous_slider_takes_the_value_under_the_pointer_unsnapped() {
    assert_eq!(Value::Continuous(0.5).at(0.37), Value::Continuous(0.37));
    assert_eq!(Value::Continuous(0.5).at(1.2), Value::Continuous(1.0));
}

#[test]
fn the_icon_walks_the_stops_down_and_back_up_turning_at_each_end() {
    let mut at = (stop(2, 3), Direction::Down);
    let mut walked = Vec::new();

    for _ in 0..6 {
        at = at.0.turn(at.1);
        walked.push(at.0);
    }

    assert_eq!(
        walked,
        [stop(1, 3), stop(0, 3), stop(1, 3), stop(2, 3), stop(1, 3), stop(0, 3)]
    );
}

#[test]
fn the_icon_turns_around_at_the_top_whichever_way_it_was_going() {
    assert_eq!(stop(4, 5).turn(Direction::Up), (stop(3, 5), Direction::Down));
}

#[test]
fn the_icon_turns_around_at_the_bottom_whichever_way_it_was_going() {
    assert_eq!(stop(0, 5).turn(Direction::Down), (stop(1, 5), Direction::Up));
}

#[test]
fn the_icon_keeps_its_direction_between_the_ends() {
    assert_eq!(stop(2, 5).turn(Direction::Up), (stop(3, 5), Direction::Up));
    assert_eq!(stop(2, 5).turn(Direction::Down), (stop(1, 5), Direction::Down));
}

#[test]
fn the_icon_leaves_a_slider_without_stops_where_it_is() {
    assert_eq!(stop(0, 1).turn(Direction::Down), (stop(0, 1), Direction::Down));
    assert_eq!(
        Value::Continuous(0.4).turn(Direction::Up),
        (Value::Continuous(0.4), Direction::Up)
    );
}

#[test]
fn an_arrow_key_moves_a_stepped_slider_one_stop_and_stops_at_the_ends() {
    assert_eq!(stop(2, 5).step(true), stop(3, 5));
    assert_eq!(stop(2, 5).step(false), stop(1, 5));
    assert_eq!(stop(4, 5).step(true), stop(4, 5));
    assert_eq!(stop(0, 5).step(false), stop(0, 5));
}

#[test]
fn an_arrow_key_moves_a_continuous_slider_a_twentieth_within_its_range() {
    let Value::Continuous(up) = Value::Continuous(0.5).step(true) else {
        panic!("a continuous slider stays continuous");
    };
    assert!((up - 0.55).abs() < 1e-6);
    assert_eq!(Value::Continuous(0.98).step(true), Value::Continuous(1.0));
    assert_eq!(Value::Continuous(0.02).step(false), Value::Continuous(0.0));
}

#[test]
fn home_and_end_go_to_the_ends() {
    assert_eq!(stop(2, 5).end(false), stop(0, 5));
    assert_eq!(stop(2, 5).end(true), stop(4, 5));
    assert_eq!(Value::Continuous(0.3).end(true), Value::Continuous(1.0));
    assert_eq!(Value::Continuous(0.3).end(false), Value::Continuous(0.0));
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "`stick` gives back the point or the value itself, never a new float."
)]
fn a_drag_near_a_sticky_point_holds_on_it() {
    assert_eq!(stick(0.98, 1.0, 0.03), 1.0);
    assert_eq!(stick(1.025, 1.0, 0.03), 1.0);
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "`stick` gives back the point or the value itself, never a new float."
)]
fn a_drag_pulled_past_a_sticky_points_reach_leaves_it() {
    assert_eq!(stick(0.96, 1.0, 0.03), 0.96);
    assert_eq!(stick(1.04, 1.0, 0.03), 1.04);
}

#[test]
fn the_icons_first_press_steps_from_high_to_low() {
    assert_eq!(stop(4, 5).turn(Direction::default()), (stop(3, 5), Direction::Down));
    assert_eq!(stop(2, 5).turn(Direction::default()), (stop(1, 5), Direction::Down));
}

#[test]
fn a_knob_hides_the_step_it_stands_over_and_shows_its_own_mark_on_it_anywhere() {
    let t = Track { knob: true, ..track() };

    let passing = t.marks(&[0.5], 0.52, None);
    let clear = t.marks(&[0.5], 0.9, None);
    let resting = t.marks(&[0.0], 0.0, Some(0.0));

    assert!(passing.is_empty());
    assert_eq!(xs(&clear), [168.0]);
    assert!(!clear[0].on_fill);
    assert_eq!(xs(&resting), [18.0]);
}

#[test]
fn a_knob_is_the_fills_circle_less_the_gap_round_it() {
    assert!((track().knob_side() - 28.0).abs() < 1e-4);
}

#[test]
fn an_arrow_moves_a_value_by_the_nudge_it_is_given_and_a_stop_by_one() {
    let value = Value::Continuous(0.5).step_by(true, 0.025);
    let stop = Value::Stop { index: 1, count: 3 }.step_by(false, 0.025);

    assert_eq!(value, Value::Continuous(0.525));
    assert_eq!(stop, Value::Stop { index: 0, count: 3 });
}
