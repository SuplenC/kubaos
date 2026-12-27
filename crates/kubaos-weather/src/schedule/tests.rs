use super::*;

const T: i64 = 1_800_000_000_000;
const DAY: i64 = 24 * 60 * MINUTE;

fn watched(read_at: Option<i64>) -> Schedule {
    let mut schedule = Schedule::new(read_at);
    schedule.set_pace(Pace::Watched);
    schedule
}

#[test]
fn at_start_an_old_reading_is_read_again_at_once_and_a_fresh_one_waits() {
    let old = watched(Some(T - 2 * WATCHED_EVERY));
    let fresh = watched(Some(T - 5 * MINUTE));
    let none = watched(None);

    assert!(old.due(T).expect("due") <= T);
    assert_eq!(fresh.due(T), Some(T + 25 * MINUTE));
    assert_eq!(none.due(T), Some(T));
}

#[test]
fn nothing_is_read_while_paused() {
    let schedule = Schedule::new(None);

    assert_eq!(schedule.due(T), None);
}

#[test]
fn a_quiet_pace_reads_half_as_often() {
    let mut schedule = watched(Some(T));

    schedule.set_pace(Pace::Quiet);

    assert_eq!(schedule.due(T), Some(T + QUIET_EVERY));
}

#[test]
fn a_failure_waits_longer_each_time_up_to_the_pace() {
    let mut schedule = watched(Some(T));
    let mut waits = Vec::new();
    let mut at = T;

    for _ in 0..7 {
        let generation = schedule.start();
        schedule.finished(generation, false, at);
        let due = schedule.due(at).expect("due");
        waits.push((due - at) / MINUTE);
        at = due;
    }

    assert_eq!(waits, [1, 2, 4, 8, 16, 30, 30]);
    assert!(schedule.failing());
}

#[test]
fn the_networks_return_reads_at_once_unless_the_reading_is_fresh() {
    let mut stale = watched(Some(T - 10 * MINUTE));
    let mut fresh = watched(Some(T - MINUTE));

    stale.online(T);
    fresh.online(T);

    assert_eq!(stale.due(T), Some(T));
    assert_eq!(fresh.due(T), Some(T - MINUTE + WATCHED_EVERY));
}

#[test]
fn one_fetch_runs_at_a_time() {
    let mut schedule = watched(None);

    schedule.start();

    assert_eq!(schedule.due(T), None);
}

#[test]
fn a_change_of_places_while_a_fetch_runs_drops_its_answer_and_reads_again() {
    let mut schedule = watched(Some(T - MINUTE));
    let generation = schedule.start();

    schedule.places_changed();
    let kept = schedule.finished(generation, true, T);

    assert!(!kept);
    assert_eq!(schedule.due(T), Some(T));
    let again = schedule.start();
    assert!(schedule.finished(again, true, T + 1));
}

#[test]
fn a_reading_from_the_future_is_read_again_at_once() {
    // Read while the machine's clock ran a day ahead, then set right.
    let mut schedule = watched(Some(T + DAY));

    assert_eq!(schedule.due(T), Some(T));
    schedule.online(T);
    assert_eq!(schedule.due(T), Some(T));
}

#[test]
fn a_fetch_that_read_some_places_tries_the_rest_on_the_retries_schedule() {
    let mut schedule = watched(None);
    let generation = schedule.start();

    assert!(schedule.finished(generation, true, T));
    schedule.partly_failed(T);

    assert!(schedule.failing());
    assert_eq!(schedule.due(T), Some(T + FIRST_RETRY));
}
