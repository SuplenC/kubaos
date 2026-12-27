use jiff::SignedDuration;
use jiff::Zoned;
use jiff::civil::Date;
use jiff::civil::Time;

use super::Days;
use super::Reading;
use super::Repeat;
use super::Style;
use super::read;
use super::try_words;
use crate::settings::DateOrder;
use crate::settings::TimeFormat;
use crate::zones::Zones;

/// The sketches' moment: Wednesday 9 December 2026, 14:32.
fn now() -> Zoned {
    "2026-12-09T14:32:00[Europe/Warsaw]".parse().expect("zoned")
}

fn reads(text: &str) -> Option<Reading> {
    read(text, &now(), &Zones::new())
}

fn said(text: &str) -> String {
    reads(text).expect("a reading").words(&now(), Style::default())
}

fn day(text: &str) -> Date {
    text.parse().expect("a date")
}

#[test]
fn a_length_makes_a_timer_named_by_the_words_before_it() {
    assert_eq!(
        reads("10 min"),
        Some(Reading::Timer {
            name: None,
            length: SignedDuration::from_mins(10)
        })
    );
    assert_eq!(
        reads("pasta 10 min"),
        Some(Reading::Timer {
            name: Some("Pasta".to_owned()),
            length: SignedDuration::from_mins(10)
        })
    );
    assert_eq!(
        reads("tea 1h 30m"),
        Some(Reading::Timer {
            name: Some("Tea".to_owned()),
            length: SignedDuration::from_mins(90)
        })
    );
}

#[test]
fn a_timer_is_no_longer_than_a_day() {
    assert_eq!(reads("25 h"), None);
    assert_eq!(reads("0 min"), None);
}

#[test]
fn a_time_makes_an_alarm_today_or_tomorrow_whichever_comes_first() {
    assert_eq!(
        reads("16:00"),
        Some(Reading::Alarm {
            name: None,
            at: Time::constant(16, 0, 0, 0),
            repeat: Repeat::Once(day("2026-12-09"))
        })
    );
    assert_eq!(
        reads("wake 7:30"),
        Some(Reading::Alarm {
            name: Some("Wake".to_owned()),
            at: Time::constant(7, 30, 0, 0),
            repeat: Repeat::Once(day("2026-12-10"))
        })
    );
}

#[test]
fn an_alarm_reads_its_repeat_or_its_day() {
    let repeat = |text: &str| match reads(text) {
        Some(Reading::Alarm { repeat, .. }) => repeat,
        other => panic!("{text:?} read as {other:?}"),
    };
    assert_eq!(repeat("7:30 weekdays"), Repeat::Days(Days::weekdays()));
    assert_eq!(repeat("8am weekends"), Repeat::Days(Days::new(&[0, 6]).expect("days")));
    assert_eq!(repeat("6:45 saturdays"), Repeat::Days(Days::new(&[6]).expect("days")));
    assert_eq!(
        repeat("every friday 9:00"),
        Repeat::Days(Days::new(&[5]).expect("days"))
    );
    assert_eq!(repeat("friday 17:00"), Repeat::Once(day("2026-12-11")));
    assert_eq!(repeat("wednesday 17:00"), Repeat::Once(day("2026-12-16")));
    assert_eq!(repeat("tomorrow 9am"), Repeat::Once(day("2026-12-10")));
}

#[test]
fn a_date_makes_a_countdown_named_by_the_other_words() {
    assert_eq!(
        reads("vacation 30 jan"),
        Some(Reading::Countdown {
            name: "Vacation".to_owned(),
            date: day("2027-01-30"),
            at: None
        })
    );
    assert_eq!(
        reads("release dec 11 17:00"),
        Some(Reading::Countdown {
            name: "Release".to_owned(),
            date: day("2026-12-11"),
            at: Some(Time::constant(17, 0, 0, 0))
        })
    );
    assert_eq!(
        reads("christmas"),
        Some(Reading::Countdown {
            name: "Countdown".to_owned(),
            date: day("2026-12-25"),
            at: None
        })
    );
}

#[test]
fn a_moment_already_past_makes_nothing() {
    assert_eq!(reads("lunch 9 dec 12:00"), None);
}

#[test]
fn the_menus_word_for_the_item_is_not_the_name() {
    assert_eq!(said("timer 10 min"), "Timer, 10 min. Rings at 14:42");
    assert_eq!(said("alarm 7:30"), "Alarm at 7:30, tomorrow, Thu 10 Dec");
}

#[test]
fn stopwatch_starts_the_stopwatch_and_other_words_make_nothing() {
    assert_eq!(reads("stopwatch"), Some(Reading::Stopwatch));
    assert_eq!(reads("lunch"), None);
    assert_eq!(reads(""), None);
}

#[test]
fn the_note_says_what_was_read_and_when_it_rings() {
    assert_eq!(said("pasta 10 min"), "Timer “Pasta”, 10 min. Rings at 14:42");
    assert_eq!(said("7:30 weekdays"), "Alarm at 7:30, weekdays. First: Thu 10 Dec");
    assert_eq!(said("friday 17:00"), "Alarm at 17:00, Fri 11 Dec");
    assert_eq!(said("16:00"), "Alarm at 16:00, today");
    assert_eq!(said("vacation 30 jan"), "Countdown “Vacation” to Sat 30 Jan: 52 days");
    assert_eq!(said("stopwatch"), "Stopwatch. Enter starts it");
    assert_eq!(
        try_words(),
        "Try “10 min”, “7:30 weekdays”, “vacation 30 jan” or “stopwatch”"
    );
}

#[test]
fn the_words_follow_the_clock_settings() {
    let style = Style {
        time: Some(TimeFormat::TwelveHour),
        date: Some(DateOrder::MonthDay),
    };
    let words = reads("7:30 weekdays").expect("an alarm").words(&now(), style);

    assert_eq!(words, "Alarm at 7:30 AM, weekdays. First: Thu Dec 10");
}

#[test]
fn the_menu_answers_with_a_title_a_line_and_its_end() {
    let answer = |text: &str| reads(text).expect("a reading").answer(&now(), Style::default());

    assert_eq!(
        answer("timer 10 min"),
        (
            "Timer for 10 min".to_owned(),
            "Rings at 14:42".to_owned(),
            "14:42".to_owned()
        )
    );
    assert_eq!(
        answer("alarm 7:30"),
        (
            "Alarm at 7:30".to_owned(),
            "Tomorrow, Thu 10 Dec".to_owned(),
            "Thu 7:30".to_owned()
        )
    );
}

#[test]
fn a_repeat_says_its_days() {
    assert_eq!(Days::weekdays().words(), "Weekdays");
    assert_eq!(Days::new(&[6, 0]).expect("days").words(), "Weekends");
    assert_eq!(Days::new(&[1, 5]).expect("days").words(), "Mondays, Fridays");
    assert_eq!(Days::new(&[]), None);
}
