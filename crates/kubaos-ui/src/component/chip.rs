//! Chips: a short fact or a pick, at the control radius, which on a chip's 24 is a pill.
//!
//! A plain chip is a fact, its kind's colours at rest. A pressable one is a control in the state
//! model ([`crate::control`]): focused from the keyboard it lights in its kind's tone, hovered and
//! pressed it is quiet, and its close button is a control of its own.
//!
//! # Owns
//!
//! - [`chip`], built up with [`Chip`], and its [`ChipKind`].
//!
//! # Not here
//!
//! - A chip in a list row: [`crate::component::list`]. The line and the glow: [`crate::focus`].

use iced::Background;
use iced::Border;
use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::container;
use iced::widget::text::Fragment;
use iced::widget::text::IntoFragment;

use crate::color;
use crate::component::button::Preview;
use crate::component::hint::hint;
use crate::control::Fill;
use crate::control::Ink;
use crate::control::control;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::icon::Icon;
use crate::icon::inked;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::row;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::text;
use crate::tokens;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// What a chip says about its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    /// A plain fact: a layout, a file's type.
    Neutral,
    /// One of several picks that is on, at full colour lit or not.
    Selected,
    /// A tag that matters: Recommended, Default.
    Accent,
    /// The cold accent, rarely: a demo, a preview.
    Cold,
    /// A fact to mind: apps that won't quit.
    Warning,
    /// The accent's own fill, unlit at night: an action among states, Reboot beside Done.
    Filled,
}

impl ChipKind {
    pub const ALL: [ChipKind; 6] = [
        ChipKind::Neutral,
        ChipKind::Selected,
        ChipKind::Accent,
        ChipKind::Cold,
        ChipKind::Warning,
        ChipKind::Filled,
    ];

    /// The kind's name in the spec.
    pub fn name(self) -> &'static str {
        match self {
            ChipKind::Neutral => "Neutral",
            ChipKind::Selected => "Selected",
            ChipKind::Accent => "Accent",
            ChipKind::Cold => "Cold",
            ChipKind::Warning => "Warning",
            ChipKind::Filled => "Filled",
        }
    }

    /// The tone it lights in: the cold accent on a Cold chip, `warning` on a Warning one, the
    /// accent on every other.
    pub fn tone(self) -> Tone {
        match self {
            ChipKind::Cold => Tone::Cold,
            ChipKind::Warning => Tone::Warning,
            ChipKind::Neutral | ChipKind::Selected | ChipKind::Accent | ChipKind::Filled => Tone::Accent,
        }
    }

    /// Whether it is filled with its tone, so its line is the core inside the fill's edge.
    pub fn filled(self) -> bool {
        self == ChipKind::Filled
    }

    /// Whether its fill is a tint of its tone: hovered and pressed, the state layer lies over it.
    fn tinted(self) -> bool {
        matches!(self, ChipKind::Accent | ChipKind::Cold | ChipKind::Warning)
    }

    /// Whether its tube has nothing of its tone's fill under it, so a key's press runs it to the
    /// core.
    fn hot(self) -> bool {
        !matches!(self, ChipKind::Filled | ChipKind::Selected)
    }
}

/// A kind's fill and label in each state, and its line's roles where it has its own.
struct Colours {
    fill: Fill,
    ink: Ink,
    line: Option<(iced::Color, iced::Color)>,
}

/// `kind`'s colours from `look`'s live palette (`docs/design/components/chip.md`). Lit, a chip's
/// fill stays; only Filled's label brightens.
fn colours(look: &Look, kind: ChipKind) -> Colours {
    let c = &look.colors;
    let recipe = |r: &tokens::Recipe| color::recipe(c, look.mode, r);
    let tint = |tone: iced::Color| color::alpha(tone, Opacity::Tint.value());
    let plain = |fill: iced::Color, pressed: iced::Color, label: iced::Color| Colours {
        fill: Fill::steady(fill, pressed),
        ink: Ink::steady(label),
        line: None,
    };
    match kind {
        ChipKind::Neutral => plain(c.surface_container_high, c.surface_container_highest, c.on_surface),
        ChipKind::Selected => plain(
            c.secondary_container,
            recipe(&tokens::SECONDARY_CONTAINER_PRESSED),
            c.on_secondary_container,
        ),
        ChipKind::Accent => plain(tint(c.primary), tint(c.primary), c.primary),
        ChipKind::Cold => plain(tint(c.cold), tint(c.cold), c.cold),
        ChipKind::Warning => plain(tint(c.warning), tint(c.warning), c.warning),
        ChipKind::Filled => {
            let label = recipe(&tokens::ON_PRIMARY_FILL);
            Colours {
                fill: Fill::steady(recipe(&tokens::PRIMARY_FILL), recipe(&tokens::PRIMARY_FILL_PRESSED)),
                ink: Ink {
                    rest: label,
                    lit: recipe(&tokens::ON_PRIMARY_FILL_LIT),
                    lit_off: label,
                },
                line: Some((recipe(&tokens::PRIMARY_FILL_LINE), recipe(&tokens::PRIMARY_FILL_GLASS))),
            }
        }
    }
}

/// A chip reading `label`, built up then drawn with [`Chip::view`].
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a chip states apart: its symbol alone and disabled by what it is, its keyboard and its close's each frame."
)]
pub struct Chip<'a, M> {
    kind: ChipKind,
    label: Fragment<'a>,
    leading: Option<Icon>,
    icon_only: bool,
    on_press: Option<M>,
    on_remove: Option<M>,
    toggled: Option<bool>,
    disabled: bool,
    focused: bool,
    pressed: bool,
    close_focused: bool,
    preview: Option<Preview>,
    close_preview: Option<Preview>,
    tooltip: Option<&'a str>,
}

/// A `kind` chip reading `label`: a plain fact until it is given a press or a close button.
#[must_use]
pub fn chip<'a, M>(kind: ChipKind, label: impl IntoFragment<'a>) -> Chip<'a, M> {
    Chip {
        kind,
        label: label.into_fragment(),
        leading: None,
        icon_only: false,
        on_press: None,
        on_remove: None,
        toggled: None,
        disabled: false,
        focused: false,
        pressed: false,
        close_focused: false,
        preview: None,
        close_preview: None,
        tooltip: None,
    }
}

impl<'a, M: Clone + 'a> Chip<'a, M> {
    /// A symbol before the label.
    #[must_use]
    pub fn icon(self, glyph: Icon) -> Self {
        self.icon_maybe(Some(glyph))
    }

    /// [`Chip::icon`] when there is a symbol; the label alone otherwise.
    #[must_use]
    pub fn icon_maybe(self, glyph: Option<Icon>) -> Self {
        Chip { leading: glyph, ..self }
    }

    /// Only its symbol shows, a square chip, where a row of them would repeat what a symbol says;
    /// its label is still its name. A chip with no symbol shows its label.
    #[must_use]
    pub fn icon_only(self) -> Self {
        Chip {
            icon_only: true,
            ..self
        }
    }

    /// What a press on the chip sends: a pick made the default, a setting turned on.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        self.on_press_maybe(Some(message))
    }

    /// [`Chip::on_press`] when there is a message; a plain chip otherwise.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Chip {
            on_press: message,
            ..self
        }
    }

    /// A close button at its end, sending `message`.
    #[must_use]
    pub fn on_remove(self, message: M) -> Self {
        self.on_remove_maybe(Some(message))
    }

    /// [`Chip::on_remove`] when there is a message; no close button otherwise.
    #[must_use]
    pub fn on_remove_maybe(self, message: Option<M>) -> Self {
        Chip {
            on_remove: message,
            ..self
        }
    }

    /// It turns a setting on and off: its kind's colours while `on`, Neutral's while off, fading
    /// between them over `short`.
    #[must_use]
    pub fn toggled(self, on: bool) -> Self {
        Chip {
            toggled: Some(on),
            ..self
        }
    }

    /// Whether it can't be used now: grey, with no tone, and neither its press nor its close button
    /// taking the pointer.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Chip { disabled, ..self }
    }

    /// Whether the keyboard is on a pressable chip.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Chip { focused, ..self }
    }

    /// Whether Enter or Space holds a focused chip down: its glow swells and a tube runs to its
    /// core.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Chip { pressed, ..self }
    }

    /// Whether the keyboard is on its close button, a stop of its own.
    #[must_use]
    pub fn close_focused(self, focused: bool) -> Self {
        Chip {
            close_focused: focused,
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Chip {
            preview: Some(preview),
            ..self
        }
    }

    /// Its close button shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn close_preview(self, preview: Preview) -> Self {
        Chip {
            close_preview: Some(preview),
            ..self
        }
    }

    /// A pressable chip's name, in a hint under it while the pointer or the keyboard is on it.
    #[must_use]
    pub fn tooltip(self, name: &'a str) -> Self {
        Chip {
            tooltip: Some(name),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let icon_only = self.icon_only && self.leading.is_some();
        let placement = match self.leading {
            Some(_) if icon_only => "icon-only",
            Some(_) => "icon",
            None => "",
        };
        let removable = if self.on_remove.is_some() { "removable" } else { "" };
        let variant = [self.kind.name(), placement, removable];
        let enabled = !self.disabled;
        let own = colours(look, self.kind);
        let tone = self.kind.tone();
        // The label starts where the chip's curve ends; an icon sits closer in. The close button is
        // a circle as tall as the chip, so its state layer shares the chip's curve at the end.
        let left = match self.leading {
            _ if icon_only => Gap::NONE,
            Some(_) => Space::S8.into(),
            None => Space::S12.into(),
        };
        let right = if icon_only || self.on_remove.is_some() {
            Gap::NONE
        } else {
            Space::S12.into()
        };
        let mut body = row(look, Space::S4).center().height(Extent::Fixed(Size::Chip));
        if let Some(glyph) = self.leading {
            body = body.push(inked(look, glyph, Type::Label.icon()));
        }
        if !icon_only {
            body = body.push(text::inked(self.label, Type::Label));
        }
        if let Some(on_remove) = self.on_remove {
            let close = control(
                look,
                widget::container(inked(look, Icon::Close, Type::Label.icon()))
                    .padding(Inset::all(Space::S4).padding()),
                Radius::Full,
                Ink::steady(own.ink.rest),
            )
            .inherits_ink()
            .focused(self.close_focused)
            .on_press_maybe(enabled.then_some(on_remove))
            .pin(self.close_preview.map(Preview::pin));
            let mut ringed = focus_ring(look, close, Radius::Full, self.close_focused && enabled, tone)
                .filled(self.kind.filled())
                .hot();
            if let Some((lit, glass)) = own.line {
                ringed = ringed.line(lit, glass);
            }
            body = body.push(ringed);
        }
        let inset = Inset::NONE.left(left).right(right);
        let content = widget::container(body).padding(inset.padding()).center_x(if icon_only {
            Length::Fixed(f32::from(Size::Chip.px()))
        } else {
            Length::Shrink
        });
        let Some(on_press) = self.on_press else {
            let view = plain(look, content, &own, self.toggled, enabled);
            return probe::component("Chip", variant, Fixed::HEIGHT, view);
        };
        let lit = self.focused && enabled;
        let mut pressable = control(look, content, Radius::Control, own.ink)
            .fill(own.fill)
            .focused(lit)
            .key_pressed(self.pressed && lit)
            .on_press_maybe(enabled.then_some(on_press))
            .pin(self.preview.map(Preview::pin));
        if self.kind.tinted() {
            pressable = pressable.tinted();
        }
        if let Some(on) = self.toggled {
            let neutral = colours(look, ChipKind::Neutral);
            pressable = pressable.checked(on).off_fill(neutral.fill).off_ink(neutral.ink);
        }
        let mut ringed = focus_ring(look, pressable, Radius::Control, lit, tone)
            .filled(self.kind.filled())
            .pressed(self.pressed && lit);
        if let Some((lit, glass)) = own.line {
            ringed = ringed.line(lit, glass);
        }
        if self.kind.hot() {
            ringed = ringed.hot();
        }
        let view: Element<'a, M> = match self.tooltip {
            Some(name) => hint(look, ringed, name, lit),
            None => ringed.into(),
        };
        probe::component("Chip", variant, Fixed::HEIGHT, view)
    }
}

/// A chip that is a fact: `content` on its kind's fill at rest, `on` or Neutral's while off, or
/// grey when not `enabled`.
fn plain<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    own: &Colours,
    toggled: Option<bool>,
    enabled: bool,
) -> Element<'a, M> {
    let c = look.colors;
    let (fill, ink) = match toggled {
        _ if !enabled => (
            color::alpha(c.on_surface, Opacity::DisabledContainer.value()),
            color::alpha(c.on_surface, Opacity::DisabledContent.value()),
        ),
        Some(false) => {
            let neutral = colours(look, ChipKind::Neutral);
            (neutral.fill.rest, neutral.ink.rest)
        }
        _ => (own.fill.rest, own.ink.rest),
    };
    widget::container(content)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border::default().rounded(radius(Radius::Control)),
            text_color: Some(ink),
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests;
