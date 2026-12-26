//! Steps: the rows of a stepper or a checklist, each saying where it stands.
//!
//! A step is to do, current, done, or waiting on an action (a reboot). Each state looks its own:
//! to do is a plain chip, done a quiet tonal one with a check, an action the accent with its
//! symbol, since that is what to do next; the current step is the selected row. A step's subtitle
//! wraps to as many lines as it needs, so a description is read whole. Where the row is too narrow
//! for the chip beside the title's first word, the chip goes under the words.
//!
//! # Owns
//!
//! - [`step`], built up with [`Step`], and its [`StepState`].
//! - [`in_column`], which keeps the chips of steps one under the other in one column.
//!
//! # Not here
//!
//! - The well the rows sit in: [`crate::component::list`].

mod chip_place;

use std::cell::Cell;
use std::rc::Rc;

pub use chip_place::in_column;
use iced::Background;
use iced::Border;
use iced::Element;
use iced::Length;
use iced::Shadow;
use iced::Size as Room;
use iced::Theme;
use iced::widget;

use crate::color;
use crate::component::chip::ChipKind;
use crate::component::chip::chip;
use crate::component::layered;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::Row;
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

/// A step's corners: a row's, concentric inside a list's well.
const CORNER: Corner = nested(Radius::Surface.corner(), Space::S12);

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
}

/// One step, built up then drawn with [`Step::view`].
#[derive(Debug)]
pub struct Step<M> {
    title: String,
    subtitle: Option<String>,
    glyph: Option<Icon>,
    state: StepState,
    words: Option<(&'static str, Option<Icon>)>,
    mark: bool,
    selected: bool,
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
        selected: false,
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
    /// something ("Waiting") or isn't there ("Not here").
    #[must_use]
    pub fn words(self, label: &'static str, glyph: Option<Icon>) -> Self {
        Step {
            words: Some((label, glyph)),
            ..self
        }
    }

    /// The state as a mark at the end in place of a chip, for a narrow rail: a check when done,
    /// the action's symbol when waiting on one, nothing else, its room kept so the ends line up.
    #[must_use]
    pub fn mark(self) -> Self {
        Step { mark: true, ..self }
    }

    /// The row the keyboard is on, or the one picked. The current step is selected too.
    #[must_use]
    pub fn selected(self, selected: bool) -> Self {
        Step { selected, ..self }
    }

    /// `message` when there is one; a step without one takes no press.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Step {
            on_press: message,
            ..self
        }
    }

    pub fn view<'a>(self, look: &Look) -> Element<'a, M>
    where
        M: 'a,
    {
        let c = look.colors;
        let selected = self.selected || self.state == StepState::Current;
        let (fill, main, muted) = if selected {
            (
                Some(c.secondary_container),
                c.on_secondary_container,
                color::alpha(c.on_secondary_container, Opacity::SubduedText.value()),
            )
        } else {
            (None, c.on_surface, c.on_surface_variant)
        };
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
        let content = || {
            let content = row(look, Space::S12).center().width(Extent::Fill);
            let Some(glyph) = self.glyph else {
                return content;
            };
            // Beside a title over a subtitle, the icon spans both lines.
            let size = if two_line {
                tokens::TWO_LINE_ICON
            } else {
                Type::BodyStrong.icon()
            };
            content.push(icon(look, glyph, size, main))
        };
        // A row with one line is a list row's 44, its parts centred down it, so a chip moves
        // nothing; with a subtitle, 56 for its first line and taller by a line for each line more.
        let tall = |content: Row<'a, M>| {
            if two_line {
                content
            } else {
                content.height(Extent::Fill)
            }
        };
        let (height, inset) = if two_line {
            (Length::Shrink, Inset::xy(Space::S12, Space::S8))
        } else {
            (Length::Fixed(f32::from(Size::Row.px())), Inset::x(Space::S12))
        };
        let chip = || state_chip(look, self.state, self.words, selected);
        let content: Element<'a, M> = if self.mark {
            tall(content().push(words()).push(mark(look, self.state, main))).into()
        } else if let (Some(beside), Some(under)) = (chip(), chip()) {
            let room = Rc::new(Cell::new(Room::ZERO));
            chip_place::chip_place(
                tall(content().push(told(&room, words())).push(beside)),
                tall(content().push(words().push(under))),
                least,
                room,
            )
        } else {
            tall(content().push(words())).into()
        };
        let enabled = self.on_press.is_some();
        let pressable = widget::button(content)
            .width(Length::Fill)
            .height(height)
            .padding(inset.padding())
            .on_press_maybe(self.on_press)
            .style(move |_theme: &Theme, _status| widget::button::Style {
                background: fill.map(Background::Color),
                text_color: main,
                border: Border::default().rounded(radius(CORNER)),
                shadow: Shadow::default(),
                snap: true,
            });
        let view = layered(pressable, CORNER, c.on_surface, enabled, None);
        let variant = [
            self.state.name(),
            if self.glyph.is_some() { "icon" } else { "" },
            if self.mark { "mark" } else { "" },
        ];
        probe::component("Step", variant, Fixed::NONE, view)
    }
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
/// the accent when waiting on one, else the room for one.
fn mark<'a, M: 'a>(look: &Look, state: StepState, main: iced::Color) -> Element<'a, M> {
    let size = Type::BodyStrong.icon();
    match state {
        StepState::Done => icon(look, Icon::Check, size, main),
        StepState::Action { glyph, .. } => icon(look, glyph, size, look.colors.primary),
        StepState::Todo | StepState::Current => widget::Space::new()
            .width(f32::from(size.px()))
            .height(f32::from(size.px()))
            .into(),
    }
}

#[cfg(test)]
mod tests;
