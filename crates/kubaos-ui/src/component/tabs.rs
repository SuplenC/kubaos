//! Tabs: one of a few views or values, picked along a rail of neon. The same row is the segmented
//! control: a setting's few choices side by side (Always, On AC, Never).
//!
//! # Owns
//!
//! - [`tabs`], the row, and [`Tab`], one of its choices.
//! - Which choice an arrow picks: [`next`] and [`previous`].
//!
//! # Not here
//!
//! - The well its choices share: `tabs/well.rs`. The rail and its lit stretch: `tabs/rail.rs`.
//! - A choice's states: [`crate::control`]. Moving the pick as an arrow is pressed: the app.

use iced::Element;
use iced::widget;

use self::rail::Rail;
use self::well::Well;
use crate::color;
use crate::component::Pin;
use crate::component::hint::Held;
use crate::component::tooltip::key_tooltip;
use crate::component::tooltip::placed_tooltip;
use crate::component::tooltip::tooltip;
use crate::control::Ink;
use crate::control::control;
use crate::focus::ContentGlow;
use crate::focus::Drawn;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::focus::lit_content;
use crate::icon;
use crate::icon::Icon;
use crate::layout::Inset;
use crate::layout::row;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::text;
use crate::tokens;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Space;
use crate::tokens::Type;

mod rail;
mod well;

/// One choice of a [`tabs`] row: its label, an optional symbol before it, what picking it means
/// and the key that picks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tab<'a> {
    label: &'a str,
    icon: Option<Icon>,
    tip: Option<&'a str>,
    key: Option<&'a str>,
    disabled: bool,
}

impl<'a> Tab<'a> {
    #[must_use]
    pub fn new(label: &'a str) -> Tab<'a> {
        Tab {
            label,
            icon: None,
            tip: None,
            key: None,
            disabled: false,
        }
    }

    /// A symbol before the label.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Tab<'a> {
        Tab {
            icon: Some(icon),
            ..self
        }
    }

    /// What picking it means, on a tooltip over it while the pointer or the keyboard is on it.
    #[must_use]
    pub fn tip(self, tip: &'a str) -> Tab<'a> {
        Tab { tip: Some(tip), ..self }
    }

    /// The key that picks it from anywhere in its window, as keycaps after the name on its
    /// tooltip, so the shortcut is learnt where the choice is.
    #[must_use]
    pub fn key(self, key: &'a str) -> Tab<'a> {
        Tab { key: Some(key), ..self }
    }

    /// Whether it alone can't be picked now: dimmed, and the arrows pass over it.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Tab<'a> {
        Tab { disabled, ..self }
    }
}

/// The choice → picks: the nearest after the `picked` one that can be, round from the last to the
/// first; none where no other can be.
pub fn next(choices: &[Tab<'_>], picked: Option<usize>) -> Option<usize> {
    let count = choices.len();
    let start = picked.map_or(0, |picked| picked + 1);
    let steps = count - usize::from(picked.is_some() && count > 0);
    (0..steps)
        .map(|step| (start + step) % count)
        .find(|&index| !choices[index].disabled)
}

/// The choice ← picks: the nearest before the `picked` one that can be, round from the first to
/// the last; none where no other can be.
pub fn previous(choices: &[Tab<'_>], picked: Option<usize>) -> Option<usize> {
    let count = choices.len();
    let start = picked.unwrap_or(0) + count;
    let steps = count - usize::from(picked.is_some() && count > 0);
    (1..=steps)
        .map(|step| (start - step) % count)
        .find(|&index| !choices[index].disabled)
}

/// A row of `choices`, the `picked` one showing, built up then drawn with [`Tabs::view`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a row states apart: focused, lit and disabled each frame, hugging by where it is."
)]
#[derive(Debug)]
pub struct Tabs<'a, 'c, F> {
    choices: &'c [Tab<'a>],
    picked: Option<usize>,
    on_pick: F,
    focused: bool,
    lit: bool,
    disabled: bool,
    hugs: bool,
    held: Option<usize>,
    tip: Option<usize>,
}

/// `choices` sharing one well equally, the `picked` one's stretch of its rail lit; `None` picks
/// none, for a row that doesn't apply. A press on a new choice sends `on_pick` with its index; the
/// one already picked sends nothing, as the mockup's does. The row is
/// one stop for the keyboard; its owner moves the pick with ← and → ([`previous`], [`next`]).
pub fn tabs<'a, 'c, M, F: Fn(usize) -> M>(
    choices: &'c [Tab<'a>],
    picked: impl Into<Option<usize>>,
    on_pick: F,
) -> Tabs<'a, 'c, F> {
    Tabs {
        choices,
        picked: picked.into(),
        on_pick,
        focused: false,
        lit: false,
        disabled: false,
        hugs: false,
        held: None,
        tip: None,
    }
}

impl<'a, M: Clone + 'a, F: Fn(usize) -> M> Tabs<'a, '_, F> {
    /// Whether the row has the keyboard: its rail lights, with the focus tube round the well.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Tabs { focused, ..self }
    }

    /// Whether the list row it ends is lit: its rail lights with no tube of its own.
    #[must_use]
    pub fn lit(self, lit: bool) -> Self {
        Tabs { lit, ..self }
    }

    /// Whether the row can't be used now: everything dimmed, the pick still shown, taking no press
    /// and no keyboard.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Tabs { disabled, ..self }
    }

    /// As wide as its widest choice times their count, rather than the room it is given: in a row
    /// of other things.
    #[must_use]
    pub fn hug(self) -> Self {
        Tabs { hugs: true, ..self }
    }

    /// Choice `index` drawn held under the pointer: a sample's.
    #[must_use]
    pub fn held(self, index: usize) -> Self {
        Tabs {
            held: Some(index),
            ..self
        }
    }

    /// Choice `index`'s tip drawn shown: a sample's.
    #[must_use]
    pub fn tip_shown(self, index: usize) -> Self {
        Tabs {
            tip: Some(index),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let choices = (0..self.choices.len()).map(|index| self.choice(look, index)).collect();
        let dim = if self.disabled {
            Opacity::DisabledContent.value()
        } else {
            1.0
        };
        let well = Well::new(look, choices, dim).fills(!self.hugs);
        let ringed = focus_ring(look, well, Radius::Full, self.focused && !self.disabled, Tone::Accent);
        let stranded = self
            .picked
            .and_then(|picked| self.choices.get(picked))
            .is_some_and(|choice| choice.disabled);
        let rail = Rail::new(look, ringed, self.choices.len(), self.picked)
            .lit((self.focused || self.lit) && !self.disabled)
            .disabled(self.disabled)
            .stranded(stranded);
        probe::component("Tabs", ["", "", ""], Fixed::HEIGHT, rail)
    }

    fn choice(&self, look: &Look, index: usize) -> Element<'a, M> {
        let c = look.colors;
        let choice = self.choices[index];
        let picked = self.picked == Some(index);
        let enabled = !self.disabled && !choice.disabled;
        let style = Type::ButtonSmall;
        let glowing = |content: Element<'a, M>, drawn: Drawn| {
            lit_content(
                look,
                content,
                drawn,
                picked && enabled,
                Tone::Accent,
                ContentGlow::Label,
            )
        };
        let mut words = row(look, Space::S4);
        if let Some(glyph) = choice.icon {
            let size = style.icon();
            words = words.push(glowing(icon::inked(look, glyph, size), Drawn::Symbol(glyph, size)));
        }
        let words = words.push(glowing(
            text::inked(choice.label, style),
            Drawn::Words(choice.label.to_owned(), style),
        ));
        let padded = widget::container(words).padding(Inset::xy(Space::S12, Space::S4).padding());
        let lit = color::recipe(&c, look.mode, &tokens::PRIMARY_LIT);
        let drawn = control(look, padded, Radius::Full, Ink::steady(lit))
            .off_ink(Ink::steady(c.on_surface_variant))
            .checked(picked)
            .press_picks()
            .dims_ink()
            // The choice already picked still takes the press, and looks it, but says nothing new.
            .enabled(enabled)
            .on_press_maybe((enabled && !picked).then(|| (self.on_pick)(index)))
            .pin((self.held == Some(index)).then_some(Pin::Pressed));
        let card = match (choice.key, choice.tip) {
            (Some(key), tip) => key_tooltip(choice.label, key).body(tip.unwrap_or_default()),
            (None, Some(tip)) => tooltip(choice.label, tip),
            (None, None) => return drawn.into(),
        };
        let held = if index * 2 >= self.choices.len() {
            Held::End
        } else {
            Held::Start
        };
        let shown = self.tip == Some(index) || (self.focused && picked);
        placed_tooltip(look, drawn, card.view(look), shown, held)
    }
}

#[cfg(test)]
mod tests;
