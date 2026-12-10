//! Tooltips: what a control does, on a card over it while the pointer is over it or the keyboard
//! is on it. Where a hint names a control in one line, a tooltip explains one: a title, the body
//! under it, and what it holds 8 below (its keys, as key hints).
//!
//! # Owns
//!
//! - [`tooltip`], the card, and [`with_tooltip`], which floats it over its control.
//! - [`key_tooltip`], the card naming a control with a key of its own, and its key.
//!
//! # Not here
//!
//! - How a bubble floats beside its control: [`crate::component::hint`].

use iced::Element;

use crate::component::hint::Side;
use crate::component::hint::floating;
use crate::component::keycap::keycap;
use crate::component::keycap::keys;
use crate::component::menu::glass_popover;
use crate::component::menu::popover;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::text::text;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// The card: `title` in `body_strong`, `body` in `small` under it, and `extra` 8 below, on a
/// popover as wide as a menu.
pub fn tooltip<'a, M: 'a>(look: &Look, title: &'a str, body: &'a str, extra: Option<Element<'a, M>>) -> Element<'a, M> {
    let c = look.colors;
    let mut words = stack(look, Space::S4).push(text(title, Type::BodyStrong, c.on_surface));
    if !body.is_empty() {
        words = words.push(text(body, Type::Small, c.on_surface_variant));
    }
    let mut content = stack(look, Space::S8).push(words);
    if let Some(extra) = extra {
        content = content.push(extra);
    }
    let card = popover(look, Extent::Fixed(Size::Menu), content);
    // Its width isn't one of its own: the mockups' card is as wide as its words, as the key's is.
    probe::component("Tooltip", ["", "", ""], Fixed::NONE, card)
}

/// The card for a control with a key of its own that its surface doesn't show beside it: `title`
/// in `label` and the keys of `combination` as keycaps 12 after it, 4 apart, on one line, on the
/// glass popover at the control radius, as wide as its words, 8 inside above and below and 12 at
/// the sides.
pub fn key_tooltip<'a, M: 'a>(look: &Look, title: &'a str, combination: &'a str) -> Element<'a, M> {
    let c = look.colors;
    let caps = row(look, Space::S4)
        .center()
        .extend(keys(combination).into_iter().map(|key| keycap(look, key)));
    let name = row(look, Space::S12)
        .center()
        .push(text(title, Type::Label, c.on_surface))
        .push(caps);
    let card = glass_popover(None, Inset::xy(Space::S12, Space::S8), name).view(look);
    probe::component("Tooltip", ["key", "", ""], Fixed::NONE, card)
}

/// `content` with `tip` (a [`tooltip`]) floating 8 above it, or 8 below where there is no room
/// above, starting where it starts and kept inside the window, while hovered or while `shown` (the
/// keyboard is on it).
pub fn with_tooltip<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    tip: Element<'a, M>,
    shown: bool,
) -> Element<'a, M> {
    floating(look, content, tip, shown, Side::Card)
}
