//! Choice cards: one of a set to pick from, saying what each choice means.
//!
//! Picked as radios (one of the set) or as checkboxes (any of it), a card's mark at the end of its
//! title's first line is a radio's disc or a checkbox's box, lit, hovered and pressed with the
//! card, a checkbox's tick fading in and out with its box. Picked or pressed, its title and
//! symbol are the accent's words (`primary_lit`), fading over `short`, with the label glow round
//! them at night while the signs are on; its tube is cold, since the accent already means picked.
//! Disabled, it keeps its resting surface and its words, symbols and mark go grey, an lg card's
//! tile symbol and foot too.
//!
//! An lg card is a page's whole question: its symbol on an lg icon tile with the mark at the line's
//! end, its title in `heading` over its line in `body`, and what picking it brings at its foot.
//! Picked, it is lit as the neon is: the tube in `primary` inside its edge, glowing near and far at
//! night, its tile tinted and glowing far, its symbol, its title and its box glowing near, its
//! foot's symbols lit and its fill touched with the accent, each as far as its light; it strikes
//! on through `neon.strike` over `strike` (over `short`, without the flicker; at once with reduce
//! motion) and goes out over `short`.
//!
//! # Owns
//!
//! - [`choice_card`], built up with [`ChoiceCard`], its [`Picks`] and [`ChoiceSize`], and
//!   [`choice_group`], a set of them.
//!
//! # Not here
//!
//! - Which card is picked, and which has the keyboard: the app.

mod light;

use iced::Background;
use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::container;

use self::light::lit_card;
use crate::color;
use crate::component::button::Preview;
use crate::component::check::box_fading;
use crate::component::check::disc_alone;
use crate::component::icon_tile::TileSize;
use crate::component::icon_tile::icon_tile;
use crate::control::Ink;
use crate::control::control;
use crate::elevation::Sunken;
use crate::elevation::above;
use crate::focus;
use crate::focus::ContentGlow;
use crate::focus::Drawn;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::focus::lit_content;
use crate::grid::Grid;
use crate::icon;
use crate::icon::Icon;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::fill;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::probe::Tag;
use crate::text;
use crate::text::inked_filling;
use crate::tokens;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Role;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

const CORNER: Radius = Radius::Content;

/// How a set of choice cards is picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Picks {
    /// Exactly one, as radios: a disc.
    #[default]
    One,
    /// Any of them, as checkboxes: a box.
    Many,
}

/// A choice card's size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChoiceSize {
    /// Its symbol before its title: a set of options.
    #[default]
    Md,
    /// Its symbol on an lg icon tile above its title: a page's whole question.
    Lg,
}

/// A choice card, built up then drawn with [`ChoiceCard::view`].
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a card states apart: picked, its mark, disabled, focused, held and stretched each its own."
)]
pub struct ChoiceCard<M> {
    title: String,
    subtitle: Option<String>,
    glyph: Option<Icon>,
    picks: Picks,
    picked: bool,
    size: ChoiceSize,
    foot: Vec<(Icon, String)>,
    mark: bool,
    disabled: bool,
    focused: bool,
    key_pressed: bool,
    preview: Option<Preview>,
    on_pick: Option<M>,
    on: Role,
    stretch: bool,
}

/// A choice card reading `title`, one of a set picked as radios, not picked.
pub fn choice_card<M>(title: impl Into<String>) -> ChoiceCard<M> {
    ChoiceCard {
        title: title.into(),
        subtitle: None,
        glyph: None,
        picks: Picks::One,
        picked: false,
        size: ChoiceSize::Md,
        foot: Vec::new(),
        mark: true,
        disabled: false,
        focused: false,
        key_pressed: false,
        preview: None,
        on_pick: None,
        on: Role::Surface,
        stretch: false,
    }
}

impl<M: Clone> ChoiceCard<M> {
    /// A line under the title, wrapped to the room there is.
    #[must_use]
    pub fn subtitle(self, subtitle: impl Into<String>) -> Self {
        ChoiceCard {
            subtitle: Some(subtitle.into()),
            ..self
        }
    }

    /// Its symbol: before its title, or on an lg card's tile.
    #[must_use]
    pub fn glyph(self, glyph: Icon) -> Self {
        ChoiceCard {
            glyph: Some(glyph),
            ..self
        }
    }

    #[must_use]
    pub fn picks(self, picks: Picks) -> Self {
        ChoiceCard { picks, ..self }
    }

    #[must_use]
    pub fn picked(self, picked: bool) -> Self {
        ChoiceCard { picked, ..self }
    }

    #[must_use]
    pub fn size(self, size: ChoiceSize) -> Self {
        ChoiceCard { size, ..self }
    }

    /// An lg card's foot: what picking it brings, a line each, by its symbol and words.
    #[must_use]
    pub fn foot(self, foot: impl IntoIterator<Item = (Icon, String)>) -> Self {
        ChoiceCard {
            foot: foot.into_iter().collect(),
            ..self
        }
    }

    /// Whether it shows its disc or box: an lg card may go without, its light saying it is picked.
    #[must_use]
    pub fn mark(self, mark: bool) -> Self {
        ChoiceCard { mark, ..self }
    }

    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        ChoiceCard { disabled, ..self }
    }

    /// Whether the keyboard is on it.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        ChoiceCard { focused, ..self }
    }

    /// Whether Space or Enter holds it down while it is focused: its tube runs white-hot.
    #[must_use]
    pub fn key_pressed(self, pressed: bool) -> Self {
        ChoiceCard {
            key_pressed: pressed,
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        ChoiceCard {
            preview: Some(preview),
            ..self
        }
    }

    /// What a press sends: picking it, or turning it. Without one it takes no press.
    #[must_use]
    pub fn on_pick(self, message: M) -> Self {
        ChoiceCard {
            on_pick: Some(message),
            ..self
        }
    }

    /// The colour role of the surface it sits on, a window's unless it says otherwise.
    #[must_use]
    pub fn on(self, on: Role) -> Self {
        ChoiceCard { on, ..self }
    }

    pub fn view<'a>(self, look: &Look) -> Element<'a, M>
    where
        M: 'a,
    {
        let c = look.colors;
        let enabled = !self.disabled;
        let lit = self.focused && enabled;
        let lg = self.size == ChoiceSize::Lg;
        let held = self.held(look, enabled);
        let height = if self.stretch { Length::Fill } else { Length::Shrink };
        let padded = widget::container(held)
            .padding(Inset::all(Space::S16).padding())
            .width(Length::Fill)
            .height(height);
        let picked_ink = color::recipe(&c, look.mode, &tokens::PRIMARY_LIT);
        let face = control(look, padded, CORNER, Ink::steady(picked_ink))
            .checked(self.picked)
            .off_ink(Ink::steady(c.on_surface))
            .press_picks()
            .focused(lit)
            .key_pressed(self.key_pressed && lit)
            .on_press_maybe(self.on_pick.filter(|_| enabled))
            .enabled(enabled)
            .pin(self.preview.map(Preview::pin));
        let fill = above(self.on).of(&c);
        let edge = Sunken::SOFT.border(look, CORNER);
        // An lg card's light draws its fill, touched with the accent as it is lit.
        let surface = widget::container(face)
            .width(Length::Fill)
            .height(height)
            .style(move |_theme| container::Style {
                background: (!lg).then_some(Background::Color(fill)),
                border: edge,
                ..container::Style::default()
            });
        let surface: Element<'a, M> = if lg {
            lit_card(look, surface, fill, self.picked && enabled, self.stretch)
        } else {
            surface.into()
        };
        let ringed = focus_ring(look, surface, CORNER, lit, Tone::Cold)
            .hot()
            .pressed(self.key_pressed && lit);
        let variant = if lg { "Lg" } else { "" };
        probe::component("ChoiceCard", [variant, "", ""], Fixed::HOLDS, ringed)
    }

    /// What the card holds, inside its padding: an lg card's tile, words and foot, or a md card's
    /// header.
    fn held<'a>(&self, look: &Look, enabled: bool) -> Element<'a, M>
    where
        M: 'a,
    {
        let c = look.colors;
        let grey = color::alpha(c.on_surface, Opacity::DisabledContent.value());
        let lg = self.size == ChoiceSize::Lg;
        let subtitle_ink = if enabled { c.on_surface_variant } else { grey };
        let glowing = |content: Element<'a, M>, drawn: Drawn, which: ContentGlow| -> Element<'a, M> {
            lit_content(look, content, drawn, self.picked && enabled, Tone::Accent, which).into()
        };
        let mark = self.mark.then(|| self.mark_slot(look, enabled));
        if lg {
            // Its tile lights as far as the card does; disabled, its symbol is grey.
            let badge = icon_tile(self.glyph.unwrap_or(Icon::Check), TileSize::Lg);
            let badge = if enabled { badge.lit() } else { badge.disabled() };
            let lead = row(look, Gap::NONE).width(Extent::Fill).push(badge.view(look));
            let lead = match mark {
                Some(mark) => lead.push(fill()).push(mark),
                None => lead,
            };
            let title = lit_content(
                look,
                inked_filling(self.title.clone(), Type::Heading),
                Drawn::Wrapped(self.title.clone(), Type::Heading),
                true,
                Tone::Accent,
                ContentGlow::Near,
            )
            .follows_surface();
            let mut named = stack(look, Space::S4).width(Extent::Fill).push(title);
            if let Some(subtitle) = self.subtitle.clone() {
                named = named.push(filling_text(subtitle, Type::Body, subtitle_ink));
            }
            let mut parts = stack(look, Space::S16)
                .width(Extent::Fill)
                .height(Extent::Fill)
                .push(lead)
                .push(named);
            if !self.foot.is_empty() {
                // Each line's symbol lights as far as the card does, mixed as it is drawn; grey
                // with the rest of the card when it is disabled.
                let lit_ink = move |_: &iced::Theme| container::Style {
                    text_color: Some(if enabled {
                        color::mix(c.on_surface_variant, c.primary, focus::surface_light())
                    } else {
                        grey
                    }),
                    ..container::Style::default()
                };
                let lines = self.foot.iter().map(|(glyph, words)| {
                    let symbol = widget::container(icon::inked(look, *glyph, Type::Small.icon())).style(lit_ink);
                    row(look, Space::S8)
                        .center()
                        .push(symbol)
                        .push(text::text(words.clone(), Type::Small, subtitle_ink))
                        .into()
                });
                parts = parts
                    .push(probe::probe(
                        Tag::Spacer { fill: true },
                        widget::Space::new().width(Length::Fill).height(Length::Fill),
                    ))
                    .push(stack(look, Space::S8).width(Extent::Fill).extend(lines));
            }
            parts.into()
        } else {
            let mut line = row(look, Space::S8).width(Extent::Fill);
            if let Some(glyph) = self.glyph {
                let size = Type::Subheading.icon();
                line = line.push(glowing(
                    icon::inked(look, glyph, size),
                    Drawn::Symbol(glyph, size),
                    ContentGlow::Label,
                ));
            }
            line = line.push(glowing(
                inked_filling(self.title.clone(), Type::Subheading),
                Drawn::Wrapped(self.title.clone(), Type::Subheading),
                ContentGlow::Label,
            ));
            if let Some(mark) = mark {
                line = line.push(mark);
            }
            let header: Element<'a, M> = match self.subtitle.clone() {
                Some(subtitle) => stack(look, Space::S4)
                    .width(Extent::Fill)
                    .push(line)
                    .push(filling_text(subtitle, Type::Small, subtitle_ink))
                    .into(),
                None => line.into(),
            };
            stack(look, Space::S16).width(Extent::Fill).push(header).into()
        }
    }

    /// The mark's slot: the title's first line, the disc or box centred on it on a whole device
    /// pixel, `size.check` wide.
    fn mark_slot<'a>(&self, look: &Look, enabled: bool) -> Element<'a, M>
    where
        M: 'a,
    {
        let mark = match self.picks {
            Picks::One => disc_alone(look, self.picked, enabled),
            Picks::Many => box_fading(look, self.picked, enabled),
        };
        // Lit, hovered and pressed with the card, as its own box would be.
        let mark = mark.follows().focused(self.focused && enabled);
        let corner = match self.picks {
            Picks::One => Radius::Full,
            Picks::Many => Radius::Small,
        };
        // An lg card's box glows near as far as the card is lit.
        let mark: Element<'a, M> = if self.size == ChoiceSize::Lg {
            lit_content(look, mark, Drawn::Box(corner), true, Tone::Accent, ContentGlow::Near)
                .follows_surface()
                .into()
        } else {
            mark.into()
        };
        let line = f32::from(Type::Subheading.line());
        let side = f32::from(Size::Check.px());
        let down = look.scale.centre(line - side);
        widget::container(widget::column![widget::Space::new().height(down), mark])
            .width(side)
            .height(line)
            .into()
    }
}

/// `words` in `style`, wrapped, as wide as their row.
fn filling_text<'a, M: 'a>(words: String, style: Type, color: iced::Color) -> Element<'a, M> {
    text::aligned(words, style, color, iced::alignment::Horizontal::Left, Length::Fill)
}

/// `cards` as one set, `columns` across `space.s16` apart, each column a whole-pixel share of the
/// room and the cards of a row one height.
pub fn choice_group<'a, M: Clone + 'a>(
    look: &Look,
    columns: u16,
    cards: impl IntoIterator<Item = ChoiceCard<M>>,
) -> Element<'a, M> {
    let weights = vec![1; usize::from(columns.max(1))];
    Grid::new(&weights, Space::S16, look.scale)
        .extend(
            cards
                .into_iter()
                .map(|card| ChoiceCard { stretch: true, ..card }.view(look)),
        )
        .into()
}

#[cfg(test)]
mod tests;
