//! Cards: a surface inside the page, plain, pressable as a whole, or one of a few to pick from.
//!
//! A card is part of the page, so it lies flat on it: one container role above the surface it sits
//! on, the sunken soft hairline inside its edge, 16 inside at the content radius. What it holds
//! stands 16 apart: a header ([`card_header`]), a body and a button bar ([`card_actions`]).
//!
//! # Owns
//!
//! - [`card`] and [`pressable_card`], built up with [`Card`]; [`card_header`] and [`card_actions`],
//!   what one holds.
//! - Through [`choice`]: [`choice_card`] and [`choice_group`], cards to pick from.

mod choice;

use iced::Background;
use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::container;

pub use self::choice::ChoiceCard;
pub use self::choice::ChoiceSize;
pub use self::choice::Picks;
pub use self::choice::choice_card;
pub use self::choice::choice_group;
use crate::component::button::Kind;
use crate::component::button::Preview;
use crate::component::button_bar::ButtonBar;
use crate::control::Fill;
use crate::control::Ink;
use crate::control::control;
use crate::elevation::Sunken;
use crate::elevation::above;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::whole;
use crate::text::text;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Role;
use crate::tokens::Space;
use crate::tokens::Type;

const CORNER: Radius = Radius::Content;

/// A card, built up by [`card`] or [`pressable_card`]; it becomes an [`Element`].
pub struct Card<'a, M> {
    look: Look,
    content: Element<'a, M>,
    height: Extent,
    on: Role,
    pressable: bool,
    on_press: Option<M>,
    focused: bool,
    pressed: bool,
    preview: Option<Preview>,
}

impl<M> std::fmt::Debug for Card<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Card")
            .field("height", &self.height)
            .field("on", &self.on)
            .field("pressable", &self.pressable)
            .finish_non_exhaustive()
    }
}

/// A card around `content`, as wide as its room and as tall as it holds, taking no input.
pub fn card<'a, M: 'a>(look: &Look, content: impl Into<Element<'a, M>>) -> Card<'a, M> {
    Card {
        look: *look,
        content: content.into(),
        height: Extent::Shrink,
        on: Role::Surface,
        pressable: false,
        on_press: None,
        focused: false,
        pressed: false,
        preview: None,
    }
}

/// A card that is one press target as a whole and holds no controls, sending `on_press`; without
/// one it is disabled, its fill and edge kept. `content` is drawn with the look it is given, which
/// dims what a disabled card holds.
pub fn pressable_card<'a, M: 'a>(
    look: &Look,
    on_press: Option<M>,
    content: impl FnOnce(&Look) -> Element<'a, M>,
) -> Card<'a, M> {
    let held = if on_press.is_some() {
        *look
    } else {
        look.faded(Opacity::DisabledContent.value())
    };
    Card {
        pressable: true,
        on_press,
        ..card(look, content(&held))
    }
}

impl<'a, M: Clone + 'a> Card<'a, M> {
    /// Its height: `Fill` stretches it to its row in a grid, so cards side by side end together.
    #[must_use]
    pub fn height(self, height: Extent) -> Self {
        Card { height, ..self }
    }

    /// The surface it sits on, a window's [`Role::Surface`] unless it says otherwise: its fill is
    /// one container role above.
    #[must_use]
    pub fn on(self, on: Role) -> Self {
        Card { on, ..self }
    }

    /// Whether the keyboard is on a pressable card.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Card { focused, ..self }
    }

    /// Whether Enter or Space holds a focused card down: its tube runs white-hot.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Card { pressed, ..self }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Card {
            preview: Some(preview),
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Card<'a, M>> for Element<'a, M> {
    fn from(card: Card<'a, M>) -> Self {
        let look = &card.look;
        let c = look.colors;
        let fill = above(card.on).of(&c);
        let edge = Sunken::SOFT.border(look, CORNER);
        let enabled = card.on_press.is_some();
        let live = card.pressable && enabled;
        let held = widget::container(card.content)
            .padding(Inset::all(Space::S16).padding())
            .width(Length::Fill)
            .height(card.height.length())
            .style(move |_theme| container::Style {
                background: (!live).then_some(Background::Color(fill)),
                border: edge,
                ..container::Style::default()
            });
        if !card.pressable {
            return probe::component("Card", ["", "", ""], Fixed::HOLDS, held);
        }
        let lit = card.focused && enabled;
        // Its fill is whichever container its host names, so the state layer over it is its step.
        let surface: Element<'a, M> = if live {
            control(look, held, CORNER, Ink::steady(c.on_surface))
                .fill(Fill::steady(fill, fill))
                .tinted()
                .focused(lit)
                .key_pressed(card.pressed && lit)
                .on_press_maybe(card.on_press)
                .pin(card.preview.map(Preview::pin))
                .into()
        } else {
            held.into()
        };
        let ringed = focus_ring(look, surface, CORNER, lit, Tone::Accent)
            .hot()
            .pressed(card.pressed && lit);
        probe::component("Card", ["", "", ""], Fixed::HOLDS, ringed)
    }
}

/// A card's header: `glyph`, when there is one, before `title` on its first line, and `subtitle`
/// under them from the card's padding. Both wrap.
pub fn card_header<'a, M: 'a>(
    look: &Look,
    glyph: Option<Icon>,
    title: impl Into<String>,
    subtitle: Option<String>,
) -> Element<'a, M> {
    let c = look.colors;
    let mut line = row(look, Space::S8).width(Extent::Fill);
    if let Some(glyph) = glyph {
        line = line.push(icon(look, glyph, Type::Subheading.icon(), c.on_surface));
    }
    let title = whole(look.scale, text(title.into(), Type::Subheading, c.on_surface));
    let line = line.push(widget::container(title).width(Length::Fill));
    let Some(subtitle) = subtitle else {
        return line.into();
    };
    stack(look, Space::S4)
        .width(Extent::Fill)
        .push(line)
        .push(text(subtitle, Type::Small, c.on_surface_variant))
        .into()
}

/// `bar` as it ends a card: its lead `Tonal`, and nothing hung past the card's padding.
pub fn card_actions<'a, M: Clone + 'a>(look: &Look, bar: ButtonBar<'a, M>) -> Element<'a, M> {
    bar.lead_as(Kind::Tonal).no_hang().view(look)
}
