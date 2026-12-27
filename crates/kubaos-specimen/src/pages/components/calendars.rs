//! The components page's "Calendars" section: the Calendar page's samples
//! (`design/mockups/src/pages/molecules/calendar.ts`), with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Calendars.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use std::sync::LazyLock;

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::calendar::Calendar;
use kubaos_ui::component::calendar::Day;
use kubaos_ui::component::calendar::Month;
use kubaos_ui::component::calendar::Shown;
use kubaos_ui::component::calendar::Stop;
use kubaos_ui::component::calendar::Week;
use kubaos_ui::component::calendar::calendar;
use kubaos_ui::component::calendar::day;
use kubaos_ui::component::calendar::month_of_year;
use kubaos_ui::component::calendar::title;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Calendars",
    lede: Some(
        "A month as six weeks led by their week numbers, today filled, the picked day ringed and holidays dotted; the title opens the year. Then its week told by a line, and each of its controls in its states.",
    ),
    view,
};

/// Today and the picked day, as the shots' clock has them.
const TODAY: Date = (2026, 10, 27);
const PICKED: &str = "2026-10-30";
const HOLIDAY: &str = "2026-11-11";

/// Poland's public holidays around the months shown.
const HOLIDAYS: [(Date, &str); 7] = [
    ((2026, 11, 1), "All Saints' Day"),
    ((2026, 11, 11), "National Independence Day"),
    ((2026, 12, 24), "Christmas Eve"),
    ((2026, 12, 25), "Christmas Day"),
    ((2026, 12, 26), "Second Day of Christmas"),
    ((2027, 1, 1), "New Year's Day"),
    ((2027, 1, 6), "Epiphany"),
];

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Monday 27 July 2026, in ISO week 31, which the months shown are counted from; 2026 has 53.
const START: Date = (2026, 7, 27);
const START_WEEK: usize = 31;
const LAST_WEEK: usize = 53;

/// A year, its month from 1 and its day.
type Date = (i32, u8, u8);

fn next((year, month, day): Date) -> Date {
    let last = match month {
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    match (month, day) {
        (12, 31) => (year + 1, 1, 1),
        _ if day == last => (year, month + 1, 1),
        _ => (year, month, day + 1),
    }
}

/// `month` of `year`, its weeks from the `first` weekday, 0 Monday, with its `holidays`.
fn month(year: i32, month: u8, first: usize, holidays: &[(Date, &str)]) -> Month {
    let days: Vec<Date> = std::iter::successors(Some(START), |date| Some(next(*date)))
        .take_while(|date| date.0 < year || *date < (year, month + 2, 1))
        .collect();
    let opens = days
        .iter()
        .position(|date| *date == (year, month, 1))
        .expect("the months shown come after the start");
    let begins = opens - (opens + 7 - first) % 7;
    let laid = |index: usize| {
        let date = days[index];
        Day {
            date: format!("{}-{:02}-{:02}", date.0, date.1, date.2),
            day: date.2,
            in_month: date.1 == month,
            today: date == TODAY,
            weekend: index % 7 >= 5,
            holiday: holidays
                .iter()
                .find(|(holiday, _)| *holiday == date)
                .map(|(_, name)| (*name).to_owned()),
        }
    };
    let number = |starts: usize| {
        // An ISO week is its Thursday's.
        let thursday = starts + (10 - starts % 7) % 7;
        let week = START_WEEK + thursday / 7;
        u32::try_from(if week > LAST_WEEK { week - LAST_WEEK } else { week }).expect("a week's number")
    };
    Month {
        year,
        month,
        title: format!("{} {year}", MONTHS[usize::from(month) - 1]),
        weekdays: std::array::from_fn(|column| WEEKDAYS[(first + column) % 7].to_owned()),
        weeks: (0..6)
            .map(|week| {
                let starts = begins + week * 7;
                Week {
                    number: number(starts),
                    days: std::array::from_fn(|column| laid(starts + column)),
                }
            })
            .collect(),
    }
}

static OCTOBER: LazyLock<Month> = LazyLock::new(|| month(2026, 10, 0, &HOLIDAYS));
static SUNDAY_FIRST: LazyLock<Month> = LazyLock::new(|| month(2026, 10, 6, &HOLIDAYS));
static NO_HOLIDAYS: LazyLock<Month> = LazyLock::new(|| month(2026, 10, 0, &[]));
static AUGUST: LazyLock<Month> = LazyLock::new(|| month(2026, 8, 0, &HOLIDAYS));
static SEPTEMBER: LazyLock<Month> = LazyLock::new(|| month(2026, 9, 0, &HOLIDAYS));
static NOVEMBER: LazyLock<Month> = LazyLock::new(|| month(2026, 11, 0, &HOLIDAYS));
static FEBRUARY: LazyLock<Month> = LazyLock::new(|| month(2027, 2, 0, &HOLIDAYS));

/// `month`, every control of it taking the pointer.
fn usable(month: &Month) -> Calendar<'_, Message> {
    calendar(month)
        .on_pick(|_| Message::Sample)
        .on_move(|_| Message::Sample)
        .on_title(Message::Sample)
        .on_month(|_| Message::Sample)
}

/// The day the keyboard is on, lit.
fn keyed(month: &Month) -> Calendar<'_, Message> {
    usable(month).focused(Some(Stop::Days)).current(HOLIDAY)
}

/// October 2026's `day`, of the days its grid shows before November's.
fn in_october(day: usize) -> &'static Day {
    let index = day + 2;
    &OCTOBER.weeks[index / 7].days[index % 7]
}

/// `samples` under their `name`.
fn shelf<'a>(look: &Look, name: &'static str, samples: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    stack(look, Space::S8)
        .push(text(name, Type::Label, look.colors.on_surface_variant))
        .push(flow(look, Space::S48, samples))
        .into()
}

/// Every control of a calendar's, `shown` so, under its state's `name`.
fn controls<'a>(look: &Look, name: &'static str, shown: Shown) -> Element<'a, Message> {
    let each = |of: &Day, picked: bool| day(look, of, picked, shown, Some(Message::Sample));
    let month_cell = |name: &'static str, current: bool| {
        widget::container(month_of_year(look, name, current, shown, Some(Message::Sample)))
            .width(f32::from(Size::ButtonLeastLg.px()))
    };
    let title = |words: &str, open: bool| title(look, words, open, shown, Some(Message::Sample));
    let holiday = NOVEMBER
        .weeks
        .iter()
        .flat_map(|week| &week.days)
        .find(|day| day.date == HOLIDAY)
        .expect("November has its holiday");
    stack(look, Space::S8)
        .push(text(name, Type::Label, look.colors.on_surface_variant))
        .push(
            row(look, Space::S16)
                .center()
                .push(each(in_october(14), false))
                .push(each(in_october(17), false))
                .push(each(in_october(27), false))
                .push(each(in_october(30), true))
                .push(each(in_october(33), false))
                .push(month_cell("Mar", false))
                .push(month_cell("Oct", true))
                .push(title("October 2026", false))
                .push(title("2026", true))
                .push(each(holiday, false)),
        )
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let off = look.with_signs_off(true);
    let previewed = |preview| Shown {
        preview: Some(preview),
        ..Shown::default()
    };
    let lit = Shown {
        focused: true,
        ..Shown::default()
    };
    let shelves = [
        (
            "A month, and its year",
            vec![
                usable(&OCTOBER).selected(PICKED).view(look),
                usable(&OCTOBER).selected(PICKED).year(true).view(look),
                usable(&SUNDAY_FIRST).selected(PICKED).view(look),
            ],
        ),
        ("The keyboard on a holiday", vec![keyed(&NOVEMBER).view(look)]),
        (
            "Other months",
            vec![
                usable(&FEBRUARY).view(look),
                usable(&AUGUST).view(look),
                usable(&SEPTEMBER).view(look),
                usable(&NO_HOLIDAYS).selected(PICKED).view(look),
            ],
        ),
        (
            "Its week told by a line",
            vec![
                usable(&OCTOBER)
                    .selected(PICKED)
                    .unnumbered()
                    .week_line(None)
                    .view(look),
            ],
        ),
    ];
    stack(look, Space::S40)
        .extend(shelves.into_iter().map(|(name, samples)| shelf(look, name, samples)))
        .push(controls(look, "Resting", Shown::default()))
        .push(controls(look, "Hovered", previewed(Preview::Hovered)))
        .push(controls(look, "Pressed", previewed(Preview::Pressed)))
        .push(controls(look, "Lit", lit))
        .push(controls(&off, "Signs off", lit))
        .into()
}
