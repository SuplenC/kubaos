//! Calendars: a month as six weeks, each led by its ISO week number, or the year's twelve months.
//!
//! A day is a control as tall as a regular button, its disc a small one. Today is filled with the
//! accent, the picked day ringed with it, a holiday dotted, and the days of the months around
//! dimmed. The title between the arrows opens the year, which cross-fades with the month; a new
//! month slides in from the side it lies on.
//!
//! The days, the year's months and the title are controls in the state model
//! ([`crate::control`]): lit from the keyboard, their tube burns inside their edge; under the
//! pointer they are quiet. The days are one stop for Tab, as the year's months are.
//!
//! # Owns
//!
//! - [`calendar`], built up with [`Calendar`], and the month it shows: [`Month`], [`Week`],
//!   [`Day`].
//! - Where a key takes the keyboard from a day: [`Month::reach`] by a [`Step`].
//! - One [`day`], one [`month_of_year`] and the [`title`] alone, for the specimen's states.
//!
//! # Not here
//!
//! - Working the month out (week numbers, the first weekday, holidays): the app's, as
//!   `kubaos-clock` does for the shell. Moving the keyboard as a key is pressed: the app's too.
//! - The month's slide and the year's cross-fade: `calendar/turn.rs`.

use std::fmt;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::advanced::Renderer as _;
use iced::advanced::renderer;
use iced::alignment;
use iced::widget;

use self::turn::Slide;
use self::turn::Swap;
use crate::color;
use crate::component::button::ButtonSize;
use crate::component::button::Kind;
use crate::component::button::Preview;
use crate::component::button::icon_button;
use crate::component::hint::Held;
use crate::component::hint::Opens;
use crate::component::hint::placed_hint;
use crate::control::Face;
use crate::control::Fill;
use crate::control::Ink;
use crate::control::Moment;
use crate::control::control;
use crate::control::state_layer;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::icon::Icon;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::grid;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::centre;
use crate::snap::centre_x;
use crate::snap::whole;
use crate::text;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

mod step;
mod turn;

pub use self::step::Step;
pub use self::step::month_beside;

/// A day's cell: a regular control, so a day is as easy to hit as a button.
const CELL: Size = Size::ControlMd;
/// The disc inside a day's cell: a small control, a pill.
const DISC: Size = Size::ControlSm;
/// How far inside its cell a day's disc is.
const DISC_INSET: Space = Space::S4;
/// The week numbers' column: a small control wide.
const WEEK_COLUMN: Size = Size::ControlSm;
/// The weekday names' row.
const NAMES: Space = Space::S24;
/// A holiday's dot under its day's number.
const DOT: Space = Space::S4;

/// The months' names in the year view.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec",
];

/// A month as the calendar lays it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Month {
    pub year: i32,
    /// 1 to 12.
    pub month: u8,
    /// What the title reads: "October 2026".
    pub title: String,
    /// The weekdays' names, from the first weekday: "Mon", "Tue"…
    pub weekdays: [String; 7],
    /// Six weeks, so every month is as tall as every other.
    pub weeks: Vec<Week>,
}

/// One week of a [`Month`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Week {
    /// Its ISO week number.
    pub number: u32,
    pub days: [Day; 7],
}

impl Week {
    fn has_today(&self) -> bool {
        self.days.iter().any(|day| day.today)
    }
}

/// One day of a [`Week`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day {
    /// The day as the app names it to pick it: "2026-10-27".
    pub date: String,
    /// Its number in its month.
    pub day: u8,
    /// Whether it is in the month shown, rather than the one before or after.
    pub in_month: bool,
    pub today: bool,
    pub weekend: bool,
    /// The holiday's name, if it is one.
    pub holiday: Option<String>,
}

/// A stop of a calendar's for Tab, in the order it takes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// The arrow to the last month, or the last year.
    Back,
    Title,
    /// The arrow to the next month, or the next year.
    Forward,
    /// The days, or with the year open, its months.
    Days,
}

/// How a control of a calendar's is shown: whether the keyboard is on it and a key holds it, or a
/// state a sample pins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shown {
    /// Whether the keyboard is on it.
    pub focused: bool,
    /// Whether Enter or Space holds it down.
    pub pressed: bool,
    /// Shown hovered or pressed whatever the pointer does.
    pub preview: Option<Preview>,
}

/// The line under the month that tells a week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WeekLine {
    Absent,
    /// Tells today's week, the pointer over none.
    Today,
    /// Tells the week the pointer is over, by its number.
    Pointed(u32),
}

impl WeekLine {
    fn shown(self) -> bool {
        self != WeekLine::Absent
    }
}

/// A calendar showing `month`, built up then drawn with [`Calendar::view`].
pub struct Calendar<'a, M> {
    month: &'a Month,
    selected: Option<&'a str>,
    current: Option<&'a str>,
    current_month: Option<u8>,
    year: bool,
    numbered: bool,
    week_line: WeekLine,
    focused: Option<Stop>,
    pressed: bool,
    on_pick: Option<Box<dyn Fn(String) -> M + 'a>>,
    on_point: Option<Box<dyn Fn(String) -> M + 'a>>,
    on_week: Option<Box<dyn Fn(Option<u32>) -> M + 'a>>,
    on_move: Option<Box<dyn Fn(i32) -> M + 'a>>,
    on_title: Option<M>,
    on_month: Option<Box<dyn Fn(u8) -> M + 'a>>,
    on_point_month: Option<Box<dyn Fn(u8) -> M + 'a>>,
}

impl<M> fmt::Debug for Calendar<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Calendar")
            .field("month", &self.month.title)
            .field("selected", &self.selected)
            .field("current", &self.current)
            .field("year", &self.year)
            .field("focused", &self.focused)
            .finish_non_exhaustive()
    }
}

/// `month`'s days, none picked.
pub fn calendar<M>(month: &Month) -> Calendar<'_, M> {
    Calendar {
        month,
        selected: None,
        current: None,
        current_month: None,
        year: false,
        numbered: true,
        week_line: WeekLine::Absent,
        focused: None,
        pressed: false,
        on_pick: None,
        on_point: None,
        on_week: None,
        on_move: None,
        on_title: None,
        on_month: None,
        on_point_month: None,
    }
}

impl<'a, M: Clone + 'a> Calendar<'a, M> {
    /// The picked day, by its [`Day::date`]: ringed, unless it is today.
    #[must_use]
    pub fn selected(self, date: &'a str) -> Self {
        Calendar {
            selected: Some(date),
            ..self
        }
    }

    /// The day the keyboard is on, by its [`Day::date`], lit while the days have the keyboard
    /// ([`Calendar::focused`]): at first the picked one, else today.
    #[must_use]
    pub fn current(self, date: &'a str) -> Self {
        Calendar {
            current: Some(date),
            ..self
        }
    }

    /// The month of the year view the keyboard is on, 1 to 12, lit while the months have it.
    #[must_use]
    pub fn current_month(self, month: u8) -> Self {
        Calendar {
            current_month: Some(month),
            ..self
        }
    }

    /// The year's twelve months in place of the month's days.
    #[must_use]
    pub fn year(self, year: bool) -> Self {
        Calendar { year, ..self }
    }

    /// Without the week numbers' column, seven days wide.
    #[must_use]
    pub fn unnumbered(self) -> Self {
        Calendar {
            numbered: false,
            ..self
        }
    }

    /// The week told by a line under the month, today's on a soft band: the number of the week the
    /// pointer is over ([`Calendar::on_week`]), or today's when it is over none.
    #[must_use]
    pub fn week_line(self, pointed: Option<u32>) -> Self {
        Calendar {
            week_line: pointed.map_or(WeekLine::Today, WeekLine::Pointed),
            ..self
        }
    }

    /// Which of its stops the keyboard is on, if any.
    #[must_use]
    pub fn focused(self, stop: Option<Stop>) -> Self {
        Calendar { focused: stop, ..self }
    }

    /// Whether Enter or Space holds down what the keyboard is on.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Calendar { pressed, ..self }
    }

    /// What a press on a day sends, with its date.
    #[must_use]
    pub fn on_pick(self, on_pick: impl Fn(String) -> M + 'a) -> Self {
        Calendar {
            on_pick: Some(Box::new(on_pick)),
            ..self
        }
    }

    /// What the pointer moving onto a day sends, with its date: the keyboard goes there.
    #[must_use]
    pub fn on_point(self, on_point: impl Fn(String) -> M + 'a) -> Self {
        Calendar {
            on_point: Some(Box::new(on_point)),
            ..self
        }
    }

    /// What the pointer moving onto a week sends, with its number, and off them all, with none.
    #[must_use]
    pub fn on_week(self, on_week: impl Fn(Option<u32>) -> M + 'a) -> Self {
        Calendar {
            on_week: Some(Box::new(on_week)),
            ..self
        }
    }

    /// What the arrows and a sideways turn of the wheel send: how many months to move, a year at a
    /// time in the year view.
    #[must_use]
    pub fn on_move(self, on_move: impl Fn(i32) -> M + 'a) -> Self {
        Calendar {
            on_move: Some(Box::new(on_move)),
            ..self
        }
    }

    /// What a press on the title sends: the year opens, or closes.
    #[must_use]
    pub fn on_title(self, message: M) -> Self {
        Calendar {
            on_title: Some(message),
            ..self
        }
    }

    /// What a press on a month of the year view sends, with its number, 1 to 12.
    #[must_use]
    pub fn on_month(self, on_month: impl Fn(u8) -> M + 'a) -> Self {
        Calendar {
            on_month: Some(Box::new(on_month)),
            ..self
        }
    }

    /// What the pointer moving onto a month of the year view sends, with its number.
    #[must_use]
    pub fn on_point_month(self, on_point: impl Fn(u8) -> M + 'a) -> Self {
        Calendar {
            on_point_month: Some(Box::new(on_point)),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let numbers = if self.numbered { WEEK_COLUMN.px() } else { 0 };
        let width = f32::from(numbers + CELL.px() * 7);
        let variant = [
            if self.year { "year" } else { "" },
            if self.numbered { "" } else { "unnumbered" },
            if self.week_line.shown() { "week line" } else { "" },
        ];
        let header = self.header(look);
        let days = self.days(look);
        let months = centre(look.scale, self.months(look));
        let line = match self.week_line {
            WeekLine::Absent => None,
            WeekLine::Today => Some(week_words(look, self.todays_week())),
            WeekLine::Pointed(week) => Some(week_words(look, Some(week))),
        };
        let step = if self.year { 12 } else { 1 };
        let body = Swap::new(look, days, months, self.year)
            .height(f32::from(NAMES.px() + CELL.px() * 6))
            .on_turn(self.on_move.map(|on_move| move |notches: i32| on_move(notches * step)));
        let mut view = widget::column![header, body].spacing(f32::from(Space::S8.px()));
        if let Some(line) = line {
            view = view.push(line);
        }
        // The title's words are the owner's, so where it starts is too.
        let fixed = Fixed {
            holds: true,
            ..Fixed::BOTH
        };
        let view = widget::container(view).width(width);
        probe::component("Calendar", variant, fixed, view)
    }

    /// The number of the week today is in, where the month shows it.
    fn todays_week(&self) -> Option<u32> {
        let week = self.month.weeks.iter().find(|week| week.has_today())?;
        Some(week.number)
    }

    /// How the control at `stop` is shown.
    fn shown(&self, stop: Stop) -> Shown {
        let focused = self.focused == Some(stop);
        Shown {
            focused,
            pressed: focused && self.pressed,
            preview: None,
        }
    }

    /// The arrows at either end and the title between them, a small control tall.
    fn header(&self, look: &Look) -> Element<'a, M> {
        let (back, forward, step) = if self.year {
            ("Last year", "Next year", 12)
        } else {
            ("Last month", "Next month", 1)
        };
        let arrow = |glyph: Icon, label: &'static str, months: i32, stop: Stop| {
            let Shown { focused, pressed, .. } = self.shown(stop);
            icon_button(glyph, label)
                .kind(Kind::Text)
                .size(ButtonSize::Sm)
                .focused(focused)
                .pressed(pressed)
                .on_press_maybe(self.on_move.as_ref().map(|on_move| on_move(months)))
                .view(look)
        };
        let words = if self.year {
            self.month.year.to_string()
        } else {
            self.month.title.clone()
        };
        let title = title(look, words, self.year, self.shown(Stop::Title), self.on_title.clone());
        // The arrows are as wide as each other, so the middle between them is the calendar's.
        let middle = widget::container(centre_x(look.scale, title)).width(Length::Fill);
        row(look, Gap::NONE)
            .center()
            .push(arrow(Icon::ChevronLeft, back, -step, Stop::Back))
            .push(middle)
            .push(arrow(Icon::ChevronRight, forward, step, Stop::Forward))
            .into()
    }

    /// The weekdays' names, then the weeks, a row each.
    fn days(&self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let mut names = row(look, Gap::NONE);
        if self.numbered {
            names = names.push(cell(
                look,
                text::text("Wk", Type::Caption, c.on_surface_variant),
                WEEK_COLUMN,
                NAMES.px(),
            ));
        }
        for (column, name) in self.month.weekdays.iter().enumerate() {
            let weekend = self.month.weeks.first().is_some_and(|week| week.days[column].weekend);
            let ink = if weekend { c.tertiary } else { c.on_surface_variant };
            let short: String = name.chars().take(2).collect();
            names = names.push(cell(look, text::text(short, Type::Label, ink), CELL, NAMES.px()));
        }
        let weeks = stack(look, Gap::NONE).extend(self.month.weeks.iter().map(|week| self.week(look, week)));
        let at = self.month.year * 12 + i32::from(self.month.month);
        stack(look, Gap::NONE)
            .push(names)
            .push(Slide::new(look, weeks, at).names(f32::from(NAMES.px())))
            .into()
    }

    /// A week's number, then its days.
    fn week(&self, look: &Look, week: &Week) -> Element<'a, M> {
        let c = look.colors;
        let mut line = row(look, Gap::NONE);
        if self.numbered {
            line = line.push(cell(
                look,
                text::text(week.number.to_string(), Type::Caption, c.on_surface_variant),
                WEEK_COLUMN,
                CELL.px(),
            ));
        }
        let keyed = self.shown(Stop::Days);
        for each in &week.days {
            let on_it = self.current == Some(each.date.as_str());
            let shown = if on_it { keyed } else { Shown::default() };
            let picked = self.selected == Some(each.date.as_str());
            let on_pick = self.on_pick.as_ref().map(|on_pick| on_pick(each.date.clone()));
            let drawn = day(look, each, picked, shown, on_pick);
            line = line.push(match &self.on_point {
                Some(on_point) if !on_it => {
                    let message = on_point(each.date.clone());
                    widget::mouse_area(drawn).on_move(move |_| message.clone()).into()
                }
                _ => drawn,
            });
        }
        if !self.week_line.shown() {
            return line.into();
        }
        let band = week
            .has_today()
            .then(|| color::alpha(c.on_surface, Opacity::Hover.value()));
        let banded = widget::container(line).style(move |_theme| widget::container::Style {
            background: band.map(Background::Color),
            border: Border::default().rounded(radius(Radius::Full)),
            ..widget::container::Style::default()
        });
        match &self.on_week {
            Some(on_week) => widget::mouse_area(banded)
                .on_enter(on_week(Some(week.number)))
                .on_exit(on_week(None))
                .into(),
            None => banded.into(),
        }
    }

    /// The year's twelve months, three to a row, the one shown filled.
    fn months(&self, look: &Look) -> Element<'a, M> {
        let mut months = grid(look, 3, Space::S8);
        let keyed = self.shown(Stop::Days);
        for (index, name) in (1_u8..).zip(MONTHS) {
            let on_it = self.year && self.current_month == Some(index);
            let shown = if on_it { keyed } else { Shown::default() };
            let on_press = self.on_month.as_ref().map(|on_month| on_month(index));
            let drawn = month_of_year(look, name, index == self.month.month, shown, on_press);
            months = months.push(match &self.on_point_month {
                Some(on_point) if !on_it => {
                    let message = on_point(index);
                    widget::mouse_area(drawn).on_move(move |_| message.clone()).into()
                }
                _ => drawn,
            });
        }
        months.into()
    }
}

/// One day: its disc `space.s4` inside its cell, the number centred on it, and its holiday's name
/// in a hint under it while it is lit or under the pointer. `picked` rings it, unless it is today.
pub fn day<'a, M: Clone + 'a>(
    look: &Look,
    day: &Day,
    picked: bool,
    shown: Shown,
    on_press: Option<M>,
) -> Element<'a, M> {
    let c = look.colors;
    let dim = if day.in_month {
        1.0
    } else {
        Opacity::DisabledContent.value()
    };
    let (ink, style) = if day.today {
        (c.on_primary, Type::BodyStrong)
    } else if day.holiday.is_some() {
        (c.tertiary, Type::Body)
    } else if day.weekend {
        (c.on_surface_variant, Type::Body)
    } else {
        (c.on_surface, Type::Body)
    };
    let number = centred(look, text::text(day.day.to_string(), style, color::alpha(ink, dim)));
    let mut layers = vec![Element::from(number)];
    if day.holiday.is_some() {
        layers.push(dot(look, color::alpha(if day.today { ink } else { c.tertiary }, dim)));
    }
    let side = f32::from(DISC.px());
    let disc = widget::container(widget::Stack::with_children(layers))
        .width(side)
        .height(side);
    let lit = shown.focused && on_press.is_some();
    let ringed = focus_ring(look, disc, Radius::Full, lit, Tone::Accent)
        .filled(day.today)
        .pressed(shown.pressed)
        .hot();
    let padded = widget::container(ringed)
        .padding(Inset::all(DISC_INSET).padding())
        .width(f32::from(CELL.px()))
        .height(f32::from(CELL.px()));
    let face = Disc {
        look: *look,
        today: day.today,
    };
    let pressable = control(look, padded, Radius::Full, Ink::steady(ink))
        .face(face)
        .checked(picked && !day.today)
        .focused(shown.focused)
        .key_pressed(shown.pressed)
        .pin(shown.preview.map(Preview::pin))
        .on_press_maybe(on_press);
    match &day.holiday {
        Some(name) => placed_hint(look, pressable, name.clone(), lit, Held::Centred, Opens::Below),
        None => pressable.into(),
    }
}

/// A holiday's dot, its own height above its disc's foot.
fn dot<'a, M: 'a>(look: &Look, ink: Color) -> Element<'a, M> {
    let side = f32::from(DOT.px());
    let dot = widget::container(widget::Space::new())
        .width(side)
        .height(side)
        .style(move |_theme| widget::container::Style {
            background: Some(Background::Color(ink)),
            border: Border::default().rounded(radius(Radius::Full)),
            ..widget::container::Style::default()
        });
    widget::container(centre_x(look.scale, dot))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(alignment::Vertical::Bottom)
        .padding(Inset::NONE.bottom(DOT).padding())
        .into()
}

/// A day's disc, inside its cell: today's fill, or the state layer, ringed as far as it is picked.
struct Disc {
    look: Look,
    today: bool,
}

impl Face for Disc {
    fn draw(&self, renderer: &mut Renderer, bounds: Rectangle, moment: Moment) {
        let primary = self.look.colors.primary;
        let fill = if self.today {
            primary
        } else {
            state_layer(&self.look, moment.rise)
        };
        let bounds = bounds.shrink(f32::from(DISC_INSET.px()));
        let mut quad = |fill: Color, border: Border| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: border.rounded(radius(Radius::Full)),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(fill),
            );
        };
        if fill.a > 0.0 {
            quad(fill, Border::default());
        }
        if moment.checked > 0.0 {
            let ring = Border {
                color: color::alpha(primary, moment.checked),
                width: self.look.scale.thin(),
                ..Border::default()
            };
            quad(Color::TRANSPARENT, ring);
        }
    }
}

/// One month of the year view, `current` the one shown: filled.
pub fn month_of_year<'a, M: Clone + 'a>(
    look: &Look,
    name: &'a str,
    current: bool,
    shown: Shown,
    on_press: Option<M>,
) -> Element<'a, M> {
    let c = look.colors;
    let (fill, ink) = if current {
        (Fill::steady(c.primary, c.primary), c.on_primary)
    } else {
        (
            Fill::steady(c.surface_container_high, c.surface_container_highest),
            c.on_surface,
        )
    };
    let words = widget::container(centred(look, text::inked(name, Type::BodyStrong)))
        .width(Length::Fill)
        .height(f32::from(Size::ControlMd.px()));
    let lit = shown.focused && on_press.is_some();
    let mut pressable = control(look, words, Radius::Control, Ink::steady(ink))
        .fill(fill)
        .focused(shown.focused)
        .key_pressed(shown.pressed)
        .pin(shown.preview.map(Preview::pin))
        .on_press_maybe(on_press);
    if current {
        pressable = pressable.tinted();
    }
    focus_ring(look, pressable, Radius::Control, lit, Tone::Accent)
        .filled(current)
        .pressed(shown.pressed)
        .hot()
        .into()
}

/// The title reading `words`, a small control tall: Tonal while the year is `open`.
pub fn title<'a, M: Clone + 'a>(
    look: &Look,
    words: impl Into<String>,
    open: bool,
    shown: Shown,
    on_press: Option<M>,
) -> Element<'a, M> {
    let c = look.colors;
    let ink = if open { c.on_secondary_container } else { c.on_surface };
    let words = widget::container(whole(look.scale, text::inked(words.into(), Type::Subheading)))
        .height(f32::from(Size::ControlSm.px()))
        .padding(Inset::xy(Space::S12, Space::S4).padding());
    let lit = shown.focused && on_press.is_some();
    let mut pressable = control(look, words, Radius::Control, Ink::steady(ink))
        .focused(shown.focused)
        .key_pressed(shown.pressed)
        .pin(shown.preview.map(Preview::pin))
        .on_press_maybe(on_press);
    if open {
        pressable = pressable
            .fill(Fill::steady(c.secondary_container, c.secondary_container))
            .tinted();
    }
    focus_ring(look, pressable, Radius::Control, lit, Tone::Accent)
        .pressed(shown.pressed)
        .hot()
        .into()
}

/// The line under a month that tells the week, starting where the days' discs do.
fn week_words<'a, M: 'a>(look: &Look, number: Option<u32>) -> Element<'a, M> {
    let words = number.map_or_else(String::new, |number| format!("Week {number}"));
    let words = text::text(words, Type::Small, look.colors.on_surface_variant);
    widget::container(whole(look.scale, words))
        .padding(Inset::x(DISC_INSET).padding())
        .into()
}

/// `content` centred in a box `width` wide and `height` tall.
fn cell<'a, M: 'a>(look: &Look, content: Element<'a, M>, width: Size, height: u16) -> Element<'a, M> {
    widget::container(centred(look, content))
        .width(f32::from(width.px()))
        .height(f32::from(height))
        .into()
}

/// `content` in the middle of its box: across as a stack centres, an odd spare device pixel after
/// it, so a number lands on the same pixel in both toolkits; down to the nearest device pixel.
fn centred<'a, M: 'a>(look: &Look, content: Element<'a, M>) -> Element<'a, M> {
    centre(look.scale, centre_x(look.scale, content))
}

#[cfg(test)]
mod tests;
