//! Steps: the rows of a stepper or a checklist, each saying where it stands.
//!
//! A step is to do, current, done, or waiting on an action (a reboot). Each state looks its own:
//! to do is a plain chip, done a quiet tonal one with a check, an action the accent with its
//! symbol, since that is what to do next; the current step is the selected row, on
//! `secondary_container`. A step's subtitle wraps to as many lines as it needs, so a description is
//! read whole. Where the row is too narrow for the chip beside the title's first word, the chip
//! goes under the words.
//!
//! `size.row` tall at the least; with a subtitle `space.s8` above and below, so
//! `size.row_two_line` with its first line and a line taller for each line more; `space.s12` in at
//! the sides, its parts centred down it. Its corner is its box's less the box's padding: a list
//! well's `radius.row`, or Kōbō's rail's (`radius.surface` less `space.s12`).
//!
//! In a rail the state is a mark at the end, and the symbol is a bead: unlit in the muted ink until
//! its step is reached, then `primary`, glowing near and far at night while the signs are on,
//! humming while its work runs, a failed one's too (down to `opacity.hum` and back over `hum` each
//! way on `standard`, still with reduce motion); the current row there is a quiet fill,
//! `on_surface` at `opacity.hover`, its words as they rest. A step that failed shows `error` in
//! `error` for its symbol, unlit. A pressable step is a control: focused from the keyboard, the
//! accent's tube inside its edge with the glow outside at night; hovered and pressed, the state
//! layer over its fill.
//!
//! # Owns
//!
//! - [`step`], built up with [`Step`], and its [`StepState`].
//! - [`in_column`], which keeps the chips of steps one under the other in one column.
//!
//! # Not here
//!
//! - The well the rows sit in: [`crate::component::list`].

mod bead;
mod chip_place;
mod least;

use std::cell::Cell;
use std::rc::Rc;

pub use chip_place::in_column;
use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Length;
use iced::Size as Room;
use iced::widget;
use iced::widget::container;

use self::bead::Inks;
use self::bead::bead;
use self::least::at_least;
use crate::color;
use crate::component::button::Preview;
use crate::component::chip::ChipKind;
use crate::component::chip::chip;
use crate::control::Fill;
use crate::control::Ink;
use crate::control::control;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::layout::told;
use crate::look::Corner;
use crate::look::Look;
use crate::look::nested;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::text::advance;
use crate::text::line;
use crate::text::text;
use crate::tokens;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// A step's corners in Kōbō's rail: the rail's surface corner less its padding.
const RAIL_CORNER: Corner = nested(Radius::Surface.corner(), Space::S12);

/// Where a step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    /// Not done yet.
    Todo,
    /// The one the user is on.
    Current,
    Done,
    /// Done as far as it can be, waiting on an action: `label` (Reboot) and its symbol.
    Action {
        label: &'static str,
        glyph: Icon,
    },
}

impl StepState {
    /// The state's word in the spec.
    pub fn name(self) -> &'static str {
        match self {
            StepState::Todo => "todo",
            StepState::Current => "current",
            StepState::Done => "done",
            StepState::Action { .. } => "action",
        }
    }

    /// Whether the step has been reached: done, or the one the user is on.
    fn reached(self) -> bool {
        matches!(self, StepState::Done | StepState::Current)
    }
}

/// One step, built up then drawn with [`Step::view`].
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a step states apart: its mark, its box, picked, failed, running, focused and held each its own."
)]
pub struct Step<M> {
    title: String,
    subtitle: Option<String>,
    glyph: Option<Icon>,
    state: StepState,
    words: Option<(&'static str, Option<Icon>)>,
    mark: bool,
    rail: bool,
    selected: bool,
    failed: bool,
    running: bool,
    light: Option<f32>,
    focused: bool,
    key_pressed: bool,
    preview: Option<Preview>,
    on_press: Option<M>,
}

/// A step reading `title`, to do.
pub fn step<M>(title: impl Into<String>) -> Step<M> {
    Step {
        title: title.into(),
        subtitle: None,
        glyph: None,
        state: StepState::Todo,
        words: None,
        mark: false,
        rail: false,
        selected: false,
        failed: false,
        running: false,
        light: None,
        focused: false,
        key_pressed: false,
        preview: None,
        on_press: None,
    }
}

impl<M: Clone> Step<M> {
    /// A line under the title, wrapped to the room there is.
    #[must_use]
    pub fn subtitle(self, subtitle: impl Into<String>) -> Self {
        Step {
            subtitle: Some(subtitle.into()),
            ..self
        }
    }

    /// A symbol before the title: what the step is about.
    #[must_use]
    pub fn icon(self, glyph: Icon) -> Self {
        Step {
            glyph: Some(glyph),
            ..self
        }
    }

    #[must_use]
    pub fn state(self, state: StepState) -> Self {
        Step { state, ..self }
    }

    /// Other words on the state's chip, in the state's look: a step to do that waits on
    /// something ("Waiting") or isn't there ("Not here"). In a mark, the symbol alone, muted.
    #[must_use]
    pub fn words(self, label: &'static str, glyph: Option<Icon>) -> Self {
        Step {
            words: Some((label, glyph)),
            ..self
        }
    }

    /// The state as a mark at the end in place of a chip, for a narrow rail: a check when done,
    /// the action's symbol when waiting on one, other words' symbol muted, nothing else, its room
    /// kept so the ends line up.
    #[must_use]
    pub fn mark(self) -> Self {
        Step { mark: true, ..self }
    }

    /// In Kōbō's rail: its corner the rail's, its symbol a bead, its current row a quiet fill.
    #[must_use]
    pub fn rail(self) -> Self {
        Step { rail: true, ..self }
    }

    /// The row picked. The current step is selected too.
    #[must_use]
    pub fn selected(self, selected: bool) -> Self {
        Step { selected, ..self }
    }

    /// The step failed: its symbol is `error`, in `error`.
    #[must_use]
    pub fn failed(self, failed: bool) -> Self {
        Step { failed, ..self }
    }

    /// Its work is running (the install): in a rail, its symbol hums.
    #[must_use]
    pub fn running(self, running: bool) -> Self {
        Step { running, ..self }
    }

    /// How lit a rail step's bead is, 0 to 1, its ink and its glow together, kept by its owner:
    /// without one it lights as its step is reached, over `short`.
    #[must_use]
    pub fn light(self, level: f32) -> Self {
        Step {
            light: Some(level),
            ..self
        }
    }

    /// Whether the keyboard is on a pressable step.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Step { focused, ..self }
    }

    /// Whether Enter or Space holds a focused step down: its tube runs white-hot.
    #[must_use]
    pub fn key_pressed(self, pressed: bool) -> Self {
        Step {
            key_pressed: pressed,
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Step {
            preview: Some(preview),
            ..self
        }
    }

    /// `message` when there is one; a step without one takes no press.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Step {
            on_press: message,
            ..self
        }
    }

    /// Its variant's words: its state, its symbol and lines, and what else it is. The probe takes
    /// three words, so the last holds the rest.
    fn variant(&self, two_line: bool) -> [&'static str; 3] {
        [
            self.state.name(),
            match (self.glyph.is_some(), two_line) {
                (true, true) => "icon two-line",
                (true, false) => "icon",
                (false, true) => "two-line",
                (false, false) => "",
            },
            match (self.mark, self.failed, self.running) {
                (true, true, true) => "mark failed running",
                (true, true, false) => "mark failed",
                (true, false, true) => "mark running",
                (true, false, false) => "mark",
                (false, true, true) => "failed running",
                (false, true, false) => "failed",
                (false, false, true) => "running",
                (false, false, false) => "",
            },
        ]
    }

    pub fn view<'a>(self, look: &Look) -> Element<'a, M>
    where
        M: 'a,
    {
        let c = look.colors;
        let selected = self.selected || self.state == StepState::Current;
        let (fill, main, muted) = match (selected, self.rail) {
            (true, false) => (
                Some(c.secondary_container),
                c.on_secondary_container,
                color::alpha(c.on_secondary_container, Opacity::SubduedText.value()),
            ),
            (true, true) => (
                Some(color::alpha(c.on_surface, Opacity::Hover.value())),
                c.on_surface,
                c.on_surface_variant,
            ),
            (false, _) => (None, c.on_surface, c.on_surface_variant),
        };
        let corner = if self.rail { RAIL_CORNER } else { Radius::Row.corner() };
        let two_line = self.subtitle.is_some();
        let first_word = self.title.split_whitespace().next().unwrap_or_default();
        let least = look.scale.snap_up(advance(first_word, Type::BodyStrong));
        let words = || {
            let words =
                stack(look, Space::S4)
                    .width(Extent::Fill)
                    .push(line(self.title.clone(), Type::BodyStrong, main));
            match &self.subtitle {
                Some(subtitle) => words.push(text(subtitle.clone(), Type::Small, muted)),
                None => words,
            }
        };
        let symbol = self.failed.then_some(Icon::Error).or(self.glyph);
        let content = || {
            let content = row(look, Space::S12).center().width(Extent::Fill);
            let Some(glyph) = symbol else {
                return content;
            };
            // Beside a title over a subtitle, the icon spans both lines.
            let size = if two_line {
                tokens::TWO_LINE_ICON
            } else {
                Type::BodyStrong.icon()
            };
            if !self.rail {
                return content.push(icon(look, glyph, size, if self.failed { c.error } else { main }));
            }
            // A rail's symbol is a bead, a failed one's too: it lights once reached, a failed one
            // never, and hums while its work runs.
            let reached = self.state.reached() && !self.failed;
            let inks = if self.failed {
                Inks {
                    rest: c.error,
                    lit: c.error,
                }
            } else {
                Inks {
                    rest: muted,
                    lit: c.primary,
                }
            };
            let level = if self.failed { Some(0.0) } else { self.light };
            content.push(bead(look, glyph, size, inks, reached, level, self.running))
        };
        let chip = || state_chip(look, self.state, self.words, selected);
        let held: Element<'a, M> = if self.mark {
            content()
                .push(words())
                .push(mark(look, self.state, self.words, main, muted))
                .into()
        } else if let (Some(beside), Some(under)) = (chip(), chip()) {
            let room = Rc::new(Cell::new(Room::ZERO));
            chip_place::chip_place(
                content().push(told(&room, words())).push(beside),
                content().push(words().push(under)),
                least,
                room,
            )
        } else {
            content().push(words()).into()
        };
        let inset = if two_line {
            Inset::xy(Space::S12, Space::S8)
        } else {
            Inset::x(Space::S12)
        };
        let padded = at_least(
            look.scale,
            f32::from(Size::Row.px()),
            widget::container(held).width(Length::Fill).padding(inset.padding()),
        );
        let variant = self.variant(two_line);
        let view = surface(
            look,
            padded,
            corner,
            fill,
            main,
            self.on_press,
            self.focused,
            self.key_pressed,
            self.preview,
        );
        probe::component("Step", variant, Fixed::NONE, view)
    }
}

/// A step's surface round `padded`: a control, lit from the keyboard, where it takes a press, or
/// its fill alone.
#[expect(
    clippy::too_many_arguments,
    reason = "A step's surface: its parts, colours and states, each its own."
)]
fn surface<'a, M: Clone + 'a>(
    look: &Look,
    padded: Element<'a, M>,
    corner: Corner,
    fill: Option<Color>,
    main: Color,
    on_press: Option<M>,
    focused: bool,
    key_pressed: bool,
    preview: Option<Preview>,
) -> Element<'a, M> {
    if on_press.is_none() {
        return widget::container(padded)
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: fill.map(Background::Color),
                border: Border::default().rounded(radius(corner)),
                ..container::Style::default()
            })
            .into();
    }
    let mut pressable = control(look, padded, corner, Ink::steady(main))
        .tinted()
        .focused(focused)
        .key_pressed(key_pressed && focused)
        .on_press_maybe(on_press)
        .pin(preview.map(Preview::pin));
    if let Some(fill) = fill {
        pressable = pressable.fill(Fill::steady(fill, fill));
    }
    focus_ring(look, pressable, corner, focused, Tone::Accent)
        .hot()
        .pressed(key_pressed && focused)
        .into()
}

/// The state as a chip: to do plain, done tonal with a check, an action the accent with its
/// symbol, the current step none. On a selected row done is plain with its check: the accent's
/// tint over the row's secondary container leaves its label under 4.5:1.
fn state_chip<'a, M: Clone + 'a>(
    look: &Look,
    state: StepState,
    words: Option<(&'static str, Option<Icon>)>,
    selected: bool,
) -> Option<Element<'a, M>> {
    let (kind, label, glyph) = match state {
        StepState::Todo => (ChipKind::Neutral, "To do", None),
        StepState::Done if selected => (ChipKind::Neutral, "Done", Some(Icon::Check)),
        StepState::Done => (ChipKind::Accent, "Done", Some(Icon::Check)),
        StepState::Action { label, glyph } => (ChipKind::Filled, label, Some(glyph)),
        StepState::Current => return None,
    };
    let (label, glyph) = words.unwrap_or((label, glyph));
    Some(chip(kind, label).icon_maybe(glyph).view(look))
}

/// The state as a mark the size of the title's icon: a check when done, the action's symbol in
/// the accent when waiting on one, other words' symbol muted, else the room for one.
fn mark<'a, M: 'a>(
    look: &Look,
    state: StepState,
    words: Option<(&'static str, Option<Icon>)>,
    main: Color,
    muted: Color,
) -> Element<'a, M> {
    let size = Type::BodyStrong.icon();
    match (state, words) {
        (StepState::Done, _) => icon(look, Icon::Check, size, main),
        (StepState::Action { glyph, .. }, _) => icon(look, glyph, size, look.colors.primary),
        (_, Some((_, Some(glyph)))) => icon(look, glyph, size, muted),
        _ => widget::Space::new()
            .width(f32::from(size.px()))
            .height(f32::from(size.px()))
            .into(),
    }
}

#[cfg(test)]
mod tests;
