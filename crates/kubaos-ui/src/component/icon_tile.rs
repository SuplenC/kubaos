//! Icon tiles: what an app or a sender looks like in a row.
//!
//! An icon tile is a symbol, an app's initial or a picture on a tinted rounded square of one size,
//! so a list of apps reads as one set whatever each vendor drew, and a row with no picture keeps
//! the room a picture would take.
//!
//! # Owns
//!
//! - [`icon_tile`] and [`initial_tile`], built up with [`IconTile`], and its [`TileSize`].
//!
//! # Not here
//!
//! - A picture in a box of an aspect ratio: [`crate::component::media`]. What is new about it, over
//!   its corner: [`crate::component::badge`].

use iced::Background;
use iced::Border;
use iced::Color;
use iced::ContentFit;
use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::container;
use iced::widget::image;
use iced::widget::svg;

use self::drawing::Source;
use crate::color;
use crate::focus;
use crate::focus::ContentGlow;
use crate::focus::Drawn;
use crate::focus::Tone;
use crate::focus::lit_content;
use crate::icon::Icon;
use crate::icon::icon;
use crate::icon::inked;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::probe::Tag;
use crate::snap::centre;
use crate::tokens;
use crate::tokens::IconSize;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Type;

mod drawing;
pub(crate) mod initial;

/// An icon tile's corner: the control's, the shape of what it sits in.
const CORNER: Radius = Radius::Control;

/// How big an icon tile is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileSize {
    /// 32, a small control: beside one line.
    Sm,
    /// 40, a regular control: beside a title over a subtitle.
    Md,
    /// 48, a large control: the one thing a view is about, over its `headline` name (a network
    /// or a device being connected).
    Lg,
}

impl TileSize {
    pub const ALL: [TileSize; 3] = [TileSize::Sm, TileSize::Md, TileSize::Lg];

    /// The size's name in the spec.
    pub fn name(self) -> &'static str {
        match self {
            TileSize::Sm => "Sm",
            TileSize::Md => "Md",
            TileSize::Lg => "Lg",
        }
    }

    /// The tile's side.
    pub fn side(self) -> Size {
        match self {
            TileSize::Sm => Size::ControlSm,
            TileSize::Md => Size::ControlMd,
            TileSize::Lg => Size::ControlLg,
        }
    }

    /// The symbol inside it: the icon of the text it sits beside.
    pub fn icon(self) -> IconSize {
        match self {
            TileSize::Sm => Type::Body.icon(),
            TileSize::Md => tokens::TWO_LINE_ICON,
            TileSize::Lg => Type::Headline.icon(),
        }
    }

    /// The style an initial takes in the symbol's place: the one whose icon is the symbol's box,
    /// so its line is that box.
    pub fn initial(self) -> Type {
        match self {
            TileSize::Sm => Type::BodyStrong,
            TileSize::Md => Type::Subheading,
            TileSize::Lg => Type::Headline,
        }
    }
}

/// What a tile shows while it has no picture.
#[derive(Debug, Clone)]
enum Mark {
    /// A symbol: an Item's, or the one an app names.
    Symbol(Icon),
    /// An app's initial, for an app that names no symbol: the first character of its name,
    /// upper-cased.
    Initial(String),
}

/// What a tile shows.
#[derive(Debug, Clone)]
enum Face {
    /// An app's icon, filling the tile or sitting inside it as what it draws asks.
    Icon(Source),
    /// A photo (a notification's image, a person), covering the whole tile.
    Photo(image::Handle),
}

/// An icon tile showing a symbol or an initial until it has a picture, built up then drawn with
/// [`IconTile::view`].
#[derive(Debug, Clone)]
pub struct IconTile {
    mark: Mark,
    size: TileSize,
    face: Option<Face>,
    tint: Tint,
}

/// What a tile's fill and mark are drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tint {
    /// The highest container, its mark in `on_surface_variant`.
    Plain,
    /// The error colour.
    Danger,
    /// Its mark in the accent.
    Accent,
    /// Stepped off a dialog's glass.
    OnDialog,
    /// Lit with what it stands for: the accent's tint over the highest container, its mark in the
    /// accent.
    Lit,
    /// The highest container, its mark grey: the tile of a disabled lg choice card.
    Disabled,
}

/// A `size` tile showing `glyph` on the highest container, which reads on a list, a card and a
/// selected row alike: an Item's symbol, or the placeholder
/// a row shows where it has no picture of its own.
#[must_use]
pub fn icon_tile(glyph: Icon, size: TileSize) -> IconTile {
    IconTile {
        mark: Mark::Symbol(glyph),
        size,
        face: None,
        tint: Tint::Plain,
    }
}

/// A `size` tile showing the initial of `name`, an app that names no symbol, until it has a
/// picture: the first character of the name, upper-cased, in the symbol's place and colour.
#[must_use]
pub fn initial_tile(name: impl AsRef<str>, size: TileSize) -> IconTile {
    IconTile {
        mark: Mark::Initial(initial::initial(name.as_ref())),
        size,
        face: None,
        tint: Tint::Plain,
    }
}

/// Half of `spare` device pixels, a tie going up, as CSS's `round(nearest)` does in the mockup: an
/// odd one goes before what is centred.
fn half_up(spare: f32) -> f32 {
    (spare / 2.0 + 0.5).floor()
}

/// The initial of `name` in `ink` where a 16 symbol would stand, for an app with no icon of its
/// own: a menu item's.
pub(crate) fn small_initial<'a, M: 'a>(look: &Look, name: &str, ink: Color) -> Element<'a, M> {
    let side = f32::from(IconSize::S16.px());
    let letter = initial::painted(initial::initial(name), Type::Label, ink, look.scale);
    probe::probe(Tag::Icon("initial"), widget::container(letter).width(side).height(side))
}

impl IconTile {
    /// An app's icon in place of the symbol or the initial: a plate fills the tile, cut by its
    /// corners, and a shape sits inside it. The symbol or the initial stays while there is none, or
    /// where it can't be read.
    #[must_use]
    pub fn picture(self, picture: Option<image::Handle>) -> Self {
        IconTile {
            face: picture.map(Source::Raster).map(Face::Icon).or(self.face),
            ..self
        }
    }

    /// [`IconTile::picture`], for an icon drawn as an SVG.
    #[must_use]
    pub fn drawing(self, drawing: Option<svg::Handle>) -> Self {
        IconTile {
            face: drawing.map(Source::Vector).map(Face::Icon).or(self.face),
            ..self
        }
    }

    /// A photo in place of the symbol or the initial, covering the tile; either stays while there
    /// is none.
    #[must_use]
    pub fn photo(self, photo: Option<image::Handle>) -> Self {
        IconTile {
            face: photo.map(Face::Photo).or(self.face),
            ..self
        }
    }

    /// On the error colour: a critical notification's.
    #[must_use]
    pub fn danger(self) -> Self {
        IconTile {
            tint: Tint::Danger,
            ..self
        }
    }

    /// Its symbol in the accent: the one of a list that comes first, as the default keyboard
    /// layout's star.
    #[must_use]
    pub fn accent(self) -> Self {
        IconTile {
            tint: Tint::Accent,
            ..self
        }
    }

    /// Lit with the picked lg choice card it leads: the accent at `opacity.tint` over its fill,
    /// its symbol in the accent, glowing near, each as far as the card's light
    /// ([`focus::surface_light`]).
    #[must_use]
    pub(crate) fn lit(self) -> Self {
        IconTile {
            tint: Tint::Lit,
            ..self
        }
    }

    /// Greyed with the disabled lg choice card it leads: its symbol `on_surface` at
    /// `opacity.disabled_content`, as the card's words and foot are.
    #[must_use]
    pub(crate) fn disabled(self) -> Self {
        IconTile {
            tint: Tint::Disabled,
            ..self
        }
    }

    /// On a dialog, who asks: the dialog's glass is the highest container at night, so the tile
    /// steps down to `surface_container` there; by day the glass is a step from the tile's own
    /// fill, too close to read, so the tile is `outline_variant` with its symbol or initial in
    /// `on_surface`.
    #[must_use]
    pub fn on_dialog(self) -> Self {
        IconTile {
            tint: Tint::OnDialog,
            ..self
        }
    }

    pub fn view<'a, M: 'a>(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let lit = self.tint == Tint::Lit;
        let (tint, ink) = match (self.tint, look.mode) {
            (Tint::Danger, _) => (c.error, c.on_error),
            (Tint::OnDialog, Mode::Dark) => (c.surface_container, c.on_surface_variant),
            (Tint::OnDialog, Mode::Light) => (c.outline_variant, c.on_surface),
            (Tint::Accent, _) => (c.surface_container_highest, c.primary),
            (Tint::Lit, _) => (
                color::mix(c.surface_container_highest, c.primary, Opacity::Tint.value()),
                c.primary,
            ),
            (Tint::Plain, _) => (c.surface_container_highest, c.on_surface_variant),
            (Tint::Disabled, _) => (
                c.surface_container_highest,
                color::alpha(c.on_surface, Opacity::DisabledContent.value()),
            ),
        };
        let side = f32::from(self.size.side().px());
        let corner = radius(CORNER);
        let shown = color::fade(&c);
        let initials = matches!(self.mark, Mark::Initial(_));
        let covering = match self.face {
            Some(Face::Icon(source)) => drawing::laid(&source, self.size, look.scale),
            Some(Face::Photo(photo)) => Some(photo),
            None => None,
        };
        let inside: Element<'a, M> = match (covering, self.mark) {
            (Some(picture), _) => widget::image(picture)
                .content_fit(ContentFit::Cover)
                .width(Length::Fill)
                .height(Length::Fill)
                .border_radius(corner)
                .opacity(shown)
                .into(),
            (None, Mark::Symbol(glyph)) if lit => {
                let symbol = self.size.icon();
                let glowing = lit_content(
                    look,
                    inked(look, glyph, symbol),
                    Drawn::Symbol(glyph, symbol),
                    true,
                    Tone::Accent,
                    ContentGlow::Near,
                );
                centre(look.scale, glowing.follows_surface())
            }
            (None, Mark::Symbol(glyph)) => centre(look.scale, icon(look, glyph, self.size.icon(), ink)),
            (None, Mark::Initial(letter)) => initial::letter(letter, self.size.initial(), ink, look.scale),
        };
        let tile = widget::container(inside).width(side).height(side).style(move |_theme| {
            // A lit tile's colours are mixed as it is drawn, from the light round it.
            let (tint, ink) = if lit {
                let light = focus::surface_light();
                (
                    color::mix(c.surface_container_highest, tint, light),
                    color::mix(c.on_surface_variant, ink, light),
                )
            } else {
                (tint, ink)
            };
            container::Style {
                background: Some(Background::Color(tint)),
                border: Border::default().rounded(corner),
                text_color: Some(ink),
                ..container::Style::default()
            }
        });
        let variant = if initials { "initials" } else { "" };
        probe::component("IconTile", [self.size.name(), variant, ""], Fixed::BOTH, tile)
    }
}

#[cfg(test)]
mod tests;
