//! Tasks: one thing to try, ticked once it is done.
//!
//! A task is a card `size.row_two_line` tall at the least, `space.s12` in above and below and
//! `space.s16` at its sides, at the content corner, on `surface_container` with a hairline edge in
//! `outline_variant`: a round tick `size.check` wide, `space.s12`, then its title in `body_strong`
//! over a line in `small`. Words to type in the title are set in `mono_large` in `primary`,
//! `space.s4` after the words before them. Done, the card lights as a picked card is, the tube in
//! `primary` with its near glow at night and the accent's tint in it, over `medium` on
//! `standard`; its tick fills `primary_fill` and pops in from 0.4 of its size over `medium` on
//! `pop`. Reduce motion shows it done at once.
//!
//! # Owns
//!
//! - [`task`], built up with [`Task`].
//!
//! # Not here
//!
//! - What a press on it starts (the menu opened, words typed): the page's. It takes no focus: the
//!   page's own keys do what it asks.

mod lit;

use iced::Element;
use iced::alignment;
use iced::widget;

use self::lit::lit;
use self::lit::tick;
use crate::color;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::gap;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::snap;
use crate::text::aligned;
use crate::text::text;
use crate::tokens;
use crate::tokens::IconSize;
use crate::tokens::Space;
use crate::tokens::Type;

/// A task, built up then drawn with [`Task::view`].
#[derive(Debug)]
pub struct Task<M> {
    before: String,
    typed: Option<String>,
    after: Option<String>,
    line: String,
    done: bool,
    on_press: Option<M>,
}

/// A task to do whose title reads `before`, over `line`.
#[must_use]
pub fn task<M>(before: impl Into<String>, line: impl Into<String>) -> Task<M> {
    Task {
        before: before.into(),
        typed: None,
        after: None,
        line: line.into(),
        done: false,
        on_press: None,
    }
}

impl<'a, M: Clone + 'a> Task<M> {
    /// Words to type, after the title's first words: set in `mono_large`, in `primary`.
    #[must_use]
    pub fn typed(self, typed: impl Into<String>) -> Self {
        Task {
            typed: Some(typed.into()),
            ..self
        }
    }

    /// The title's words after what to type.
    #[must_use]
    pub fn after(self, after: impl Into<String>) -> Self {
        Task {
            after: Some(after.into()),
            ..self
        }
    }

    /// Whether it has been tried. Turning done lights it and pops its tick in.
    #[must_use]
    pub fn done(self, done: bool) -> Self {
        Task { done, ..self }
    }

    /// What a press on it sends: what it asks for, started.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Task {
            on_press: Some(message),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let mut title =
            row(look, Gap::NONE)
                .center()
                .width(Extent::Fill)
                .push(text(self.before, Type::BodyStrong, c.on_surface));
        if let Some(typed) = self.typed {
            title = title.push(gap(Space::S4)).push(text(typed, Type::MonoLarge, c.primary));
        }
        if let Some(after) = self.after {
            title = title.push(text(after, Type::BodyStrong, c.on_surface));
        }
        let words = stack(look, Gap::NONE).width(Extent::Fill).push(title).push(aligned(
            self.line,
            Type::Small,
            c.on_surface_variant,
            alignment::Horizontal::Left,
            iced::Length::Fill,
        ));
        let check = color::recipe(&c, look.mode, &tokens::ON_PRIMARY_FILL);
        let mark = tick(look, self.done, icon(look, Icon::Check, IconSize::S16, check));
        // The card is the row: what it holds is laid out as a row's children, with no layout of
        // its own between them and the task.
        let content = widget::Row::new()
            .spacing(f32::from(Space::S12.px()))
            .align_y(iced::alignment::Vertical::Center)
            .push(snap(look.scale, mark))
            .push(snap(look.scale, words));
        let variant = if self.done { "done" } else { "" };
        probe::component(
            "Task",
            [variant, "", ""],
            Fixed::NONE,
            lit(look, self.done, self.on_press, content),
        )
    }
}

#[cfg(test)]
mod tests;
