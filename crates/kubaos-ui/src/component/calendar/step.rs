//! Where the keys take the keyboard in a calendar: from a day by the day, the week and the month,
//! and from a month of the year by the month.

use super::Month;

/// What a key moves the keyboard's day by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// ← or h.
    LastDay,
    /// → or l.
    NextDay,
    /// ↑ or k.
    LastWeek,
    /// ↓ or j.
    NextWeek,
    /// Page Up: the same day of the last month, held to that month's last.
    LastMonth,
    /// Page Down: the same day of the next month, held to that month's last.
    NextMonth,
    /// Home: the first day of the week.
    WeekStart,
    /// End: the last day of the week.
    WeekEnd,
}

impl Month {
    /// The date the keyboard reaches from `date` by `step`, which may lie in another month
    /// ([`Month::months_to`]); `date` itself where it is no date, or where the step is along a
    /// week the month doesn't show.
    pub fn reach(&self, date: &str, step: Step) -> String {
        let reached = Date::read(date).and_then(|from| match step {
            Step::LastDay => Some(from.days(-1).say()),
            Step::NextDay => Some(from.days(1).say()),
            Step::LastWeek => Some(from.days(-7).say()),
            Step::NextWeek => Some(from.days(7).say()),
            Step::LastMonth => Some(from.months(-1).say()),
            Step::NextMonth => Some(from.months(1).say()),
            Step::WeekStart => self.week_of(date).map(|days| days[0].date.clone()),
            Step::WeekEnd => self.week_of(date).map(|days| days[6].date.clone()),
        });
        reached.unwrap_or_else(|| date.to_owned())
    }

    /// How many months after this one `date` lies, before it under 0: how far its owner moves the
    /// month shown as the keyboard crosses out of it.
    pub fn months_to(&self, date: &str) -> i32 {
        Date::read(date).map_or(0, |date| date.index() - Date::first(self).index())
    }

    fn week_of(&self, date: &str) -> Option<&[super::Day; 7]> {
        self.weeks
            .iter()
            .map(|week| &week.days)
            .find(|days| days.iter().any(|day| day.date == date))
    }
}

/// The month of the year, 1 to 12, `by` months from `month`, held to the year's ends: ← and →
/// move by one, ↑ and ↓ by a row of three.
pub fn month_beside(month: u8, by: i8) -> u8 {
    month.saturating_add_signed(by).clamp(1, 12)
}

/// A date of the Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Date {
    year: i32,
    /// 0 to 11.
    month: i32,
    day: i32,
}

impl Date {
    /// `2026-10-27`, read.
    fn read(date: &str) -> Option<Date> {
        let mut parts = date.splitn(3, '-').map(str::parse::<i32>);
        let (year, month, day) = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
        (1..=12).contains(&month).then_some(Date {
            year,
            month: month - 1,
            day,
        })
    }

    fn first(month: &Month) -> Date {
        Date {
            year: month.year,
            month: i32::from(month.month) - 1,
            day: 1,
        }
    }

    fn say(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month + 1, self.day)
    }

    /// Its month, counted from year 0's first.
    fn index(self) -> i32 {
        self.year * 12 + self.month
    }

    /// Its month's length.
    fn last(self) -> i32 {
        let leap = self.year % 4 == 0 && (self.year % 100 != 0 || self.year % 400 == 0);
        match self.month {
            1 if leap => 29,
            1 => 28,
            3 | 5 | 8 | 10 => 30,
            _ => 31,
        }
    }

    /// The date `by` days on, at most a month's.
    fn days(self, by: i32) -> Date {
        let day = self.day + by;
        if day < 1 {
            let before = Date { day: 1, ..self }.months(-1);
            Date {
                day: before.last() + day,
                ..before
            }
        } else if day > self.last() {
            Date {
                day: day - self.last(),
                ..Date { day: 1, ..self }.months(1)
            }
        } else {
            Date { day, ..self }
        }
    }

    /// The same day `by` months on, held to that month's last.
    fn months(self, by: i32) -> Date {
        let index = self.index() + by;
        let month = Date {
            year: index.div_euclid(12),
            month: index.rem_euclid(12),
            day: self.day,
        };
        Date {
            day: self.day.min(month.last()),
            ..month
        }
    }
}
