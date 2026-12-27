//! Order lists: things in an order that matters, each offered or not.
//!
//! A row each, `size.control_md` tall at the least, its sides `space.s16` in as a list row's are,
//! so its switch ends where theirs do: a grab handle (`swap_vert`, `type.body`'s symbol) in
//! `on_surface_variant`, `space.s12`, the thing's name in `body`, filling, `space.s12`, a
//! [`crate::component::switch`]. Rows stand back to back with a hairline in `outline_variant`
//! between them. A row is dragged by its handle a place at a time as the pointer passes a row's
//! height, lifted meanwhile onto `surface_container_highest` with the raised shadow, over the
//! others; a row moved glides to its new place and the row it passed to its own over `medium` on
//! `standard_decel`, at once with reduce motion. Disabled, the whole list recedes over `short` to
//! `opacity.disabled_content` and takes no pointer, its rows kept where they are. A row the
//! keyboard is on takes the cold tube round it; Alt with ↑ or ↓ moves it a place
//! ([`moved_by_key`]). Tab goes on from a row to its switch, which then lights as a switch does
//! and the row takes no tube ([`Keyboard`]).
//!
//! # Owns
//!
//! - [`order_list`], built up with [`OrderList`], [`Keyboard`] and [`moved_by_key`].
//!
//! # Not here
//!
//! - The order itself and which row has the keyboard: the app's, told by [`OrderList::on_move`] and
//!   [`OrderList::on_toggle`].

mod rows;

use iced::Element;
use iced::keyboard;
use iced::keyboard::key::Named;

use self::rows::Rows;
use self::rows::line;
use crate::component::switch::switch;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;

type Moved<'a, M> = Box<dyn Fn(usize, usize) -> M + 'a>;
type Toggled<'a, M> = Box<dyn Fn(usize, bool) -> M + 'a>;

/// An order list, built up then drawn with [`OrderList::view`].
pub struct OrderList<'a, M> {
    items: Vec<(String, bool)>,
    on_move: Option<Moved<'a, M>>,
    on_toggle: Option<Toggled<'a, M>>,
    disabled: bool,
    lifted: Option<usize>,
    keyboard: Option<Keyboard>,
}

/// Which part of which row, by its place, has the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyboard {
    /// The row itself: the cold tube round it.
    Row(usize),
    /// The row's switch, lit as a switch is; held down while Space or Enter is.
    Switch { row: usize, pressed: bool },
}

impl<M> std::fmt::Debug for OrderList<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrderList")
            .field("items", &self.items)
            .field("disabled", &self.disabled)
            .field("lifted", &self.lifted)
            .field("keyboard", &self.keyboard)
            .finish_non_exhaustive()
    }
}

/// An order list of `items`, each its name and whether it is offered, in their order. Their names
/// are their keys: a name moved keeps its row.
#[must_use]
pub fn order_list<'a, M>(items: impl IntoIterator<Item = (impl Into<String>, bool)>) -> OrderList<'a, M> {
    OrderList {
        items: items.into_iter().map(|(name, on)| (name.into(), on)).collect(),
        on_move: None,
        on_toggle: None,
        disabled: false,
        lifted: None,
        keyboard: None,
    }
}

impl<'a, M: Clone + 'a> OrderList<'a, M> {
    /// What moving the row at a place to another sends, from a drag or the keys.
    #[must_use]
    pub fn on_move(self, on_move: impl Fn(usize, usize) -> M + 'a) -> Self {
        OrderList {
            on_move: Some(Box::new(on_move)),
            ..self
        }
    }

    /// What turning a row's switch sends: its place, and whether it is now on.
    #[must_use]
    pub fn on_toggle(self, on_toggle: impl Fn(usize, bool) -> M + 'a) -> Self {
        OrderList {
            on_toggle: Some(Box::new(on_toggle)),
            ..self
        }
    }

    /// Whether what it depends on is off: the list recedes and takes no pointer.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        OrderList { disabled, ..self }
    }

    /// The row drawn lifted whatever the pointer does: a sample of a drag.
    #[must_use]
    pub fn lifted(self, lifted: Option<usize>) -> Self {
        OrderList { lifted, ..self }
    }

    /// Which part of which row has the keyboard.
    #[must_use]
    pub fn keyboard(self, keyboard: Option<Keyboard>) -> Self {
        OrderList { keyboard, ..self }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let on_toggle = self.on_toggle;
        let keyboard = self.keyboard;
        let rows = self
            .items
            .iter()
            .enumerate()
            .map(|(index, (name, on))| {
                let mut toggle = switch(*on);
                if let Some(Keyboard::Switch { row, pressed }) = keyboard
                    && row == index
                {
                    toggle = toggle.focused(true).pressed(pressed);
                }
                if let Some(on_toggle) = &on_toggle {
                    toggle = toggle.on_toggle(on_toggle(index, !on));
                }
                line(look, name.clone(), toggle.view(look))
            })
            .collect();
        let keys = self.items.into_iter().map(|(name, _)| name).collect();
        let list = Rows {
            look: *look,
            keys,
            lines: rows,
            on_move: self.on_move,
            disabled: self.disabled,
            lifted: self.lifted,
            focused: match keyboard {
                Some(Keyboard::Row(row)) => Some(row),
                _ => None,
            },
        };
        probe::component("OrderList", ["", "", ""], Fixed::HOLDS, Element::new(list))
    }
}

/// Where Alt with ↑ or ↓ moves the row at `at` of `len`: a place up or down, or `None` for any
/// other key, and at the ends.
pub fn moved_by_key(key: &keyboard::Key, modifiers: keyboard::Modifiers, at: usize, len: usize) -> Option<usize> {
    if !modifiers.alt() {
        return None;
    }
    match key {
        keyboard::Key::Named(Named::ArrowUp) => at.checked_sub(1),
        keyboard::Key::Named(Named::ArrowDown) => (at + 1 < len).then_some(at + 1),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
