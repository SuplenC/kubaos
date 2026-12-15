use std::fs;

use jiff::Zoned;
use kubaos_clock::reading::Style;
use serde_json::json;

use super::END;
use super::KIND;
use super::MAKE;
use super::PAUSE;
use super::PIN;
use super::Readings;
use super::THING_KIND;
use super::Things;
use crate::fake::FakeRunner;

fn now() -> Zoned {
    "2026-12-09T14:32:00[Europe/Warsaw]".parse().expect("zoned")
}

/// Readings over an empty settings folder and a time-keeping file no test writes to.
fn readings() -> (tempfile::TempDir, Readings) {
    let dir = tempfile::tempdir().expect("a temp dir");
    fs::write(dir.path().join("clock.toml"), "").expect("write the settings");
    let keeping = dir.path().join("time-keeping.json");
    let readings = Readings::new(Some(dir.path().to_path_buf()), Some(keeping));
    (dir, readings)
}

fn launched(runner: &FakeRunner) -> Vec<String> {
    runner
        .launched
        .borrow()
        .iter()
        .map(|(argv, _)| argv[4..].join(" "))
        .collect()
}

#[test]
fn a_query_that_starts_with_a_kind_is_read_in_the_top_row() {
    let (_dir, mut readings) = readings();

    let timer = readings.live("timer 10 min", &now()).expect("a timer");
    let alarm = readings.live("alarm 7:30", &now()).expect("an alarm");

    assert!(timer.answer);
    assert_eq!(timer.item.kind.name(), KIND);
    assert_eq!(timer.item.title, "Timer for 10 min");
    assert_eq!(timer.item.subtitle.as_deref(), Some("Rings at 14:42"));
    assert_eq!(timer.item.actions[0].title, "Start");
    assert_eq!(alarm.item.title, "Alarm at 7:30");
    assert_eq!(alarm.item.actions[0].title, "Set");
}

#[test]
fn other_queries_are_left_to_the_dates_and_the_search() {
    let (_dir, mut readings) = readings();

    assert!(readings.live("10 min", &now()).is_none());
    assert!(readings.live("timer", &now()).is_none());
    assert!(readings.live("timer lunch", &now()).is_none());
    assert!(readings.live("firefox", &now()).is_none());
}

#[test]
fn enter_on_a_reading_makes_it_through_kubaos_clock() {
    let (_dir, readings) = readings();
    let runner = FakeRunner::default();

    readings.run(MAKE, "timer 10 min", &runner).expect("made");

    assert_eq!(launched(&runner), ["make timer 10 min"]);
    assert!(readings.run("copy", "timer 10 min", &runner).is_err());
}

fn things() -> Things {
    let at = now().timestamp().as_millisecond();
    let state = json!({
        "things": [
            { "key": "timer:1", "kind": "timer", "name": "Pasta", "total": 600_000, "state": "running", "ends": at + 600_000 },
            { "key": "alarm:2", "kind": "alarm", "name": "", "at": 450, "days": [1, 2, 3, 4, 5], "repeat": "Weekdays", "day": "", "on": true, "next": at, "snoozed": null, "missed": null },
            { "key": "countdown:Vacation", "kind": "countdown", "name": "Vacation", "end": at, "date": "2027-01-30", "timed": false, "pinned": false },
            { "key": "stopwatch", "kind": "stopwatch", "running": false, "from": null, "elapsed": 0, "laps": [] }
        ]
    });
    Things::from_state(&state, &now(), Style::default())
}

#[test]
fn each_thing_is_an_item_with_the_actions_its_state_takes() {
    let items = things().items();

    let titles: Vec<&str> = items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Pasta", "Alarm at 7:30", "Vacation"],
        "a stopwatch never run is no Item"
    );
    assert!(items.iter().all(|item| item.kind.name() == THING_KIND));
    assert_eq!(items[0].subtitle.as_deref(), Some("Rings at 14:42"));
    let timer: Vec<&str> = items[0].actions.iter().map(|action| action.title.as_str()).collect();
    assert_eq!(timer, ["Pause", "Stop", "Remove"]);
    let alarm: Vec<&str> = items[1].actions.iter().map(|action| action.title.as_str()).collect();
    assert_eq!(alarm, ["Turn off", "Remove"]);
    let countdown: Vec<&str> = items[2].actions.iter().map(|action| action.title.as_str()).collect();
    assert_eq!(countdown, ["Pin to the bar", "Remove"]);
}

#[test]
fn a_things_action_runs_kubaos_clock_keep_on_its_key() {
    let things = things();
    let runner = FakeRunner::default();

    things.run("time:timer:1", PAUSE, &runner).expect("paused");
    things.run("time:timer:1", END, &runner).expect("stopped");
    things.run("time:countdown:Vacation", PIN, &runner).expect("pinned");

    assert_eq!(
        launched(&runner),
        ["keep pause timer:1", "keep end timer:1", "keep pin countdown:Vacation"]
    );
    assert!(things.run("time:timer:1", PIN, &runner).is_err(), "a timer has no pin");
    assert!(things.run("time:timer:9", PAUSE, &runner).is_err(), "no such timer");
}
