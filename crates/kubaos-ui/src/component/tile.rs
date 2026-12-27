//! Tiles: a quick toggle with a symbol, a title and a status line, as the control center's Wi-Fi
//! and Bluetooth are. On, it fills with the accent. A tile with more behind it ends in a detail
//! arrow, which opens it.
//!
//! # Owns
//!
//! - [`tile`], built up with [`Tile`].
//!
//! # Not here
//!
//! - A row of a list, which is picked rather than toggled: [`crate::component::list`].

use iced::Element;
use iced::Length;
use iced::widget;

use crate::color;
use crate::component::button::Preview;
use crate::control::Control;
use crate::control::Fill;
use crate::control::Ink;
use crate::control::control;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::icon::Icon;
use crate::icon::inked;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::centre;
use crate::snap::placed;
use crate::snap::whole;
use crate::text::inked_line;
use crate::tokens;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// A tile is clicked, so it takes the control's corners.
const CORNER: Radius = Radius::Control;

/// A tile reading `title`, built up then drawn with [`Tile::view`].
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a tile states apart: on by its setting, its keyboard and its arrow's each frame."
)]
pub struct Tile<M> {
    glyph: Icon,
    title: String,
    subtitle: Option<String>,
    checked: bool,
    on_press: Option<M>,
    on_detail: Option<M>,
    focused: bool,
    pressed: bool,
    detail_focused: bool,
    preview: Option<Preview>,
    detail_preview: Option<Preview>,
}

/// A tile showing `glyph` and `title`, off. It is as tall as a two-line row, its title and its
/// status line one line each, ending in an ellipsis where they don't fit; without a status line
/// the title is centred alone.
pub fn tile<M>(glyph: Icon, title: impl Into<String>) -> Tile<M> {
    Tile {
        glyph,
        title: title.into(),
        subtitle: None,
        checked: false,
        on_press: None,
        on_detail: None,
        focused: false,
        pressed: false,
        detail_focused: false,
        preview: None,
        detail_preview: None,
    }
}

impl<M: Clone> Tile<M> {
    /// The status line under the title: the network, "Off", "2 connected".
    #[must_use]
    pub fn subtitle(self, subtitle: impl Into<String>) -> Self {
        Tile {
            subtitle: Some(subtitle.into()),
            ..self
        }
    }

    /// Whether it is on.
    #[must_use]
    pub fn checked(self, checked: bool) -> Self {
        Tile { checked, ..self }
    }

    /// What a press on the tile toggles; a tile without one is disabled.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Tile {
            on_press: Some(message),
            ..self
        }
    }

    /// The detail arrow at the tile's end, and what it opens: the tile's list or settings.
    #[must_use]
    pub fn on_detail(self, message: M) -> Self {
        Tile {
            on_detail: Some(message),
            ..self
        }
    }

    /// Whether the keyboard is on it: its line lights inside its edge.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Tile { focused, ..self }
    }

    /// Whether Enter or Space holds a focused tile down.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Tile { pressed, ..self }
    }

    /// Whether the keyboard is on its detail arrow, which then draws a tube of its own.
    #[must_use]
    pub fn detail_focused(self, focused: bool) -> Self {
        Tile {
            detail_focused: focused,
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Tile {
            preview: Some(preview),
            ..self
        }
    }

    /// Its detail arrow shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn detail_preview(self, preview: Preview) -> Self {
        Tile {
            detail_preview: Some(preview),
            ..self
        }
    }

    pub fn view<'a>(self, look: &Look) -> Element<'a, M>
    where
        M: 'a,
    {
        let c = look.colors;
        let recipe = |r: &tokens::Recipe| color::recipe(&c, look.mode, r);
        let enabled = self.on_press.is_some();
        let lit = self.focused && enabled;
        let on_ink = Ink {
            rest: recipe(&tokens::ON_PRIMARY_FILL),
            lit: recipe(&tokens::ON_PRIMARY_FILL_LIT),
            lit_off: recipe(&tokens::ON_PRIMARY_FILL),
        };
        // The symbol, the status line and the arrow: on, as the title; off, quieter than it.
        let checked = self.checked;
        let muted = |content: Element<'a, M>| -> Control<'a, M> {
            control(look, whole(look.scale, content), CORNER, on_ink)
                .checked(checked)
                .off_ink(Ink::steady(c.on_surface_variant))
                .focused(lit)
                .enabled(enabled)
                .part()
        };
        let mut words = stack(look, Space::S4)
            .width(Extent::Fill)
            .push(inked_line(self.title, Type::BodyStrong));
        let alone = self.subtitle.is_none();
        if let Some(subtitle) = self.subtitle {
            words = words.push(muted(inked_line(subtitle, Type::Small)));
        }
        let parts = row(look, Space::S12)
            .center()
            .width(Extent::Fill)
            .push(muted(inked(look, self.glyph, Type::BodyStrong.icon())))
            .push(words);
        let detail = self.on_detail.is_some();
        // The words end before the arrow and its inset, or at the tile's own inset.
        let inset = Inset::x(Space::S12).padding();
        let end = if detail {
            inset.right * 2.0 + f32::from(Size::ControlSm.px())
        } else {
            inset.right
        };
        let height = Length::Fixed(f32::from(Size::RowTwoLine.px()));
        let body = widget::container(parts)
            .center_y(height)
            .padding(iced::Padding { right: end, ..inset });
        let mut content: Element<'a, M> = placed(look.scale, body);
        if let Some(message) = self.on_detail {
            // Over the words, not among them: the tile's control gives way to it under the
            // pointer, so only the arrow's own state layer shows there.
            let arrow = arrow(
                look,
                enabled.then_some(message),
                self.detail_focused && enabled,
                self.detail_preview,
            );
            let over = widget::container(centre(look.scale, muted(arrow)))
                .width(inset.right * 2.0 + f32::from(Size::ControlSm.px()))
                .height(height);
            content = widget::Stack::with_children([content, widget::container(over).align_right(Length::Fill).into()])
                .into();
        }
        let pressable = control(look, content, CORNER, on_ink)
            .fill(Fill::steady(
                recipe(&tokens::PRIMARY_FILL),
                recipe(&tokens::PRIMARY_FILL_PRESSED),
            ))
            .off_fill(Fill {
                rest: c.surface_container_high,
                lit: c.surface_container_highest,
                lit_off: c.surface_container_highest,
                pressed: c.surface_container_highest,
            })
            .off_ink(Ink::steady(c.on_surface))
            .checked(checked)
            .focused(lit)
            .key_pressed(self.pressed && lit)
            .on_press_maybe(self.on_press)
            .pin(self.preview.map(Preview::pin));
        let view: Element<'a, M> = focus_ring(look, pressable, CORNER, lit, Tone::Accent)
            .filled(checked)
            .line(recipe(&tokens::PRIMARY_FILL_LINE), recipe(&tokens::PRIMARY_FILL_GLASS))
            .pressed(self.pressed && lit)
            .into();
        probe::component(
            "Tile",
            [if detail { "detail" } else { "" }, if alone { "alone" } else { "" }, ""],
            Fixed::HEIGHT,
            view,
        )
    }
}

/// The detail arrow: a small control that stays quiet, a circle with no fill, in the colour of the
/// tile's symbol.
fn arrow<'a, M: Clone + 'a>(
    look: &Look,
    message: Option<M>,
    focused: bool,
    preview: Option<Preview>,
) -> Element<'a, M> {
    let side = f32::from(Size::ControlSm.px());
    let chevron = widget::container(centre(
        look.scale,
        inked(look, Icon::ChevronRight, Type::ButtonSmall.icon()),
    ))
    .width(side)
    .height(side);
    let pressable = control(look, chevron, Radius::Full, Ink::steady(look.colors.on_surface_variant))
        .inherits_ink()
        .focused(focused)
        .on_press_maybe(message)
        .pin(preview.map(Preview::pin));
    let ringed = focus_ring(look, pressable, Radius::Full, focused, Tone::Accent).hot();
    probe::component("IconButton", ["Text", "Sm", ""], Fixed::BOTH, ringed)
}

#[cfg(test)]
mod tests;
