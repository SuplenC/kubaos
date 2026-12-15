use jiff::SignedDuration;
use jiff::Zoned;
use jiff::civil::Time;

use super::CountdownEnd;
use super::Keeping;
use super::LATE;
use super::MOST_LAPS;
use super::STOPWATCH;
use super::TimerState;
use crate::reading::Days;
use crate::reading::Reading;
use crate::reading::Repeat;

/// Wednesday 9 December 2026 at `time`, in Warsaw.
fn at(time: &str) -> Zoned {
    format!("2026-12-09T{time}[Europe/Warsaw]").parse().expect("zoned")
}

fn ms(zoned: &Zoned) -> i64 {
    zoned.timestamp().as_millisecond()
}

fn timer(keeping: &mut Keeping, minutes: i64, now: &Zoned) -> String {
    keeping.start_timer(None, SignedDuration::from_mins(minutes), now)
}

fn alarm(keeping: &mut Keeping, hour: i8, repeat: Repeat, now: &Zoned) -> String {
    let reading = Reading::Alarm {
        name: None,
        at: Time::constant(hour, 0, 0, 0),
        repeat,
    };
    keeping.make(&reading, now).expect("an alarm")
}

#[test]
fn a_timer_is_named_by_its_length_and_rings_at_its_end() {
    let mut keeping = Keeping::default();
    let key = timer(&mut keeping, 10, &at("14:32:00"));

    let early = keeping.tick(&at("14:41:59"), &[]);
    let due = keeping.tick(&at("14:42:00"), &[]);

    assert_eq!(keeping.timers[0].name, "10 min timer");
    assert!(early.is_empty());
    assert_eq!(due.len(), 1);
    assert!(!due[0].missed);
    assert_eq!(keeping.ringing.as_ref().map(|r| r.key.clone()), Some(key));
    assert_eq!(keeping.ringing.as_ref().map(|r| r.since), Some(ms(&at("14:42:00"))));
}

#[test]
fn a_ring_found_a_moment_late_rings_from_when_it_was_due() {
    let mut keeping = Keeping::default();
    timer(&mut keeping, 10, &at("14:32:00"));

    keeping.tick(&at("14:42:30"), &[]);

    assert_eq!(keeping.ringing.as_ref().map(|r| r.since), Some(ms(&at("14:42:00"))));
}

#[test]
fn a_timer_that_ended_while_the_machine_was_off_is_missed_and_never_rings() {
    let mut keeping = Keeping::default();
    timer(&mut keeping, 10, &at("14:32:00"));

    let due = keeping.tick(&at("16:00:00"), &[]);

    assert!(due[0].missed);
    assert_eq!(keeping.ringing, None);
    assert_eq!(
        keeping.timers[0].state,
        TimerState::Ended {
            rang: ms(&at("14:42:00")),
            missed: true
        }
    );
}

#[test]
fn a_timer_paused_keeps_what_is_left_and_runs_on_from_it() {
    let mut keeping = Keeping::default();
    let key = timer(&mut keeping, 10, &at("14:32:00"));

    keeping.pause(&key, &at("14:35:00")).expect("paused");
    let while_paused = keeping.tick(&at("15:00:00"), &[]);
    keeping.resume(&key, &at("15:00:00")).expect("resumed");

    assert!(while_paused.is_empty());
    assert_eq!(
        keeping.timers[0].state,
        TimerState::Running {
            ends: ms(&at("15:07:00"))
        }
    );
}

#[test]
fn several_timers_run_at_once_and_the_newest_ring_takes_over() {
    let mut keeping = Keeping::default();
    let first = timer(&mut keeping, 1, &at("14:32:00"));
    let second = timer(&mut keeping, 2, &at("14:32:00"));

    keeping.tick(&at("14:33:00"), &[]);
    let after_first = keeping.ringing.clone();
    keeping.tick(&at("14:34:00"), &[]);

    assert_eq!(after_first.map(|r| r.key), Some(first));
    assert_eq!(keeping.ringing.map(|r| r.key), Some(second));
}

#[test]
fn a_ringing_timer_takes_more_minutes_or_restarts() {
    let mut keeping = Keeping::default();
    let key = timer(&mut keeping, 10, &at("14:32:00"));
    keeping.tick(&at("14:42:00"), &[]);

    keeping.add(&key, 60_000, &at("14:42:10")).expect("added");

    assert_eq!(keeping.ringing, None);
    assert_eq!(
        keeping.timers[0].state,
        TimerState::Running {
            ends: ms(&at("14:43:10"))
        }
    );

    keeping.tick(&at("14:43:10"), &[]);
    keeping.restart(&key, &at("14:43:20")).expect("restarted");

    assert_eq!(
        keeping.timers[0].state,
        TimerState::Running {
            ends: ms(&at("14:53:20"))
        }
    );
}

#[test]
fn a_one_off_alarm_rings_and_turns_off_after_stop() {
    let mut keeping = Keeping::default();
    let today = at("14:32:00").date();
    alarm(&mut keeping, 16, Repeat::Once(today), &at("14:32:00"));

    keeping.tick(&at("16:00:00"), &[]);
    let rang_and_on = keeping.alarms[0].on;
    keeping.stop();

    assert!(rang_and_on);
    assert_eq!(keeping.ringing, None);
    assert!(!keeping.alarms[0].on);
    assert_eq!(keeping.alarms[0].next, None);
}

#[test]
fn a_repeating_alarm_rings_again_on_its_next_day() {
    let mut keeping = Keeping::default();
    alarm(&mut keeping, 16, Repeat::Days(Days::weekdays()), &at("14:32:00"));

    keeping.tick(&at("16:00:00"), &[]);
    keeping.stop();

    let next: Zoned = "2026-12-10T16:00:00[Europe/Warsaw]".parse().expect("zoned");
    assert!(keeping.alarms[0].on);
    assert_eq!(keeping.alarms[0].next, Some(ms(&next)));
}

#[test]
fn snooze_rings_the_alarm_again_after_its_minutes() {
    let mut keeping = Keeping::default();
    let today = at("14:32:00").date();
    let key = alarm(&mut keeping, 16, Repeat::Once(today), &at("14:32:00"));
    keeping.tick(&at("16:00:00"), &[]);

    keeping.snooze(10, &at("16:00:40"));
    let quiet = keeping.tick(&at("16:10:00"), &[]);
    keeping.tick(&at("16:10:40"), &[]);

    assert!(quiet.is_empty());
    assert_eq!(keeping.ringing.map(|r| r.key), Some(key));
    assert_eq!(keeping.alarms[0].snoozed, None);
}

#[test]
fn an_alarm_missed_while_off_says_so_and_a_one_off_turns_off() {
    let mut keeping = Keeping::default();
    let today = at("14:32:00").date();
    alarm(&mut keeping, 16, Repeat::Once(today), &at("14:32:00"));

    let due = keeping.tick(&at("18:00:00"), &[]);

    assert!(due[0].missed);
    assert_eq!(keeping.ringing, None);
    assert!(!keeping.alarms[0].on);
    assert_eq!(keeping.alarms[0].missed, Some(ms(&at("16:00:00"))));
}

#[test]
fn an_alarm_switched_on_again_rings_the_next_time_its_time_comes() {
    let mut keeping = Keeping::default();
    let today = at("14:32:00").date();
    let key = alarm(&mut keeping, 9, Repeat::Once(today), &at("08:00:00"));
    keeping.tick(&at("09:00:00"), &[]);
    keeping.stop();

    keeping.switch(&key, true, &at("14:32:00")).expect("switched");

    let next: Zoned = "2026-12-10T09:00:00[Europe/Warsaw]".parse().expect("zoned");
    assert_eq!(keeping.alarms[0].next, Some(ms(&next)));
}

#[test]
fn a_countdown_rings_once_at_zero() {
    let mut keeping = Keeping::default();
    let end = CountdownEnd {
        name: "Release".to_owned(),
        end: ms(&at("17:00:00")),
    };

    let first = keeping.tick(&at("17:00:01"), std::slice::from_ref(&end));
    keeping.stop();
    let again = keeping.tick(&at("17:00:30"), std::slice::from_ref(&end));

    assert_eq!(first.len(), 1);
    assert!(again.is_empty());
    assert_eq!(keeping.next_due(std::slice::from_ref(&end)), None);
}

#[test]
fn a_countdown_passed_long_ago_never_rings() {
    let mut keeping = Keeping::default();
    let end = CountdownEnd {
        name: "Launch party".to_owned(),
        end: ms(&at("10:00:00")),
    };

    let due = keeping.tick(&at("14:32:00"), &[end]);

    assert!(due[0].missed);
    assert_eq!(keeping.ringing, None);
}

#[test]
fn the_next_due_is_the_soonest_of_everything() {
    let mut keeping = Keeping::default();
    timer(&mut keeping, 30, &at("14:32:00"));
    timer(&mut keeping, 5, &at("14:32:00"));

    assert_eq!(keeping.next_due(&[]), Some(ms(&at("14:37:00"))));
}

#[test]
fn the_stopwatch_keeps_at_most_twenty_laps() {
    let mut keeping = Keeping::default();
    keeping.make(&Reading::Stopwatch, &at("14:00:00")).expect("started");

    for second in 1..=25 {
        keeping.lap(&at(&format!("14:00:{second:02}")));
    }
    keeping.pause(STOPWATCH, &at("14:01:00")).expect("paused");

    assert_eq!(keeping.stopwatch.laps.len(), MOST_LAPS);
    assert!(keeping.stopwatch.laps.iter().all(|&lap| lap == 1000));
    assert_eq!(keeping.stopwatch.elapsed, 60_000);
}

#[test]
fn the_things_survive_a_restart_in_their_file() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("time-keeping.json");
    let mut keeping = Keeping::default();
    timer(&mut keeping, 10, &at("14:32:00"));
    alarm(&mut keeping, 7, Repeat::Days(Days::weekdays()), &at("14:32:00"));

    keeping.save(&path).expect("saved");
    let read = Keeping::load(&path).expect("read");

    assert_eq!(read, keeping);
}

#[test]
fn no_file_is_nothing_kept() {
    let dir = tempfile::tempdir().expect("a folder");

    let read = Keeping::load(&dir.path().join("none.json")).expect("read");

    assert_eq!(read, Keeping::default());
}

#[test]
fn a_late_ring_is_held_to_its_grace() {
    let mut keeping = Keeping::default();
    timer(&mut keeping, 10, &at("14:32:00"));
    let ends = ms(&at("14:42:00"));

    let due = keeping.tick(&at("14:43:00"), &[]);

    assert_eq!(LATE, 60_000);
    assert!(!due[0].missed);
    assert_eq!(due[0].at, ends);
}
