use super::Slot;
use super::changed;
use super::count;

fn shown(text: &str) -> Vec<char> {
    text.chars().collect()
}

fn rolled(was: &str, now: &str) -> Vec<Slot> {
    changed(&shown(was), &shown(now), |each| each == ':', false)
}

#[test]
fn a_count_is_its_plain_figures() {
    assert_eq!(count(0), "0");
    assert_eq!(count(1000), "1000");
}

#[test]
fn only_the_figures_that_change_roll() {
    let slots = rolled("109", "110");

    let rolls: Vec<bool> = slots.iter().map(|slot| slot.rolls).collect();
    assert_eq!(rolls, [false, true, true]);
    assert_eq!(slots[1].leaving, Some('0'));
    assert_eq!(slots[2].figure, Some('0'));
}

#[test]
fn a_figure_the_count_grows_rolls_in_from_nothing() {
    let slots = rolled("99", "100");

    assert_eq!(
        slots[0],
        Slot {
            figure: Some('1'),
            leaving: None,
            rolls: true
        }
    );
}

#[test]
fn a_figure_the_count_sheds_rolls_out_into_nothing() {
    let slots = rolled("100", "99");

    assert_eq!(
        slots[0],
        Slot {
            figure: None,
            leaving: Some('1'),
            rolls: true
        }
    );
}

#[test]
fn a_mark_never_rolls() {
    let slots = rolled("0:59", "1:00");

    let rolls: Vec<bool> = slots.iter().map(|slot| slot.rolls).collect();
    assert_eq!(rolls, [true, false, true, true]);
}

#[test]
fn a_clock_that_sheds_its_hour_keeps_no_room_for_its_colon() {
    let slots = rolled("1:00:00", "59:59");

    assert_eq!(slots.iter().filter_map(|slot| slot.figure).collect::<String>(), "59:59");
    assert!(slots.iter().all(|slot| slot.leaving != Some(':')));
}

#[test]
fn reduced_motion_changes_figures_in_place() {
    let slots = changed(&shown("10"), &shown("8"), |_| false, true);

    assert_eq!(slots, [Slot::still('8')]);
}
