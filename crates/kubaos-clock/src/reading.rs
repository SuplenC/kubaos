//! What the time-keeping box makes from plain words: a date makes a countdown (`vacation 30 jan`),
//! a time an alarm (`7:30 weekdays`, `friday 17:00`), a length a timer (`pasta 10 min`), and
//! `stopwatch` the stopwatch. Whatever else is typed is the thing's name. The box's Note and the
//! Command menu say what was read in the same words.
//!
//! # Owns
//!
//! - Reading the words, and the words that say what they were read as.
//!
//! # Not here
//!
//! - The dates, times and spans themselves: [`crate::parse`]. Making the thing: [`crate::keeping`]
//!   and [`crate::serve`].

use jiff::SignedDuration;
use jiff::ToSpan;
use jiff::Zoned;
use jiff::civil::Date;
use jiff::civil::Time;
use jiff::civil::Weekday;

use crate::holidays::Holidays;
use crate::parse;
use crate::parse::Ctx;
use crate::parse::Lean;
use crate::settings::DateOrder;
use crate::settings::TimeFormat;
use crate::words;
use crate::zones::Zones;

/// The longest timer the box makes.
pub const MOST_TIMER: SignedDuration = SignedDuration::from_hours(24);

/// The phrases the box reads, as its Note and the empty sheet offer them.
pub const EXAMPLES: [&str; 4] = ["10 min", "7:30 weekdays", "vacation 30 jan", "stopwatch"];

/// The weekdays an alarm repeats on, Sunday 0 to Saturday 6, each once and in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Days(Vec<u8>);

impl Days {
    /// Monday to Friday.
    #[must_use]
    pub fn weekdays() -> Self {
        Days(vec![1, 2, 3, 4, 5])
    }

    /// `days`, Sunday 0, sorted and each once; `None` for none or a number past Saturday.
    #[must_use]
    pub fn new(days: &[u8]) -> Option<Self> {
        let mut days = days.to_vec();
        days.sort_unstable();
        days.dedup();
        (!days.is_empty() && days.iter().all(|&day| day < 7)).then_some(Days(days))
    }

    /// The days, Sunday 0.
    #[must_use]
    pub fn numbers(&self) -> &[u8] {
        &self.0
    }

    /// Whether it repeats on `weekday`.
    #[must_use]
    pub fn has(&self, weekday: Weekday) -> bool {
        self.0.contains(&(weekday.to_sunday_zero_offset() as u8))
    }

    /// The repeat in words: Weekdays, Weekends, Every day, or the days' names, `Mondays, Fridays`.
    #[must_use]
    pub fn words(&self) -> String {
        match self.0.as_slice() {
            [1, 2, 3, 4, 5] => "Weekdays".to_owned(),
            [0, 6] => "Weekends".to_owned(),
            [0, 1, 2, 3, 4, 5, 6] => "Every day".to_owned(),
            days => days
                .iter()
                .map(|&day| format!("{}s", words::weekday_name(weekday_of(day))))
                .collect::<Vec<_>>()
                .join(", "),
        }
    }
}

/// The weekday of `day`, Sunday 0.
pub(crate) fn weekday_of(day: u8) -> Weekday {
    Weekday::from_sunday_zero_offset(i8::try_from(day % 7).unwrap_or_default()).unwrap_or(Weekday::Sunday)
}

/// When an alarm rings: once, on a day, or on the weekdays it repeats on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repeat {
    Once(Date),
    Days(Days),
}

/// What the words make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// A timer `length` long, named if a name was typed.
    Timer {
        name: Option<String>,
        length: SignedDuration,
    },
    /// An alarm at `at`, named if a name was typed.
    Alarm {
        name: Option<String>,
        at: Time,
        repeat: Repeat,
    },
    /// A countdown to `date`, or to `at` on it.
    Countdown {
        name: String,
        date: Date,
        at: Option<Time>,
    },
    Stopwatch,
}

/// What `typed` makes as of `now`, or `None` where it reads as nothing to make. A leading
/// `timer`, `alarm` or `countdown` is the menu's word for the Item, not part of the name.
pub fn read(typed: &str, now: &Zoned, zones: &Zones) -> Option<Reading> {
    let typed = typed.replace(',', " ");
    let mut said: Vec<&str> = typed.split_whitespace().collect();
    if said
        .first()
        .is_some_and(|first| matches!(first.to_lowercase().as_str(), "timer" | "alarm" | "countdown"))
        && said.len() > 1
    {
        said.remove(0);
    }
    let lower: Vec<String> = said.iter().map(|word| word.to_lowercase()).collect();
    let lower: Vec<&str> = lower.iter().map(String::as_str).collect();
    match lower.as_slice() {
        [] => return None,
        ["stopwatch"] => return Some(Reading::Stopwatch),
        _ => {}
    }
    let holidays = Holidays::none();
    let ctx = Ctx {
        now,
        today: now.date(),
        holidays: &holidays,
        zones,
    };
    if let Some((date, from, used)) = find_date(&lower, &ctx) {
        let mut rest = Words::new(&said, &lower);
        rest.take(from, used);
        let at = rest.take_time();
        let end = at.map_or_else(
            || date.tomorrow().ok().map(|day| day.to_datetime(Time::midnight())),
            |at| Some(date.to_datetime(at)),
        );
        if end.is_none_or(|end| end <= now.datetime()) {
            return None;
        }
        let name = rest.name().unwrap_or_else(|| "Countdown".to_owned());
        return Some(Reading::Countdown { name, date, at });
    }
    let mut rest = Words::new(&said, &lower);
    if let Some(at) = rest.take_time() {
        let repeat = rest.take_days(now.date()).unwrap_or_else(|| {
            let today = now.date();
            let later = today.to_datetime(at) > now.datetime();
            Repeat::Once(if later {
                today
            } else {
                today.tomorrow().unwrap_or(today)
            })
        });
        return Some(Reading::Alarm {
            name: rest.name(),
            at,
            repeat,
        });
    }
    let (from, length) = (0..lower.len()).find_map(|from| {
        let (units, used) = parse::span(&lower[from..])?;
        (from + used == lower.len() && units.years == 0 && units.months == 0).then_some((from, units))
    })?;
    let seconds = ((length.weeks * 7 + length.days) * 24 + length.hours) * 3600 + length.minutes * 60 + length.seconds;
    let length = SignedDuration::from_secs(seconds);
    if length <= SignedDuration::ZERO || length > MOST_TIMER {
        return None;
    }
    let mut rest = Words::new(&said, &lower);
    rest.take(from, lower.len() - from);
    Some(Reading::Timer {
        name: rest.name(),
        length,
    })
}

/// A calendar date anywhere in `w`, and where it starts and how many words it takes: a day and a
/// month (`30 jan`, `jan 30`, `2027-01-30`, `30.01.2027`), or else a day named the same everywhere
/// (`christmas`). A weekday is an alarm's day, not a countdown's.
fn find_date(w: &[&str], ctx: &Ctx) -> Option<(Date, usize, usize)> {
    let today = ctx.today;
    let dated = (0..w.len()).find_map(|from| {
        let rest = &w[from..];
        [
            parse::iso(rest),
            parse::dotted(rest),
            parse::day_month(rest, today, Lean::Next),
            parse::month_day(rest, today, Lean::Next),
        ]
        .into_iter()
        .flatten()
        .max_by_key(|&(_, used)| used)
        .map(|(date, used)| (date, from, used))
    });
    dated.or_else(|| {
        (0..w.len())
            .find_map(|from| parse::named(&w[from..], today, Lean::Next, ctx).map(|(date, used)| (date, from, used)))
    })
}

/// The words typed, those not yet read as a date, a time or days kept for the name.
struct Words<'a> {
    said: &'a [&'a str],
    lower: &'a [&'a str],
    kept: Vec<bool>,
}

impl<'a> Words<'a> {
    fn new(said: &'a [&'a str], lower: &'a [&'a str]) -> Self {
        Words {
            said,
            lower,
            kept: vec![true; said.len()],
        }
    }

    fn take(&mut self, from: usize, used: usize) {
        for kept in self.kept.iter_mut().skip(from).take(used) {
            *kept = false;
        }
    }

    /// The words still kept, with their places.
    fn left(&self) -> Vec<(usize, &'a str)> {
        (0..self.lower.len())
            .filter(|&at| self.kept[at])
            .map(|at| (at, self.lower[at]))
            .collect()
    }

    /// A time of day among the kept words, taken with an `at` before it.
    fn take_time(&mut self) -> Option<Time> {
        let left = self.left();
        let words: Vec<&str> = left.iter().map(|&(_, word)| word).collect();
        let (from, time, used) = (0..words.len()).find_map(|from| {
            let (time, used) = parse::time(&words[from..])?;
            Some((from, time, used))
        })?;
        let first = if from > 0 && words[from - 1] == "at" {
            from - 1
        } else {
            from
        };
        for &(at, _) in &left[first..from + used] {
            self.kept[at] = false;
        }
        Some(time)
    }

    /// The day or the repeat among the kept words: weekdays, weekends, every day or daily, every
    /// friday or fridays, today, tomorrow, or a weekday's name for the next one.
    fn take_days(&mut self, today: Date) -> Option<Repeat> {
        let left = self.left();
        let words: Vec<&str> = left.iter().map(|&(_, word)| word).collect();
        for (from, &word) in words.iter().enumerate() {
            let next = words.get(from + 1).copied();
            let (repeat, used) = match word {
                "weekdays" | "weekday" => (Repeat::Days(Days::weekdays()), 1),
                "weekends" | "weekend" => (Repeat::Days(Days(vec![0, 6])), 1),
                "daily" | "everyday" => (Repeat::Days(Days(vec![0, 1, 2, 3, 4, 5, 6])), 1),
                "every" if next == Some("day") => (Repeat::Days(Days(vec![0, 1, 2, 3, 4, 5, 6])), 2),
                "every" if next.and_then(words::weekday).is_some() => {
                    let weekday = next.and_then(words::weekday)?;
                    (Repeat::Days(Days(vec![weekday.to_sunday_zero_offset() as u8])), 2)
                }
                "today" => (Repeat::Once(today), 1),
                "tomorrow" | "tmrw" | "tmr" => (Repeat::Once(today.tomorrow().ok()?), 1),
                _ => {
                    let plural = word.len() > 4 && word.ends_with('s');
                    let Some(weekday) = words::weekday(if plural { &word[..word.len() - 1] } else { word }) else {
                        continue;
                    };
                    if plural {
                        (Repeat::Days(Days(vec![weekday.to_sunday_zero_offset() as u8])), 1)
                    } else {
                        // That weekday next week when it is today's: a time later today is typed
                        // without a day.
                        (Repeat::Once(today.nth_weekday(1, weekday).ok()?), 1)
                    }
                }
            };
            for &(at, _) in &left[from..from + used] {
                self.kept[at] = false;
            }
            return Some(repeat);
        }
        None
    }

    /// The kept words as typed, as a name with its first letter upper-cased; `None` for none.
    fn name(&self) -> Option<String> {
        let name = (0..self.said.len())
            .filter(|&at| self.kept[at])
            .map(|at| self.said[at])
            .collect::<Vec<_>>()
            .join(" ");
        let mut letters = name.chars();
        let first = letters.next()?;
        Some(first.to_uppercase().chain(letters).collect())
    }
}

/// How the words write a time and a date: the clock settings' formats.
#[derive(Clone, Copy, Debug, Default)]
pub struct Style {
    pub time: Option<TimeFormat>,
    pub date: Option<DateOrder>,
}

impl Style {
    /// A time of day: `7:30`, or `7:30 AM` in the 12-hour form.
    #[must_use]
    pub fn time(&self, time: Time) -> String {
        match self.time {
            Some(TimeFormat::TwelveHour) => time.strftime("%-I:%M %p").to_string(),
            _ => time.strftime("%-H:%M").to_string(),
        }
    }

    /// A date as the rows write it: `Thu 10 Dec`, or `Thu Dec 10` with the month first.
    #[must_use]
    pub fn date(&self, date: Date) -> String {
        match self.date {
            Some(DateOrder::MonthDay) => date.strftime("%a %b %-d").to_string(),
            _ => date.strftime("%a %-d %b").to_string(),
        }
    }
}

/// A length as the box says it: `10 min`, `1 h 30 min`, `90 s` read as `1 min 30 s`.
#[must_use]
pub fn length_words(length: SignedDuration) -> String {
    let seconds = length.as_secs().max(0);
    let parts = [(seconds / 3600, "h"), (seconds % 3600 / 60, "min"), (seconds % 60, "s")];
    parts
        .iter()
        .filter(|&&(n, _)| n > 0)
        .map(|&(n, unit)| format!("{n} {unit}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A timer's name when none was typed: `10 min timer`.
#[must_use]
pub fn timer_name(length: SignedDuration) -> String {
    format!("{} timer", length_words(length))
}

/// "Try “10 min”, “7:30 weekdays”, “vacation 30 jan” or “stopwatch”".
#[must_use]
pub fn try_words() -> String {
    let [first, second, third, last] = EXAMPLES;
    format!("Try “{first}”, “{second}”, “{third}” or “{last}”")
}

impl Reading {
    /// What the box's Note says it read, and when it rings: `Timer “Pasta”, 10 min. Rings at
    /// 14:42`, `Alarm at 7:30, weekdays. First: Thu 10 Dec`.
    #[must_use]
    pub fn words(&self, now: &Zoned, style: Style) -> String {
        match self {
            Reading::Stopwatch => "Stopwatch. Enter starts it".to_owned(),
            Reading::Timer { name, length } => {
                let rings = now
                    .checked_add(*length)
                    .map_or_else(|_| String::new(), |at| style.time(at.time()));
                let said = length_words(*length);
                match name {
                    Some(name) => format!("Timer “{name}”, {said}. Rings at {rings}"),
                    None => format!("Timer, {said}. Rings at {rings}"),
                }
            }
            Reading::Alarm { name, at, repeat } => {
                let at_words = style.time(*at);
                let named = name.as_ref().map(|name| format!(" “{name}”")).unwrap_or_default();
                match repeat {
                    Repeat::Days(days) => {
                        let first = first_day(days, *at, now).map(|day| style.date(day)).unwrap_or_default();
                        format!(
                            "Alarm{named} at {at_words}, {}. First: {first}",
                            days.words().to_lowercase()
                        )
                    }
                    Repeat::Once(day) => {
                        let ahead = (*day - now.date()).get_days();
                        let when = match ahead {
                            0 => "today".to_owned(),
                            1 => format!("tomorrow, {}", style.date(*day)),
                            _ => style.date(*day),
                        };
                        format!("Alarm{named} at {at_words}, {when}")
                    }
                }
            }
            Reading::Countdown { name, date, .. } => {
                let days = (*date - now.date()).get_days();
                let count = words::count(i64::from(days), "day");
                format!("Countdown “{name}” to {}: {count}", style.date(*date))
            }
        }
    }

    /// The Command menu's answer: a title, the line under it and the words at the row's end, as
    /// `Timer for 10 min`, `Rings at 14:42`, `14:42`.
    #[must_use]
    pub fn answer(&self, now: &Zoned, style: Style) -> (String, String, String) {
        match self {
            Reading::Stopwatch => ("Stopwatch".to_owned(), "Start it".to_owned(), String::new()),
            Reading::Timer { length, .. } => {
                let rings = now
                    .checked_add(*length)
                    .map_or_else(|_| String::new(), |at| style.time(at.time()));
                (
                    format!("Timer for {}", length_words(*length)),
                    format!("Rings at {rings}"),
                    rings,
                )
            }
            Reading::Alarm { at, repeat, .. } => {
                let day = match repeat {
                    Repeat::Once(day) => Some(*day),
                    Repeat::Days(days) => first_day(days, *at, now),
                };
                let ahead = day.map(|day| (day - now.date()).get_days());
                let when = match (ahead, day) {
                    (Some(0), _) => "Today".to_owned(),
                    (Some(1), Some(day)) => format!("Tomorrow, {}", style.date(day)),
                    (_, Some(day)) => style.date(day),
                    _ => String::new(),
                };
                let when = match repeat {
                    Repeat::Days(days) => format!("{} · {when}", days.words()),
                    Repeat::Once(_) => when,
                };
                let end = day.map_or_else(String::new, |day| format!("{} {}", day.strftime("%a"), style.time(*at)));
                (format!("Alarm at {}", style.time(*at)), when, end)
            }
            Reading::Countdown { name, date, .. } => {
                let days = (*date - now.date()).get_days();
                (
                    format!("Countdown to {}", style.date(*date)),
                    name.clone(),
                    format!("{days} d"),
                )
            }
        }
    }
}

/// The first day an alarm repeating on `days` at `at` rings, from `now`.
pub(crate) fn first_day(days: &Days, at: Time, now: &Zoned) -> Option<Date> {
    (0..8).find_map(|ahead| {
        let day = now.date().checked_add(ahead.days()).ok()?;
        (days.has(day.weekday()) && day.to_datetime(at) > now.datetime()).then_some(day)
    })
}

#[cfg(test)]
mod tests;
