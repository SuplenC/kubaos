//! A picture to pick: a wallpaper in Kōbō's grid or the shell's picker.
//!
//! The picture covers the whole tile, edge to edge in the tile's own rounded shape, with no frame
//! round it, so it shows as large as the tile allows. What is picked shows by the accent's line
//! inside its edge and a mark over the picture (a check, "Current"), which each use names; the name
//! sits under the picture or over its foot.
//!
//! # Owns
//!
//! - [`picture_choice`], the tile, and [`NamePlace`].
//!
//! # Not here
//!
//! - Reserving the picture's box before it loads: [`crate::component::media`], which the tile is
//!   built on.

use iced::Background;
use iced::Border;
use iced::Element;
use iced::Gradient;
use iced::Length;
use iced::Radians;
use iced::alignment;
use iced::gradient::Linear;
use iced::widget;
use iced::widget::container;

use crate::color;
use crate::component::button::Preview;
use crate::component::chip::ChipKind;
use crate::component::chip::chip;
use crate::component::media::Aspect;
use crate::component::media::Picture;
use crate::component::media::media;
use crate::control::Ink;
use crate::control::control;
use crate::fade::Timing;
use crate::fade::fading;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::icon::Icon;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::snap;
use crate::text::inked_line;
use crate::text::line;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Space;
use crate::tokens::Type;

/// The tile's corner: something you click.
const CORNER: Radius = Radius::Control;

/// How its mark comes and goes as it is picked and unpicked, with the line and the name's colour.
const PICKS: Timing = Timing {
    comes: (Duration::Short, Easing::Standard),
    goes: (Duration::Short, Easing::Standard),
};

/// Where a picture's name sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamePlace {
    /// Under the picture, 8 below it: a picker whose pictures are the point.
    Under,
    /// Over the picture's foot, on a scrim that darkens toward it: a grid that wants each tile
    /// no taller than its picture.
    Over,
}

/// A picture to pick, named `name`: [`picture_choice`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a tile states apart: picked and disabled by the app, focused and pressed each frame."
)]
#[derive(Debug)]
pub struct PictureChoice<'a, M> {
    picture: Picture,
    aspect: Aspect,
    name: String,
    place: NamePlace,
    picked: bool,
    mark: Option<(Icon, String)>,
    badge: Option<(Icon, String)>,
    _words: std::marker::PhantomData<&'a ()>,
    focused: bool,
    pressed: bool,
    disabled: bool,
    on_press: Option<M>,
    preview: Option<Preview>,
}

/// `picture` (or its placeholder until it loads) as a tile to pick, at `aspect`, named `name`
/// under it. Picked, its mark shows and the accent's line burns inside its edge; where the keyboard
/// is the cold tube takes that line's place, since the accent already means picked.
pub fn picture_choice<'a, M>(
    picture: impl Into<Picture>,
    aspect: Aspect,
    name: impl Into<String>,
) -> PictureChoice<'a, M> {
    PictureChoice {
        picture: picture.into(),
        aspect,
        name: name.into(),
        place: NamePlace::Under,
        picked: false,
        mark: None,
        badge: None,
        focused: false,
        pressed: false,
        disabled: false,
        on_press: None,
        preview: None,
        _words: std::marker::PhantomData,
    }
}

impl<'a, M: Clone + 'a> PictureChoice<'a, M> {
    /// Where the name sits.
    #[must_use]
    pub fn name(self, place: NamePlace) -> Self {
        PictureChoice { place, ..self }
    }

    /// Whether it is picked.
    #[must_use]
    pub fn picked(self, picked: bool) -> Self {
        PictureChoice { picked, ..self }
    }

    /// What says it is picked, over the picture's top right corner while it is: a check, "Current".
    #[must_use]
    pub fn mark(self, glyph: Icon, label: impl Into<String>) -> Self {
        PictureChoice {
            mark: Some((glyph, label.into())),
            ..self
        }
    }

    /// A fact about the picture whatever its state, over its top left corner: "Video".
    #[must_use]
    pub fn badge(self, glyph: Icon, label: impl Into<String>) -> Self {
        PictureChoice {
            badge: Some((glyph, label.into())),
            ..self
        }
    }

    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        PictureChoice { focused, ..self }
    }

    /// Whether it can't be picked now: the picture at the disabled opacity (its placeholder the
    /// disabled container), its name and chips dimmed, no tube, and no press or hover.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        PictureChoice { disabled, ..self }
    }

    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        PictureChoice {
            on_press: Some(message),
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        PictureChoice {
            preview: Some(preview),
            ..self
        }
    }

    /// Whether a key holds it down: Enter or Space on it while it is lit, whose glow swells.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        PictureChoice { pressed, ..self }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let corner = radius(CORNER);
        let enabled = self.on_press.is_some() && !self.disabled;
        let mut over: Vec<Element<'a, M>> = Vec::new();
        if self.place == NamePlace::Over {
            // A disabled picture's foot and name fade with it.
            let shown = if self.disabled {
                Opacity::DisabledContent.value()
            } else {
                1.0
            };
            // Over a photo the name is always light on a dark foot, whatever the mode: the
            // scrim's colour at the backdrop's opacity, from nothing 40% down the tile.
            let foot = color::alpha(c.scrim, Opacity::Backdrop.value() * shown);
            let scrim = Linear::new(Radians(std::f32::consts::PI))
                .add_stop(0.4, color::alpha(foot, 0.0))
                .add_stop(1.0, foot);
            over.push(
                widget::container(widget::Space::new())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_theme| container::Style {
                        background: Some(Background::Gradient(Gradient::Linear(scrim))),
                        border: Border::default().rounded(corner),
                        ..container::Style::default()
                    })
                    .into(),
            );
            let light = color::alpha(color::rgb(tokens::DARK.on_surface), shown);
            over.push(
                widget::container(snap(look.scale, line(self.name.clone(), Type::Small, light)))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Inset::all(Space::S12).padding())
                    .align_y(alignment::Vertical::Bottom)
                    .into(),
            );
        }
        if let Some((glyph, label)) = self.badge {
            let badge = chip(ChipKind::Neutral, label).icon(glyph).disabled(self.disabled);
            over.push(in_corner(badge.view(look), alignment::Horizontal::Left));
        }
        if let Some((glyph, label)) = self.mark {
            let mark = chip(ChipKind::Selected, label).icon(glyph).disabled(self.disabled);
            let mark = fading(look, mark.view(look), self.picked, PICKS);
            over.push(in_corner(mark.into(), alignment::Horizontal::Right));
        }
        // The control lies over the picture and draws its state layer under what it holds: a
        // picture has no surface to lighten, and the words on it stay as bright as they were.
        let held = widget::Stack::with_children(over)
            .width(Length::Fill)
            .height(Length::Fill);
        let pressable = control(look, held, CORNER, Ink::steady(c.on_surface))
            .key_pressed(self.pressed)
            .focused(self.focused)
            .on_press_maybe(self.on_press.filter(|_| enabled))
            .pin(self.preview.map(Preview::pin));
        let tile = widget::stack![
            media(look, self.picture, self.aspect, CORNER).dimmed(self.disabled),
            pressable
        ]
        .width(Length::Fill);
        // The accent's line says picked, and where the keyboard is the cold tube takes its place,
        // since the accent already means picked.
        let lit = self.focused && !self.disabled;
        let picked = focus_ring(look, tile, CORNER, self.picked && !self.disabled && !lit, Tone::Accent);
        let ringed = focus_ring(look, picked, CORNER, lit, Tone::Cold)
            .hot()
            .pressed(self.pressed);
        let mut column = widget::Column::new()
            .spacing(Gap::from(Space::S8).px())
            .width(Length::Fill)
            .push(ringed);
        if self.place == NamePlace::Under {
            // Its colour fades with the pick, as the control's ink does, whose press is the tile's.
            let name = control(
                look,
                snap(look.scale, inked_line(self.name, Type::Small)),
                CORNER,
                Ink::steady(c.on_surface),
            )
            .off_ink(Ink::steady(c.on_surface_variant))
            .checked(self.picked)
            .enabled(!self.disabled)
            .part();
            column = column.push(name);
        }
        let place = match self.place {
            NamePlace::Under => "name-under",
            NamePlace::Over => "name-over",
        };
        probe::component("PictureChoice", [place, "", ""], Fixed::HOLDS, column)
    }
}

/// `chip` [`Space::S8`] in from the picture's top corner on `side`.
fn in_corner<'a, M: 'a>(chip: Element<'a, M>, side: alignment::Horizontal) -> Element<'a, M> {
    widget::container(chip)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Inset::all(Space::S8).padding())
        .align_x(side)
        .into()
}

#[cfg(test)]
mod tests;
