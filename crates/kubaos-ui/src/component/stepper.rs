//! The stepper: a page's own few steps on one line under its title, saying where the reader is
//! among them and taking a press back to a step already done.
//!
//! Each step is a bead `type.body`'s symbol wide holding its number, then its label, `space.s8`
//! after it; the steps stand `space.s24` apart and wrap onto a line `space.s8` under where the room
//! ends. A step not reached is a ring in `outline`, its number and label in `on_surface_variant`;
//! the current one's ring and number are `primary`, glowing near at night, its label
//! `primary_lit`; one done is a bead filled `primary_fill`, its number `on_primary_fill`, its label
//! `on_surface`. Moving on or back, every bead and label fades to its new look over `short` on
//! `standard`, at once with reduce motion.
//!
//! # Owns
//!
//! - [`stepper`], built up with [`Stepper`].
//!
//! # Not here
//!
//! - The pages of a flow, which are a step rail's: [`crate::component::step`]. The keys that move
//!   between the steps (Back, Esc, Enter): the page's own.

mod bead;

use iced::Element;
use iced::Length;
use iced::widget;

use self::bead::Place;
use self::bead::bead;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::snap;
use crate::tokens::Space;

/// A stepper over `steps`, on the one at `current`, built up then drawn with [`Stepper::view`].
pub struct Stepper<'a, M> {
    steps: Vec<String>,
    current: usize,
    on_back: Option<Box<dyn Fn(usize) -> M + 'a>>,
}

impl<M> std::fmt::Debug for Stepper<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stepper")
            .field("steps", &self.steps)
            .field("current", &self.current)
            .field("on_back", &self.on_back.is_some())
            .finish()
    }
}

/// A stepper over `steps`, a page's own two to five, on the one at `current`; the steps before it
/// are done.
#[must_use]
pub fn stepper<'a, M>(steps: impl IntoIterator<Item = impl Into<String>>, current: usize) -> Stepper<'a, M> {
    Stepper {
        steps: steps.into_iter().map(Into::into).collect(),
        current,
        on_back: None,
    }
}

impl<'a, M: Clone + 'a> Stepper<'a, M> {
    /// What a press on a done step sends, by the step's index: going back to it. Without it, while
    /// the page's work runs, done steps take no press.
    #[must_use]
    pub fn on_back(self, on_back: impl Fn(usize) -> M + 'a) -> Self {
        Stepper {
            on_back: Some(Box::new(on_back)),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let current = self.current;
        let count = steps_word(self.steps.len());
        let on_back = self.on_back;
        let steps = self.steps.into_iter().enumerate().map(|(index, label)| {
            let place = Place::of(index, current);
            let back = if place == Place::Done {
                on_back.as_ref().map(|back| back(index))
            } else {
                None
            };
            snap(look.scale, bead(look, index + 1, label, place, back))
        });
        let line = widget::Row::with_children(steps)
            .spacing(f32::from(Space::S24.px()))
            .align_y(iced::alignment::Vertical::Center)
            .width(Length::Shrink)
            .wrap()
            .vertical_spacing(f32::from(Space::S8.px()));
        probe::component("Stepper", [count, "", ""], Fixed::HEIGHT, line)
    }
}

/// The variant's word: how many steps it has. A page has two to five; past those it says none.
fn steps_word(count: usize) -> &'static str {
    match count {
        2 => "2-steps",
        3 => "3-steps",
        4 => "4-steps",
        5 => "5-steps",
        _ => "",
    }
}

#[cfg(test)]
mod tests;
