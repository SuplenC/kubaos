use iced::Element;
use iced::Rectangle;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::Day;
use super::Month;
use super::Step;
use super::Week;
use super::calendar;
use super::month_beside;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;

fn settings() -> iced::Settings {
    iced::Settings {
        fonts: crate::text::FONTS.iter().map(|f| (*f).into()).collect(),
        default_font: crate::text::default_font(),
        ..iced::Settings::default()
    }
}

fn bounds(element: Element<'_, ()>) -> Rectangle {
    let probe = widget::container(element).id("probe");
    let mut ui = Simulator::with_size(settings(), Size::new(800.0, 800.0), probe);
    ui.find(selector::id("probe")).expect("probe").bounds()
}

/// Six weeks of 1s, all in the month; enough to lay a month out.
fn month() -> Month {
    let day = Day {
        date: "2026-10-01".to_owned(),
        day: 1,
        in_month: true,
        today: false,
        weekend: false,
        holiday: Some("A holiday".to_owned()),
    };
    Month {
        year: 2026,
        month: 10,
        title: "October 2026".to_owned(),
        weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(str::to_owned),
        weeks: (40..46)
            .map(|number| Week {
                number,
                days: std::array::from_fn(|_| day.clone()),
            })
            .collect(),
    }
}

#[test]
fn the_month_and_the_year_take_the_same_box_at_every_scale() {
    let month = month();
    let width = f32::from(SizeToken::ControlSm.px() + SizeToken::ControlMd.px() * 7);
    let height =
        f32::from(SizeToken::ControlSm.px() + Space::S8.px() + Space::S24.px() + SizeToken::ControlMd.px() * 6);
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);

        let days = bounds(calendar(&month).selected("2026-10-01").on_pick(|_| ()).view(&look));
        let year = bounds(calendar(&month).year(true).on_month(|_| ()).view(&look));

        assert!(
            (days.width - width).abs() < 1e-4 && (days.height - height).abs() < 1e-4,
            "{scale:?}: {days:?}"
        );
        assert_eq!(days, year, "{scale:?}");
    }
}

/// October 2026's grid, from Monday the 28th of September, each day with its date.
fn october() -> Month {
    let mut month = month();
    for (week, row) in (0..6_i32).zip(&mut month.weeks) {
        for (weekday, day) in (0..7_i32).zip(&mut row.days) {
            day.date = match week * 7 + weekday {
                index @ 0..=2 => format!("2026-09-{:02}", 28 + index),
                index @ 3..=33 => format!("2026-10-{:02}", index - 2),
                index => format!("2026-11-{:02}", index - 33),
            };
        }
    }
    month
}

#[test]
fn the_arrows_move_a_day_and_a_week_across_months_and_years() {
    let month = october();
    let reach = |date, step| month.reach(date, step);

    assert_eq!(reach("2026-10-15", Step::NextDay), "2026-10-16");
    assert_eq!(reach("2026-10-01", Step::LastDay), "2026-09-30");
    assert_eq!(reach("2026-10-27", Step::NextWeek), "2026-11-03");
    assert_eq!(reach("2026-01-03", Step::LastWeek), "2025-12-27");
    assert_eq!(reach("2028-02-28", Step::NextDay), "2028-02-29");
}

#[test]
fn a_month_away_is_held_to_its_last_day() {
    let month = october();

    assert_eq!(month.reach("2026-10-31", Step::NextMonth), "2026-11-30");
    assert_eq!(month.reach("2026-03-31", Step::LastMonth), "2026-02-28");
    assert_eq!(month.reach("2026-01-15", Step::LastMonth), "2025-12-15");
}

#[test]
fn home_and_end_reach_the_ends_of_the_week_shown() {
    let month = october();

    assert_eq!(month.reach("2026-10-15", Step::WeekStart), "2026-10-12");
    assert_eq!(month.reach("2026-10-31", Step::WeekEnd), "2026-11-01");
    assert_eq!(month.reach("2027-05-05", Step::WeekEnd), "2027-05-05");
}

#[test]
fn a_date_says_how_many_months_away_it_lies() {
    let month = october();

    assert_eq!(month.months_to("2026-10-31"), 0);
    assert_eq!(month.months_to("2027-01-01"), 3);
    assert_eq!(month.months_to("2025-12-31"), -10);
}

#[test]
fn a_month_of_the_year_is_held_to_its_ends() {
    assert_eq!(month_beside(5, 3), 8);
    assert_eq!(month_beside(2, -3), 1);
    assert_eq!(month_beside(11, 3), 12);
}
