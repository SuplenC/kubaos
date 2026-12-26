//! Menus: a few actions or choices on a popover, as a context menu or a select's list.
//!
//! A popover is the floating surface: the shell's glass at the control radius. Round a menu it is 4
//! inside, so the items in it take 12 − 4 = 8; round anything else, 12. A menu is its items one
//! under the other, each a small control tall, with separators between groups and headings over
//! them.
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
//! - [`popover`] and [`menu_popover`], and [`glass_popover`], the same at a width and an inset of
//!   its owner's.
//! - [`menu`] and [`scrolled_menu`], [`menu_item`] (built up with [`MenuItem`]: a select's options
//!   are items too), [`menu_separator`] and [`menu_heading`].
//!
//! # Not here
//!
//! - Timing a held item's hold, by the pointer or by Enter while the keyboard is on it: the app's,
//!   which says how far along it is. The sweep is a timer, not a move: reduce motion keeps it.
//! - Floating the popover off the control that opens it: [`crate::component::anchored`].
//! - The control a select's menu drops from: [`crate::component::select`].

use iced::Border;
use iced::ContentFit;
use iced::Element;
use iced::Length;
use iced::Padding;
use iced::Shadow;
use iced::Theme;
use iced::widget;
use iced::widget::image;
use iced::widget::scrollable;

use crate::color;
use crate::component::Pin;
use crate::component::button::Preview;
use crate::component::hover_layered;
use crate::component::icon_tile::small_initial;
use crate::component::keycap::KeycapTone;
use crate::component::keycap::toned_keycap;
use crate::component::layered;
use crate::elevation::Snapshot;
use crate::elevation::glass;
use crate::focus::ContentGlow;
use crate::focus::Drawn;
use crate::focus::Tone;
use crate::focus::lit_content;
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
use crate::scale::Scale;
use crate::snap::middle;
use crate::snap::snap;
use crate::text::line;
use crate::text::lines;
use crate::text::text;
use crate::tokens;
use crate::tokens::IconSize;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

pub(super) mod light;
mod sweep;

/// The popover's corners.
const SURFACE: Radius = Radius::Control;
/// The popover's padding round a menu.
pub(crate) const MENU_INSET: Space = Space::S4;
/// An item's corners, concentric inside the popover; a pair that can't be stops the build.
const ITEM_RADIUS: Corner = nested(SURFACE.corner(), MENU_INSET);
/// How far an item's content, a heading's words and a separator are from the menu's sides.
pub(crate) const ITEM_INSET: Space = Space::S8;
/// The most lines an item's description wraps to.
const DESCRIPTION_LINES: u16 = 2;
/// The room over and under a described item's lines, together, so one line of description makes a
/// two-line row, and two a three-line one.
const ROUND_LINES: u16 = Size::RowTwoLine.px() - Type::Body.line() - Type::Small.line();
const _: () = assert!(
    Size::RowThreeLine.px() == Type::Body.line() + DESCRIPTION_LINES * Type::Small.line() + ROUND_LINES,
    "a wrapped description's lines fill a three-line row"
);

/// Words or controls of its own on a popover `width` wide: the shell's glass at the control
/// radius, 12 inside. Round a menu, [`menu_popover`].
pub fn popover<'a, M: 'a>(width: Extent, content: impl Into<Element<'a, M>>) -> GlassPopover<'a, M> {
    glass_popover(Some(width), Inset::all(Space::S12), content)
}

/// A [`menu`] on its popover, a menu wide: the shell's glass at the control radius, 4 inside, so
/// its items run parallel to its corners.
pub fn menu_popover<'a, M: 'a>(menu: impl Into<Element<'a, M>>) -> GlassPopover<'a, M> {
    glass_popover(Some(Extent::Fixed(Size::Menu)), Inset::all(MENU_INSET), menu)
}

/// An item's symbol, check and chevron.
pub(crate) const SYMBOL: IconSize = IconSize::S16;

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
        probe::component("Popover", ["", "", ""], Fixed::HOLDS, self.surface(look))
    }

    /// The popover, reporting nothing of its own to the geometry check: a part built on it, as a
    /// prompt, which its own probe names.
    pub(crate) fn surface(self, look: &Look) -> Element<'a, M> {
        let mut inside = widget::container(self.content).padding(self.inset.padding());
        if let Some(width) = self.width {
            inside = inside.width(width.length());
        }
        let surface = glass(look, SURFACE, inside);
        match self.under {
            Under::Window(snapshot) => surface.over_window(snapshot).into(),
            Under::Compositor => surface.into(),
        }
    }
}

/// `entries` one under the other: [`menu_item`]s and [`menu_separator`]s.
pub fn menu<'a, M: 'a>(entries: impl IntoIterator<Item = Element<'a, M>>) -> Element<'a, M> {
    probe::component("Menu", ["", "", ""], Fixed::NONE, column(entries))
}

/// `entries` down the menu: a container of its own, which the geometry check sees through, so the
/// items are the menu's own, as the mockup draws them.
pub(crate) fn column<'a, M: 'a>(entries: impl IntoIterator<Item = Element<'a, M>>) -> widget::Column<'a, M> {
    widget::column(entries).width(Length::Fill)
}

/// As [`menu`], at most `most` small controls tall: past it, the items scroll, with no bar of
/// their own. The app scrolls the keyboard's item into view by `id`.
pub fn scrolled_menu<'a, M: 'a>(
    most: u16,
    id: impl Into<widget::Id>,
    entries: impl IntoIterator<Item = Element<'a, M>>,
) -> Element<'a, M> {
    let items = probe::component("Menu", ["", "", ""], Fixed::NONE, column(entries));
    let scrolled = widget::scrollable(items)
        .id(id)
        .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::hidden()))
        .width(Length::Fill);
    widget::container(scrolled)
        .max_height(f32::from(most * Size::ControlSm.px()))
        .into()
}

/// A hairline between two groups of items, 4 clear of each, as long as the items' words.
pub fn menu_separator<'a, M: 'a>(look: &Look) -> Element<'a, M> {
    stack(look, Gap::NONE)
        .width(Extent::Fill)
        .padding(Inset::xy(ITEM_INSET, Space::S4))
        .push(divider(look))
        .into()
}

/// A group's name over its items: no item, never lit or taken.
pub fn menu_heading<'a, M: 'a>(look: &Look, name: impl Into<String>) -> Element<'a, M> {
    let words = snap(look.scale, line(name, Type::Label, look.colors.on_surface_variant));
    let view = widget::container(words)
        .width(Length::Fill)
        .padding(Inset::x(ITEM_INSET).top(Space::S8).bottom(Space::S12).padding());
    probe::component("MenuHeading", ["", "", ""], Fixed::NONE, view)
}

/// What stands before an item's words, 16 across.
#[derive(Debug, Clone)]
enum Mark {
    Symbol(Icon),
    /// An app's own icon.
    Picture(image::Handle),
    /// The first letter of the item's label, for an app with no icon.
    Initial,
}

/// What is on an item is drawn in: its words and marks, and, quieter, its description and the
/// symbol at its end.
#[derive(Debug, Clone, Copy)]
struct Inks {
    ink: iced::Color,
    muted: iced::Color,
    /// Glowing as a lit label does: a pick's words.
    glows: bool,
}

impl Inks {
    /// All of it in `ink`.
    fn all(ink: iced::Color) -> Inks {
        Inks {
            ink,
            muted: ink,
            glows: false,
        }
    }
}

/// A lit item's fill, and the inks of what is on it.
#[derive(Debug, Clone, Copy)]
struct Lit {
    fill: light::Fill,
    inks: Inks,
}

/// `content` across an item, where a pressable would hold it.
fn row_of<'a, M: 'a>(content: Element<'a, M>, frame: Frame) -> Element<'a, M> {
    widget::container(content)
        .width(Length::Fill)
        .height(frame.height)
        .padding(frame.padding)
        .into()
}

/// An item's height and the room round its content.
#[derive(Debug, Clone, Copy)]
struct Frame {
    height: Length,
    padding: Padding,
}

impl Frame {
    fn of(scale: Scale, described: bool) -> Frame {
        let padding = Inset::x(ITEM_INSET).padding();
        if described {
            let spare = f32::from(ROUND_LINES);
            // An odd device pixel goes under the lines, as a row centres its children.
            let over = scale.centre(spare);
            // As tall as its lines: a two-line row, and a three-line one where the description
            // wraps.
            Frame {
                height: Length::Shrink,
                padding: padding.top(over).bottom(spare - over),
            }
        } else {
            Frame {
                height: Length::Fixed(f32::from(Size::ControlSm.px())),
                padding,
            }
        }
    }
}

/// One item of a menu reading `label`, built up then drawn with [`MenuItem::view`].
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each is a thing an item is or isn't, whatever the others are."
)]
pub struct MenuItem<'a, M> {
    label: String,
    description: Option<String>,
    mark: Option<Mark>,
    trailing: Option<Icon>,
    picked: bool,
    value: Option<String>,
    shortcut: &'a [&'a str],
    checked: Option<bool>,
    submenu: bool,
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
        description: None,
        mark: None,
        trailing: None,
        picked: false,
        submenu: false,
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
            mark: Some(Mark::Symbol(icon)),
            ..self
        }
    }

    /// A short line under its words, wrapped to at most two and cut after a whole word: the item is
    /// a two-line row tall, or a three-line one where it wraps.
    #[must_use]
    pub fn description(self, description: impl Into<String>) -> Self {
        MenuItem {
            description: Some(description.into()),
            ..self
        }
    }

    /// A quiet symbol at its end: what the choice lacks, as a device's crossed-out mic.
    #[must_use]
    pub fn trailing(self, icon: Icon) -> Self {
        MenuItem {
            trailing: Some(icon),
            ..self
        }
    }

    /// The choice a select has picked: its words and symbol in the accent, its words glowing while
    /// the signs are on.
    #[must_use]
    pub(crate) fn picked(self, picked: bool) -> Self {
        MenuItem { picked, ..self }
    }

    /// An app's own icon in the symbol's place, kept whole.
    #[must_use]
    pub fn picture(self, picture: image::Handle) -> Self {
        MenuItem {
            mark: Some(Mark::Picture(picture)),
            ..self
        }
    }

    /// The initial of its label in the symbol's place: an app with no icon.
    #[must_use]
    pub fn initial(self) -> Self {
        MenuItem {
            mark: Some(Mark::Initial),
            ..self
        }
    }

    /// A chevron at its end: it opens a submenu.
    #[must_use]
    pub fn submenu(self) -> Self {
        MenuItem { submenu: true, ..self }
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
        // An item lit by the keyboard lies on a fill, and its press is a fill of its own, not the
        // state layer.
        let lit = enabled && self.highlighted;
        let pin = self.preview.map(Preview::pin);
        let rest = self.inks(look, enabled);
        let shining = self.lit(look);
        let ink = if lit { shining.inks.ink } else { rest.ink };
        let frame = Frame::of(look.scale, self.description.is_some());
        let fixed = if self.description.is_some() {
            Fixed::NONE
        } else {
            Fixed::HEIGHT
        };
        let mut variant = [""; 3];
        let words = [
            self.mark.is_some().then_some("icon"),
            self.checked.is_some().then_some("check"),
            self.danger.then_some("danger"),
            self.submenu.then_some("submenu"),
            self.description.is_some().then_some("two-line"),
        ];
        for (slot, word) in variant.iter_mut().zip(words.into_iter().flatten()) {
            *slot = word;
        }
        let keys = if enabled { KeycapTone::Rest } else { KeycapTone::Dimmed };
        let lit_keys = if self.danger { KeycapTone::Rest } else { KeycapTone::Lit };
        let parts = self.content(look, rest, keys);
        let copy = enabled.then(|| row_of(self.content(look, shining.inks, lit_keys), frame));
        let swept = self
            .hold
            .is_some()
            .then(|| row_of(self.content(look, Inks::all(c.on_error), keys), frame));
        let (item, sweep): (Element<'a, M>, _) = if let Some((reach, start, end)) = self.hold {
            let item = widget::mouse_area(row_of(parts, frame))
                .on_press(start)
                .on_release(end.clone())
                .on_exit(end)
                .interaction(iced::mouse::Interaction::Pointer);
            (item.into(), Some(reach))
        } else {
            let item = widget::button(parts)
                .width(Length::Fill)
                .height(frame.height)
                .padding(frame.padding)
                .on_press_maybe(self.on_press)
                .style(move |_theme: &Theme, _status| widget::button::Style {
                    background: None,
                    text_color: rest.ink,
                    border: Border::default().rounded(radius(ITEM_RADIUS)),
                    shadow: Shadow::default(),
                    snap: true,
                });
            (item.into(), None)
        };
        let pressed = pin == Some(Pin::Pressed);
        let item = match copy {
            Some(copy) => light::lighting(look, item, copy, shining.fill, lit, pressed, None),
            None => item,
        };
        let item = if lit && sweep.is_none() {
            hover_layered(item, ITEM_RADIUS, ink, enabled, pin)
        } else {
            layered(item, ITEM_RADIUS, ink, enabled, pin)
        };
        let view = match (sweep, swept) {
            (Some(reach), Some(copy)) => sweep::swept(item, copy, reach, c.error, ITEM_RADIUS, look.scale),
            _ => item,
        };
        probe::component("MenuItem", variant, fixed, view)
    }

    /// The inks of what is on it at rest.
    fn inks(&self, look: &Look, enabled: bool) -> Inks {
        let c = look.colors;
        if !enabled {
            Inks::all(color::alpha(c.on_surface, Opacity::DisabledContent.value()))
        } else if self.danger {
            Inks::all(c.error)
        } else {
            Inks {
                ink: if self.picked {
                    color::recipe(&c, look.mode, &tokens::PRIMARY_LIT)
                } else {
                    c.on_surface
                },
                muted: c.on_surface_variant,
                glows: self.picked,
            }
        }
    }

    /// What it is lit: what it lies on and the ink of what is on it.
    fn lit(&self, look: &Look) -> Lit {
        let c = look.colors;
        let (rest, pressed, inks) = if self.hold.is_some() {
            // A held item lies on the error at `tint`, so the sweep has room to show.
            let tint = color::alpha(c.error, Opacity::Tint.value());
            (tint, tint, Inks::all(c.error))
        } else if self.danger {
            (c.error, c.error_pressed, Inks::all(c.on_error))
        } else {
            let pressed = color::recipe(&c, look.mode, &tokens::SECONDARY_CONTAINER_PRESSED);
            let inks = Inks {
                muted: color::alpha(c.on_secondary_container, Opacity::SubduedText.value()),
                ..Inks::all(c.on_secondary_container)
            };
            (c.secondary_container, pressed, inks)
        };
        Lit {
            fill: light::Fill {
                rest,
                pressed,
                corner: ITEM_RADIUS,
            },
            inks,
        }
    }

    /// The item's words, its description under them.
    fn words(&self, look: &Look, inks: Inks) -> Element<'a, M> {
        let mut words: Element<'a, M> = line(self.label.clone(), Type::Body, inks.ink);
        if inks.glows {
            let drawn = Drawn::Line(self.label.clone(), Type::Body);
            words = lit_content(look, words, drawn, true, Tone::Accent, ContentGlow::Label).into();
        }
        match &self.description {
            Some(description) => stack(look, Gap::NONE)
                .width(Extent::Fill)
                .push(words)
                .push(lines(description.clone(), Type::Small, inks.muted, DESCRIPTION_LINES))
                .into(),
            None => widget::container(snap(look.scale, words)).width(Length::Fill).into(),
        }
    }

    /// The item's mark, words, value, trailing symbol, keys, check and chevron in `inks`, across
    /// its width.
    fn content(&self, look: &Look, inks: Inks, keys: KeycapTone) -> Element<'a, M> {
        let ink = inks.ink;
        let side = f32::from(SYMBOL.px());
        let mut parts = row(look, Space::S8).center().width(Extent::Fill);
        match &self.mark {
            Some(Mark::Symbol(glyph)) => parts = parts.push(icon(look, *glyph, SYMBOL, ink)),
            Some(Mark::Picture(picture)) => {
                let picture = widget::image(picture.clone())
                    .width(side)
                    .height(side)
                    .content_fit(ContentFit::Contain);
                parts = parts.push(picture);
            }
            Some(Mark::Initial) => parts = parts.push(small_initial(look, &self.label, ink)),
            None => {}
        }
        parts = parts.push(self.words(look, inks));
        if let Some(value) = &self.value {
            // With the row's own gap, the value is 12 after its words.
            let value = widget::container(snap(look.scale, text(value.clone(), Type::MonoLarge, ink)));
            parts = parts.push(value.padding(Inset::NONE.left(Space::S4).padding()));
        }
        if let Some(glyph) = self.trailing {
            parts = parts.push(icon(look, glyph, SYMBOL, inks.muted));
        }
        if !self.shortcut.is_empty() {
            parts = parts.push(
                row(look, Space::S4)
                    .center()
                    .extend(self.shortcut.iter().map(|key| toned_keycap(look, *key, keys))),
            );
        }
        if let Some(checked) = self.checked {
            parts = parts.push(if checked {
                icon(look, Icon::Check, SYMBOL, ink)
            } else {
                widget::Space::new().width(side).height(side).into()
            });
        }
        if self.submenu {
            parts = parts.push(icon(look, Icon::ChevronRight, SYMBOL, ink));
        }
        if self.description.is_some() {
            return parts.into();
        }
        middle(look.scale, parts)
    }
}
