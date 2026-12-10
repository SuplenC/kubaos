use std::time::Duration;
use std::time::Instant;

use super::Tab;
use super::next;
use super::previous;
use super::rail::Edges;
use super::rail::Travel;
use super::well::shares;
use crate::motion::Motion;
use crate::scale::Scale;

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

fn travel(at: Instant) -> Travel {
    Travel {
        from: Edges {
            left: 16.0,
            right: 84.0,
        },
        to: Edges {
            left: 116.0,
            right: 184.0,
        },
        at,
    }
}

#[test]
fn the_arrows_pick_round_from_either_end() {
    let choices = [Tab::new("Always"), Tab::new("On AC"), Tab::new("Never")];

    assert_eq!(next(&choices, Some(2)), Some(0));
    assert_eq!(previous(&choices, Some(0)), Some(2));
}

#[test]
fn the_arrows_pass_over_a_disabled_choice() {
    let choices = [
        Tab::new("Output"),
        Tab::new("Input").disabled(true),
        Tab::new("Options"),
    ];

    assert_eq!(next(&choices, Some(0)), Some(2));
    assert_eq!(previous(&choices, Some(2)), Some(0));
}

#[test]
fn the_arrows_pick_nothing_when_no_other_choice_can_be() {
    let choices = [Tab::new("Output"), Tab::new("Input").disabled(true)];

    assert_eq!(next(&choices, Some(0)), None);
    assert_eq!(previous(&choices, Some(0)), None);
    assert_eq!(next(&[], None), None);
}

#[test]
fn the_choices_share_the_well_to_its_own_end() {
    let spans = shares(350.0, 4, Scale::new(1.5));

    let last = spans[3];
    assert!((spans[0].x - 4.0).abs() < 1e-3);
    assert!((last.x + last.width - 346.0).abs() < 1e-3);
    assert!(spans.iter().all(|span| Scale::new(1.5).is_whole(span.x)));
}

#[test]
fn the_stretch_leads_with_the_edge_in_the_way_it_travels() {
    let at = Instant::now();
    let travel = travel(at);

    let edges = travel.edges(Motion::default(), at + ms(80));

    assert!((edges.left - travel.from.left).abs() < 1e-3);
    assert!(edges.right > travel.from.right);
}

#[test]
fn the_stretch_ends_under_the_new_choice_with_no_flash_left() {
    let at = Instant::now();
    let travel = travel(at);
    let after = at + ms(700);

    assert!(travel.moving(Motion::default(), at + ms(300)));
    assert!(!travel.moving(Motion::default(), after));
    assert_eq!(travel.edges(Motion::default(), after), travel.to);
    assert!(travel.flash(Motion::default(), after) < 1e-3);
}

#[test]
fn reduced_motion_puts_the_stretch_on_the_new_choice_at_once() {
    let at = Instant::now();
    let travel = travel(at);

    assert_eq!(travel.edges(Motion::default().reduced(), at), travel.to);
}
