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

use std::fmt;

use iced::Element;
use iced::widget;

use crate::component::hint::Held;
use crate::component::hint::Side;
use crate::component::hint::floating;
use crate::component::keycap::keycap;
use crate::component::keycap::keys;
use crate::component::menu::Under;
use crate::component::menu::glass_popover;
use crate::elevation::Snapshot;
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

/// The card naming `title` in `label`, and under it `body`, when there is one, quiet in `small`.
pub fn tooltip<'a, M>(title: &'a str, body: &'a str) -> Tooltip<'a, M> {
    Tooltip {
        title,
        body,
        combination: None,
        extra: None,
        under: Under::Compositor,
    }
}

/// The card for a control with a key of its own that its surface doesn't show beside it: `title`
/// and the keys of `combination` as keycaps 12 after it, 4 apart, on one line.
pub fn key_tooltip<'a, M>(title: &'a str, combination: &'a str) -> Tooltip<'a, M> {
    Tooltip {
        combination: Some(combination),
        ..tooltip(title, "")
    }
}

/// A tooltip's card, built by [`tooltip`] or [`key_tooltip`] and drawn by [`Tooltip::view`]: a
/// popover as wide as its words and [`Size::Tooltip`] at most, 8 inside above and below and 12 at
/// the sides.
pub struct Tooltip<'a, M> {
    title: &'a str,
    body: &'a str,
    combination: Option<&'a str>,
    extra: Option<Element<'a, M>>,
    under: Under<'a>,
}

impl<M> fmt::Debug for Tooltip<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tooltip")
            .field("title", &self.title)
            .field("body", &self.body)
            .field("combination", &self.combination)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> Tooltip<'a, M> {
    /// A quiet line 4 under the name, or under the name and its key.
    #[must_use]
    pub fn body(self, body: &'a str) -> Self {
        Tooltip { body, ..self }
    }

    /// What it holds 8 under its words: the keys it is about, as key hints.
    #[must_use]
    pub fn extra(self, extra: impl Into<Element<'a, M>>) -> Self {
        Tooltip {
            extra: Some(extra.into()),
            ..self
        }
    }

    /// Over the app's own content, as `snapshot` caught it
    /// ([`crate::component::menu::GlassPopover::over_window`]).
    #[must_use]
    pub fn over_window(self, snapshot: Option<&'a Snapshot>) -> Self {
        Tooltip {
            under: Under::Window(snapshot),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let name = text(self.title, Type::Label, c.on_surface);
        let body = (!self.body.is_empty()).then(|| text(self.body, Type::Small, c.on_surface_variant));
        let (variant, content) = if let Some(combination) = self.combination {
            let caps = row(look, Space::S4)
                .center()
                .extend(keys(combination).into_iter().map(|key| keycap(look, key)));
            let name = row(look, Space::S12).center().push(name).push(caps);
            let content = match body {
                Some(body) => stack(look, Space::S4).push(name).push(body).into(),
                None => name.into(),
            };
            ("key", content)
        } else {
            let words = stack(look, Space::S4).push(name).extend(body);
            ("", stack(look, Space::S8).push(words).extend(self.extra).into())
        };
        let content: Element<'a, M> = content;
        let widest = f32::from(Size::Tooltip.px()) - 2.0 * f32::from(SIDES.px());
        let content = widget::container(content).max_width(widest);
        let card = glass_popover(None, Inset::xy(SIDES, Space::S8), content);
        let card = match self.under {
            Under::Window(snapshot) => card.over_window(snapshot),
            Under::Compositor => card,
        };
        probe::component("Tooltip", [variant, "", ""], Fixed::NONE, card.view(look))
    }
}

/// How far in the words are from the card's sides.
const SIDES: Space = Space::S12;

/// `content` with `tip` (a [`tooltip`]) floating 8 above it, or 8 below where there is no room
/// above, starting where it starts and kept inside the window, while hovered or while `shown` (the
/// keyboard is on it). It fades in and out over `short` on `standard` and never flickers.
pub fn with_tooltip<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    tip: Element<'a, M>,
    shown: bool,
) -> Element<'a, M> {
    placed_tooltip(look, content, tip, shown, Held::Start)
}

/// [`with_tooltip`], the card `held` across its control: to its end for one in the second half of
/// what it is in, so the card stays over that.
pub fn placed_tooltip<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    tip: Element<'a, M>,
    shown: bool,
    held: Held,
) -> Element<'a, M> {
    floating(look, content, tip, shown, Side::Card, held)
}
