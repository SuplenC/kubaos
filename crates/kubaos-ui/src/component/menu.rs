//! Menus: a few actions or choices on a popover, as a context menu or a select's list.
//!
//! A popover is the floating surface: the surface radius, a soft hairline and the panel's
//! shadow, 12 inside, so the items in it take 24 − 12 = 12, the control radius. A menu is its
//! items one under the other, each a small control tall, with separators between groups.
//!
//! An item that destroys something ([`MenuItem::danger`]) is in the error colour, and lit it lies
//! on the error itself with its words `on_error`, pressed to `error_pressed`.
//!
//! A held item ([`MenuItem::held`]) destroys something that can't be taken back, so it is taken
//! only by holding it for [`Duration::Hold`](crate::tokens::Duration::Hold): while it is held, the
//! error colour sweeps across it from its start, its words `on_error` under the sweep, and it is
//! taken when the sweep reaches its end; let go or left early, the sweep runs back over `short`.
//!
//! # Owns
//!
//! - [`popover`], [`menu`], [`menu_item`] (built up with [`MenuItem`]) and [`menu_separator`].
//! - [`glass_popover`], the popover on the shell's glass at the control radius, which the shortcuts
//!   and a name-and-key tooltip stand on.
//!
//! # Not here
//!
//! - Timing a held item's hold, by the pointer or by Enter while the keyboard is on it: the app's,
//!   which says how far along it is. The sweep is a timer, not a move: reduce motion keeps it.
//! - Floating the popover over the view at its anchor: the app's. The shell's popovers float over
//!   the window (`Popover` in `KubaOS.Components`); here one is drawn where it is put.
//! - The control a select's menu drops from: [`crate::component::select`].

use iced::Background;
use iced::Border;
use iced::Element;
use iced::Length;
use iced::Shadow;
use iced::Theme;
use iced::Vector;
use iced::widget;
use iced::widget::container;

use crate::color;
use crate::component::Pin;
use crate::component::button::Preview;
use crate::component::hover_layered;
use crate::component::keycap::keycap;
use crate::component::layered;
use crate::elevation::Snapshot;
use crate::elevation::glass;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::divider;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Corner;
use crate::look::Look;
use crate::look::nested;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::text::line;
use crate::text::text;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Shadow as ShadowToken;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

mod sweep;

/// The popover's corners: it holds content.
const SURFACE: Radius = Radius::Surface;
/// The popover's padding.
const INSET: Space = Space::S12;
/// An item's corners, concentric inside the popover; a pair that can't be stops the build.
const ITEM_RADIUS: Corner = nested(SURFACE.corner(), INSET);

/// `content` on a popover `width` wide: the surface radius, a soft hairline, the panel's shadow,
/// 12 inside.
pub fn popover<'a, M: 'a>(look: &Look, width: Extent, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let c = look.colors;
    let fill = c.surface_container;
    let edge = look.outline_soft();
    let hairline = look.hairline();
    let shade = color::alpha(c.shadow, ShadowToken::Panel.opacity());
    let view: Element<'a, M> = widget::container(content)
        .padding(Inset::all(INSET).padding())
        .width(width.length())
        .style(move |_theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border {
                color: edge,
                width: hairline,
                radius: radius(SURFACE).into(),
            },
            shadow: Shadow {
                color: shade,
                offset: Vector::new(0.0, f32::from(ShadowToken::Panel.y())),
                blur_radius: f32::from(ShadowToken::Panel.blur()),
            },
            ..container::Style::default()
        })
        .into();
    probe::component("Popover", ["", "", ""], Fixed::HOLDS, view)
}

/// `content` on a popover on the shell's glass at the control radius, `inset` inside it and
/// `width` wide (its content's width with `None`), seen over what the compositor blurs; over the
/// window's own content, [`GlassPopover::over_window`].
pub fn glass_popover<'a, M: 'a>(
    width: Option<Extent>,
    inset: Inset,
    content: impl Into<Element<'a, M>>,
) -> GlassPopover<'a, M> {
    GlassPopover {
        width,
        inset,
        content: content.into(),
        under: Under::Compositor,
    }
}

/// What a glass popover is seen over, which decides who blurs it.
#[derive(Debug, Clone, Copy)]
pub enum Under<'a> {
    /// What the compositor blurs: a surface of its own.
    Compositor,
    /// The window's own content, as a snapshot caught it, which the toolkit blurs; `None` until
    /// the snapshot is there, when the glass is not drawn.
    Window(Option<&'a Snapshot>),
}

/// A popover on the glass, built by [`glass_popover`] and drawn by [`GlassPopover::view`].
pub struct GlassPopover<'a, M> {
    width: Option<Extent>,
    inset: Inset,
    content: Element<'a, M>,
    under: Under<'a>,
}

impl<M> std::fmt::Debug for GlassPopover<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlassPopover")
            .field("width", &self.width)
            .field("inset", &self.inset)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> GlassPopover<'a, M> {
    /// Over the window's own content, as `snapshot` caught it ([`crate::elevation::snapshot`]):
    /// a popover an app floats over its own view. Until the snapshot is there, `None`, it is not
    /// drawn.
    #[must_use]
    pub fn over_window(self, snapshot: Option<&'a Snapshot>) -> Self {
        GlassPopover {
            under: Under::Window(snapshot),
            ..self
        }
    }

    #[must_use]
    pub fn view(self, look: &Look) -> Element<'a, M> {
        let mut inside = widget::container(self.content).padding(self.inset.padding());
        if let Some(width) = self.width {
            inside = inside.width(width.length());
        }
        let surface = glass(look, Radius::Control, inside);
        let surface = match self.under {
            Under::Window(snapshot) => surface.over_window(snapshot),
            Under::Compositor => surface,
        };
        probe::component("Popover", ["", "", ""], Fixed::HOLDS, surface)
    }
}

/// `entries` one under the other: [`menu_item`]s and [`menu_separator`]s.
pub fn menu<'a, M: 'a>(look: &Look, entries: impl IntoIterator<Item = Element<'a, M>>) -> Element<'a, M> {
    let view = stack(look, Gap::NONE).width(Extent::Fill).extend(entries);
    probe::component("Menu", ["", "", ""], Fixed::NONE, view)
}

/// A hairline between two groups of items, 4 clear of each.
pub fn menu_separator<'a, M: 'a>(look: &Look) -> Element<'a, M> {
    stack(look, Gap::NONE)
        .width(Extent::Fill)
        .padding(Inset::y(Space::S4))
        .push(divider(look))
        .into()
}

/// One item of a menu reading `label`, built up then drawn with [`MenuItem::view`].
#[derive(Debug)]
pub struct MenuItem<'a, M> {
    label: String,
    icon: Option<Icon>,
    value: Option<String>,
    shortcut: &'a [&'a str],
    checked: Option<bool>,
    danger: bool,
    highlighted: bool,
    on_press: Option<M>,
    /// How far the sweep has gone, and what pressing it and letting go send.
    hold: Option<(f32, M, M)>,
    preview: Option<Preview>,
}

/// An item reading `label` on one line, ending in an ellipsis where it doesn't fit.
pub fn menu_item<'a, M>(label: impl Into<String>) -> MenuItem<'a, M> {
    MenuItem {
        label: label.into(),
        icon: None,
        value: None,
        shortcut: &[],
        checked: None,
        danger: false,
        highlighted: false,
        on_press: None,
        hold: None,
        preview: None,
    }
}

impl<'a, M: Clone + 'a> MenuItem<'a, M> {
    /// A symbol before the label.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        MenuItem {
            icon: Some(icon),
            ..self
        }
    }

    /// A figure the item is about, set apart at the end of its words in `mono_large`: When it
    /// reaches 10. A prompt that changes it opens under it.
    #[must_use]
    pub fn value(self, value: impl Into<String>) -> Self {
        MenuItem {
            value: Some(value.into()),
            ..self
        }
    }

    /// The keys that do the same, one keycap each, at the item's end.
    #[must_use]
    pub fn shortcut(self, keys: &'a [&'a str]) -> Self {
        MenuItem { shortcut: keys, ..self }
    }

    /// A check at the end when picked; the room for it is kept when not, so the items' ends line
    /// up.
    #[must_use]
    pub fn checked(self, checked: bool) -> Self {
        MenuItem {
            checked: Some(checked),
            ..self
        }
    }

    /// An item that destroys something (Kill, Delete): its words and symbol in the error colour;
    /// lit, it lies on the error with its words `on_error`.
    #[must_use]
    pub fn danger(self) -> Self {
        MenuItem { danger: true, ..self }
    }

    /// The item the keyboard is on.
    #[must_use]
    pub fn highlighted(self, highlighted: bool) -> Self {
        MenuItem { highlighted, ..self }
    }

    /// Shown as if the pointer were on it, whatever the pointer does: the specimen's view of hover
    /// and press.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        MenuItem {
            preview: Some(preview),
            ..self
        }
    }

    /// What a press sends; an item without one is disabled.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        MenuItem {
            on_press: Some(message),
            ..self
        }
    }

    /// An item taken only by holding it, a danger item: `start` when the pointer presses it, `end`
    /// when the press comes up or the pointer leaves it, the sweep `reach` (0 to 1) across it. The
    /// app times the hold over [`Duration::Hold`](crate::tokens::Duration::Hold), holds it from
    /// Enter too while the keyboard is on it, takes it once `reach` gets to 1, and runs it back
    /// over [`Duration::Short`](crate::tokens::Duration::Short) when let go early.
    #[must_use]
    pub fn held(self, reach: f32, start: M, end: M) -> Self {
        MenuItem {
            hold: Some((reach, start, end)),
            danger: true,
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let enabled = self.on_press.is_some() || self.hold.is_some();
        let held = self.hold.is_some();
        // A danger item lit by the keyboard lies on the error, and its press is a fill of its own,
        // not the state layer.
        let danger_lit = enabled && self.danger && !held && self.highlighted;
        let pin = self.preview.map(Preview::pin);
        let (fill, ink) = if !enabled {
            (None, color::alpha(c.on_surface, Opacity::DisabledContent.value()))
        } else if held {
            // Lit, a held item lies on the error at `tint`, so the sweep has room to show.
            let lit = self.highlighted.then(|| color::alpha(c.error, Opacity::Tint.value()));
            (lit, c.error)
        } else if danger_lit {
            (Some(c.error), c.on_error)
        } else if self.highlighted {
            (Some(c.secondary_container), c.on_secondary_container)
        } else if self.danger {
            (None, c.error)
        } else {
            (None, c.on_surface)
        };
        let words = [
            if self.icon.is_some() { "icon" } else { "" },
            if self.checked.is_some() { "check" } else { "" },
            if self.danger { "danger" } else { "" },
        ];
        let parts = self.content(look, ink);
        let swept = self.hold.is_some().then(|| self.content(look, c.on_error));
        let face = move |_theme: &Theme| widget::container::Style {
            background: fill.map(Background::Color),
            text_color: Some(ink),
            border: Border::default().rounded(radius(ITEM_RADIUS)),
            ..widget::container::Style::default()
        };
        let height = f32::from(Size::ControlSm.px());
        let view = if let (Some((reach, start, end)), Some(swept)) = (self.hold, swept) {
            let item = widget::container(parts)
                .width(Length::Fill)
                .height(height)
                .padding(Inset::x(Space::S12).padding())
                .style(face);
            let item = widget::mouse_area(item)
                .on_press(start)
                .on_release(end.clone())
                .on_exit(end)
                .interaction(iced::mouse::Interaction::Pointer);
            let copy = widget::container(swept)
                .width(Length::Fill)
                .height(height)
                .padding(Inset::x(Space::S12).padding());
            sweep::swept(
                layered(item, ITEM_RADIUS, ink, enabled, pin),
                copy.into(),
                reach,
                c.error,
                ITEM_RADIUS,
                look.scale,
            )
        } else {
            let pressable = widget::button(parts)
                .width(Length::Fill)
                .height(height)
                .padding(Inset::x(Space::S12).padding())
                .on_press_maybe(self.on_press)
                .style(move |theme: &Theme, status| {
                    let face = face(theme);
                    let pressed = pin == Some(Pin::Pressed) || status == widget::button::Status::Pressed;
                    let background = if danger_lit && pressed {
                        Some(Background::Color(c.error_pressed))
                    } else {
                        face.background
                    };
                    widget::button::Style {
                        background,
                        text_color: ink,
                        border: face.border,
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            if danger_lit {
                hover_layered(pressable, ITEM_RADIUS, ink, enabled, pin)
            } else {
                layered(pressable, ITEM_RADIUS, ink, enabled, pin)
            }
        };
        probe::component("MenuItem", words, Fixed::HEIGHT, view)
    }

    /// The item's symbol, words, value, keys and check in `ink`, across its width.
    fn content(&self, look: &Look, ink: iced::Color) -> Element<'a, M> {
        let glyph_size = Type::Body.icon();
        let mut parts = row(look, Space::S12).center().width(Extent::Fill).height(Extent::Fill);
        if let Some(glyph) = self.icon {
            parts = parts.push(icon(look, glyph, glyph_size, ink));
        }
        parts = parts.push(
            stack(look, Gap::NONE)
                .width(Extent::Fill)
                .push(line(self.label.clone(), Type::Body, ink)),
        );
        if let Some(value) = &self.value {
            parts = parts.push(text(value.clone(), Type::MonoLarge, ink));
        }
        if !self.shortcut.is_empty() {
            parts = parts.push(
                row(look, Space::S4)
                    .center()
                    .extend(self.shortcut.iter().map(|key| keycap(look, key))),
            );
        }
        if let Some(checked) = self.checked {
            parts = parts.push(if checked {
                icon(look, Icon::Check, glyph_size, ink)
            } else {
                widget::Space::new()
                    .width(f32::from(glyph_size.px()))
                    .height(f32::from(glyph_size.px()))
                    .into()
            });
        }
        parts.into()
    }
}
