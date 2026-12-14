//! One row of a list.
//!
//! A row is a one-line row tall, or a two-line one, 16 inside: a leading symbol or tile, its title
//! over its subtitle, then at its end the facts and controls it carries, 12 apart. Lit, the
//! keyboard on it, it fades onto `secondary_container`, its content with it; a danger row onto
//! `error`. Under the pointer it takes the state layer alone. A row with a tip keeps its line as it
//! is and grows downward to hold the tip under it.
//!
//! # Owns
//!
//! - [`list_row`], built up with [`ListRow`], and [`loading_row`], one still being found.
//!
//! # Not here
//!
//! - The fade between a row's two faces: [`crate::component::menu`]'s `light`, as a menu's item's.

use std::ops::Range;

use iced::Border;
use iced::Color;
use iced::Element;
use iced::Length;
use iced::Shadow;
use iced::Theme;
use iced::widget;

use super::ROW_RADIUS;
use super::room::Room;
use super::room::Standing;
use crate::color;
use crate::component::Shade;
use crate::component::banner;
use crate::component::banner::BannerTone;
use crate::component::button::ButtonSize;
use crate::component::button::Kind;
use crate::component::button::Preview;
use crate::component::button::icon_button;
use crate::component::check::box_alone;
use crate::component::chip::ChipKind;
use crate::component::chip::chip;
use crate::component::icon_tile::TileSize;
use crate::component::icon_tile::icon_tile;
use crate::component::icon_tile::initial_tile;
use crate::component::keycap;
use crate::component::keycap::KeycapTone;
use crate::component::keycap::toned_keycap;
use crate::component::menu::light;
use crate::component::skeleton::Bone;
use crate::component::skeleton::skeleton;
use crate::component::switch::switch;
use crate::fade::Timing;
use crate::fade::fading;
use crate::focus::ContentGlow;
use crate::focus::Drawn;
use crate::focus::Tone;
use crate::focus::lit_content;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::middle;
use crate::text::line;
use crate::text::marked;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// How far a row's content is from its ends.
const INSET: Space = Space::S16;
/// Between a row's parts.
const PARTS: Space = Space::S12;

/// What stands before a row's words.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Lead {
    Symbol(Icon),
    Tile(Icon),
    /// The first letter of a name, on a tile.
    Initial(String),
}

/// What ends a row, saying what taking it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// It opens a page of its own.
    Opens,
    /// It is picked, or not; the tick's room is kept when not, so the rows' ends line up.
    Picked(bool),
    /// It is ticked, one of many, in a checkbox's box.
    Ticked(bool),
    /// It is added: a + in the tick's room while the row is current.
    Adds,
    /// It can be forgotten: the tick's room, which its × lies over.
    Forgets,
}

/// A chip near a row's end.
#[derive(Debug, Clone)]
struct Fact {
    kind: ChipKind,
    label: String,
    /// Its symbol alone, its label its name.
    symbol: Option<Icon>,
}

/// How to do what a row is about faster, on a line of its own under the row's.
#[derive(Debug, Clone)]
struct Tip {
    said: String,
    /// Whether it leads with a tip's symbol.
    symbol: bool,
}

/// How a row's words stand in a two-line row.
#[derive(Debug, Clone, Copy, Default)]
struct Shape {
    /// Two lines tall whatever it holds.
    tall: bool,
    /// Its subtitle right under its title.
    tight: bool,
    /// Its tile 16 from its words.
    clear: bool,
}

/// The colours of what a row holds.
#[derive(Debug, Clone, Copy)]
struct Inks {
    ink: Color,
    title: Color,
    muted: Color,
    tick: Color,
    keys: KeycapTone,
    /// Whether the title glows as a picked row's does at rest.
    glows: bool,
    /// Whether it shows the marks of the current row.
    current: bool,
}

/// One row of a list, built up then drawn with [`ListRow::view`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts an app states apart: lit, pointed at and pressed each frame, danger, disabled and lifted by what the row is."
)]
#[derive(Debug)]
pub struct ListRow<'a, M> {
    title: String,
    matched: Vec<Range<usize>>,
    subtitle: Option<String>,
    subtitle_icon: Option<Icon>,
    lead: Option<Lead>,
    accent: bool,
    shape: Shape,
    chips: Vec<Fact>,
    detail: Option<String>,
    keys: Vec<&'a str>,
    toggle: Option<bool>,
    end: Option<End>,
    forget: Option<M>,
    selected: bool,
    pointed: bool,
    pressed: bool,
    danger: bool,
    disabled: bool,
    lifted: bool,
    on_press: Option<M>,
    on_point: Option<M>,
    preview: Option<Preview>,
    tip: Option<Tip>,
}

/// A row reading `title`. Its lines stay one line each, ending in an ellipsis where they don't fit,
/// so every row of a kind is as tall as the others.
pub fn list_row<'a, M>(title: impl Into<String>) -> ListRow<'a, M> {
    ListRow {
        title: title.into(),
        matched: Vec::new(),
        subtitle: None,
        subtitle_icon: None,
        lead: None,
        accent: false,
        shape: Shape::default(),
        chips: Vec::new(),
        detail: None,
        keys: Vec::new(),
        toggle: None,
        end: None,
        forget: None,
        selected: false,
        pointed: false,
        pressed: false,
        danger: false,
        disabled: false,
        lifted: false,
        on_press: None,
        on_point: None,
        preview: None,
        tip: None,
    }
}

/// A row still being found: a tiled two-line row's place, its parts as skeletons, its title's
/// `share` of the words' room and its subtitle that much of it again.
pub fn loading_row<'a, M: 'a>(look: &Look, share: f32) -> Element<'a, M> {
    let tile = widget::container(skeleton(look, Bone::Block(Size::ControlMd, Radius::Control)))
        .width(f32::from(Size::ControlMd.px()));
    let words = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(shared(look, share, skeleton(look, Bone::Line(Type::BodyStrong))))
        .push(shared(look, share * share, skeleton(look, Bone::Line(Type::Small))));
    let content = row(look, PARTS).center().width(Extent::Fill).push(tile).push(words);
    let view = widget::container(middle(look.scale, content))
        .width(Length::Fill)
        .height(f32::from(Size::RowTwoLine.px()))
        .padding(Inset::x(INSET).padding());
    probe::component("ListRow", ["two-line", "loading", ""], Fixed::HEIGHT, view)
}

/// `bone` across `share` of the room it gets, on whole device pixels.
fn shared<'a, M: 'a>(look: &Look, share: f32, bone: Element<'a, M>) -> Element<'a, M> {
    Element::new(super::room::Share {
        content: bone,
        of: share,
        scale: look.scale,
    })
}

impl<'a, M: Clone + 'a> ListRow<'a, M> {
    /// The characters of the title a query matched, by their place in it, lit in the accent.
    #[must_use]
    pub fn matched(self, matched: impl IntoIterator<Item = Range<usize>>) -> Self {
        ListRow {
            matched: matched.into_iter().collect(),
            ..self
        }
    }

    /// A second line under the title: the row is two lines tall.
    #[must_use]
    pub fn subtitle(self, subtitle: impl Into<String>) -> Self {
        ListRow {
            subtitle: Some(subtitle.into()),
            ..self
        }
    }

    /// A symbol before the subtitle, the subtitle's 16, 4 from its words: a fact about it at a
    /// glance (a lock on a secured network, a device's battery).
    #[must_use]
    pub fn subtitle_icon(self, glyph: Icon) -> Self {
        ListRow {
            subtitle_icon: Some(glyph),
            ..self
        }
    }

    /// A short fact at the row's end, in mono: a device path, a size, a code.
    #[must_use]
    pub fn detail(self, detail: impl Into<String>) -> Self {
        ListRow {
            detail: Some(detail.into()),
            ..self
        }
    }

    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        ListRow {
            lead: Some(Lead::Symbol(icon)),
            ..self
        }
    }

    /// The symbol on an icon tile, `Sm` beside one line and `Md` beside two.
    #[must_use]
    pub fn tile(self, icon: Icon) -> Self {
        ListRow {
            lead: Some(Lead::Tile(icon)),
            ..self
        }
    }

    /// The first letter of `name` on an icon tile: an app that names no symbol.
    #[must_use]
    pub fn initial(self, name: impl Into<String>) -> Self {
        ListRow {
            lead: Some(Lead::Initial(name.into())),
            ..self
        }
    }

    /// The tile's symbol in the accent: a row in use, the network connected.
    #[must_use]
    pub fn accent(self) -> Self {
        ListRow { accent: true, ..self }
    }

    /// Two lines tall with a title alone too, so every row's words start in one column.
    #[must_use]
    pub fn tall(mut self) -> Self {
        self.shape.tall = true;
        self
    }

    /// The subtitle right under the title, with no gap.
    #[must_use]
    pub fn tight(mut self) -> Self {
        self.shape.tight = true;
        self
    }

    /// 16 after its tile, not 12, clear of an app's own icon.
    #[must_use]
    pub fn clear(mut self) -> Self {
        self.shape.clear = true;
        self
    }

    /// A chip near the row's end, after the chips before it: a fact about the row that matters at
    /// a glance (Default, Too small, Done).
    #[must_use]
    pub fn chip(mut self, kind: ChipKind, label: impl Into<String>) -> Self {
        self.chips.push(Fact {
            kind,
            label: label.into(),
            symbol: None,
        });
        self
    }

    /// [`ListRow::chip`] whose words its symbol already says: the symbol alone, `label` its name.
    #[must_use]
    pub fn symbol_chip(mut self, kind: ChipKind, glyph: Icon, label: impl Into<String>) -> Self {
        self.chips.push(Fact {
            kind,
            label: label.into(),
            symbol: Some(glyph),
        });
        self
    }

    /// The keys that take it from anywhere, as `Ctrl+Enter`: a keycap each, at its end.
    #[must_use]
    pub fn keys(self, combination: &'a str) -> Self {
        ListRow {
            keys: keycap::keys(combination),
            ..self
        }
    }

    /// A switch at its end: the row is the control, and a press on either sends
    /// [`ListRow::on_press`].
    #[must_use]
    pub fn toggle(self, on: bool) -> Self {
        ListRow {
            toggle: Some(on),
            ..self
        }
    }

    /// Taking it opens a page of its own: a chevron at its end.
    #[must_use]
    pub fn opens(self) -> Self {
        ListRow {
            end: Some(End::Opens),
            ..self
        }
    }

    /// A check mark at the end when picked; the room for it is kept when not, so the rows' ends
    /// line up.
    #[must_use]
    pub fn checked(self, checked: bool) -> Self {
        ListRow {
            end: Some(End::Picked(checked)),
            ..self
        }
    }

    /// A checkbox's box at its end, the row the control: one of many things to tick.
    #[must_use]
    pub fn ticked(self, ticked: bool) -> Self {
        ListRow {
            end: Some(End::Ticked(ticked)),
            ..self
        }
    }

    /// Taking it adds it: a + in its tick's room while the row is current.
    #[must_use]
    pub fn adds(self) -> Self {
        ListRow {
            end: Some(End::Adds),
            ..self
        }
    }

    /// Saved, so it can be forgotten: a × in its tick's room, shown while the row is current,
    /// sending `message`, as Delete on the row does.
    #[must_use]
    pub fn forget(self, message: M) -> Self {
        ListRow {
            end: Some(End::Forgets),
            forget: Some(message),
            ..self
        }
    }

    /// The row the keyboard is on: lit.
    #[must_use]
    pub fn selected(self, selected: bool) -> Self {
        ListRow { selected, ..self }
    }

    /// The current row, put there by the pointer ([`ListRow::on_point`]): it shows what the
    /// current row shows and keeps its colours at rest.
    #[must_use]
    pub fn pointed(self, pointed: bool) -> Self {
        ListRow { pointed, ..self }
    }

    /// Whether Enter holds it down.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        ListRow { pressed, ..self }
    }

    /// A row whose action can't be taken back (Shut down): its content in `error`, and lit it lies
    /// on `error`.
    #[must_use]
    pub fn danger(self) -> Self {
        ListRow { danger: true, ..self }
    }

    /// It can't be taken, and the keys pass over it.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        ListRow { disabled, ..self }
    }

    /// Lifted by a drag: the row it passes over shows through it.
    #[must_use]
    pub fn lifted(self, lifted: bool) -> Self {
        ListRow { lifted, ..self }
    }

    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        ListRow {
            on_press: Some(message),
            ..self
        }
    }

    /// `message` when there is one; a row without one takes no press.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        ListRow {
            on_press: message,
            ..self
        }
    }

    /// What the pointer moving onto it sends: the app puts the keyboard on it
    /// ([`ListRow::pointed`]), so one row is current at a time.
    #[must_use]
    pub fn on_point(self, message: M) -> Self {
        ListRow {
            on_point: Some(message),
            ..self
        }
    }

    /// Shown as if the pointer were on it, whatever the pointer does: the specimen's view of hover
    /// and press.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        ListRow {
            preview: Some(preview),
            ..self
        }
    }

    /// A tip under its line, how to do what it is about faster: one whole sentence naming its keys
    /// as `[Key]`. A press on it leaves the row as it is.
    #[must_use]
    pub fn tip(self, said: impl Into<String>) -> Self {
        let tip = Tip {
            said: said.into(),
            symbol: true,
        };
        ListRow { tip: Some(tip), ..self }
    }

    /// [`ListRow::tip`] without a tip's symbol: its rail alone.
    #[must_use]
    pub fn plain_tip(self, said: impl Into<String>) -> Self {
        let tip = Tip {
            said: said.into(),
            symbol: false,
        };
        ListRow { tip: Some(tip), ..self }
    }

    pub fn view(mut self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let takes = self.on_press.is_some() && !self.disabled;
        let lit = self.selected && !self.disabled;
        let pin = self.preview.map(Preview::pin);
        let pressed = (self.pressed || self.preview == Some(Preview::Pressed)) && takes;
        let rest = self.grown(look, self.rest(look));
        let shining = (!self.disabled).then(|| self.grown(look, self.lit(look)));
        let on_press = if takes { self.on_press.take() } else { None };
        let pressable = widget::button(rest)
            .width(Length::Fill)
            .height(if self.tip.is_some() {
                Length::Shrink
            } else {
                Length::Fixed(f32::from(self.height().px()))
            })
            .padding(Inset::x(INSET).padding())
            .on_press_maybe(on_press)
            .style(move |_theme: &Theme, _status| widget::button::Style {
                background: None,
                border: Border::default().rounded(radius(ROW_RADIUS)),
                shadow: Shadow::default(),
                snap: true,
                ..widget::button::Style::default()
            });
        let shade = Shade {
            colour: c.on_surface,
            enabled: takes || self.preview.is_some(),
            pin,
            // Lit, a press is the fill's own.
            presses: !lit,
        };
        let mut view = match shining {
            Some(copy) => {
                let copy = widget::container(copy)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Inset::x(INSET).padding());
                light::lighting(
                    look,
                    pressable.into(),
                    copy.into(),
                    self.fill(look),
                    lit,
                    pressed,
                    Some(shade),
                )
            }
            None => pressable.into(),
        };
        if let Some(forget) = self.forget.take() {
            view = self.forgettable(look, view, forget);
        }
        if let Some(message) = self.on_point.take() {
            view = widget::mouse_area(view).on_enter(message).into();
        }
        if self.lifted {
            view = Element::new(Room {
                row: view,
                gap: 0.0,
                standing: Standing {
                    opacity: Opacity::Subdued.value(),
                    ..Standing::SETTLED
                },
                scale: look.scale,
            });
        }
        let fixed = if self.tip.is_some() { Fixed::NONE } else { Fixed::HEIGHT };
        probe::component("ListRow", self.variant(), fixed, view)
    }

    fn two_lines(&self) -> bool {
        self.subtitle.is_some() || self.shape.tall
    }

    fn height(&self) -> Size {
        if self.two_lines() { Size::RowTwoLine } else { Size::Row }
    }

    /// Its lines, its lead, then what else sets where its parts are.
    fn variant(&self) -> [&'static str; 3] {
        let lines = if self.two_lines() { "two-line" } else { "one-line" };
        let lead = match self.lead {
            None => "",
            Some(Lead::Symbol(_)) => "icon",
            Some(Lead::Tile(_) | Lead::Initial(_)) => "tile",
        };
        let last = if self.tip.is_some() {
            "tip"
        } else if self.danger {
            "danger"
        } else if self.subtitle_icon.is_some() {
            "subtitle-icon"
        } else if self.shape.tall && self.subtitle.is_none() {
            "title-alone"
        } else if self.shape.tight {
            "tight"
        } else {
            ""
        };
        [lines, lead, last]
    }

    /// Whether it is the current row, put there by the keyboard or the pointer.
    fn current(&self) -> bool {
        self.selected || self.pointed || self.preview.is_some()
    }

    fn rest(&self, look: &Look) -> Inks {
        let c = look.colors;
        let picked = self.end == Some(End::Picked(true)) || self.end == Some(End::Ticked(true));
        let dim = color::alpha(c.on_surface, Opacity::DisabledContent.value());
        let (ink, muted) = if self.disabled {
            (dim, dim)
        } else if self.danger {
            (c.error, c.error)
        } else {
            (c.on_surface, c.on_surface_variant)
        };
        let picked = picked && !self.disabled;
        let title = if picked {
            color::recipe(&c, look.mode, &tokens::PRIMARY_LIT)
        } else {
            ink
        };
        Inks {
            ink,
            title,
            muted,
            tick: title,
            keys: if self.disabled {
                KeycapTone::Dimmed
            } else {
                KeycapTone::Rest
            },
            glows: picked,
            current: self.current(),
        }
    }

    fn lit(&self, look: &Look) -> Inks {
        let c = look.colors;
        let (ink, keys) = if self.danger {
            (c.on_error, KeycapTone::Rest)
        } else {
            (c.on_secondary_container, KeycapTone::Lit)
        };
        Inks {
            ink,
            title: ink,
            muted: color::alpha(ink, Opacity::SubduedText.value()),
            tick: ink,
            keys,
            glows: false,
            current: self.current(),
        }
    }

    /// What it lies on lit.
    fn fill(&self, look: &Look) -> light::Fill {
        let c = look.colors;
        let (rest, pressed) = if self.danger {
            (c.error, c.error_pressed)
        } else {
            let pressed = color::recipe(&c, look.mode, &tokens::SECONDARY_CONTAINER_PRESSED);
            (c.secondary_container, pressed)
        };
        light::Fill {
            rest,
            pressed,
            corner: ROW_RADIUS,
        }
    }

    /// Its line, with its tip under it: under the tip it keeps what its line keeps under its words.
    fn grown(&self, look: &Look, inks: Inks) -> Element<'a, M> {
        let held = self.held(look, inks);
        let Some(tip) = &self.tip else {
            return held;
        };
        let held = widget::container(held).height(f32::from(self.height().px()));
        let said = if tip.symbol {
            banner::tip_line(tip.said.clone())
        } else {
            banner::line(BannerTone::Tip, tip.said.clone())
        };
        let foot = if self.two_lines() { Space::S8 } else { Space::S12 };
        widget::column![held, widget::opaque(said.view(look))]
            .width(Length::Fill)
            .padding(Inset::NONE.bottom(foot).padding())
            .into()
    }

    /// What it holds, across it, in `inks`.
    fn held(&self, look: &Look, inks: Inks) -> Element<'a, M> {
        // As tall as the row, so each part is centred on the row's height, whatever is beside it.
        let parts = row(look, PARTS).center().width(Extent::Fill).height(Extent::Fill);
        let lead = self.lead(look, inks);
        let parts = match lead {
            Some(lead) if self.shape.clear && !matches!(self.lead, Some(Lead::Symbol(_))) => {
                let rest = self.ends(look, inks, parts.push(self.words(look, inks)));
                row(look, Space::S16)
                    .center()
                    .width(Extent::Fill)
                    .height(Extent::Fill)
                    .push(lead)
                    .push(rest)
            }
            Some(lead) => self.ends(look, inks, parts.push(lead).push(self.words(look, inks))),
            None => self.ends(look, inks, parts.push(self.words(look, inks))),
        };
        parts.into()
    }

    fn lead(&self, look: &Look, inks: Inks) -> Option<Element<'a, M>> {
        let two = self.two_lines();
        let size = if two { TileSize::Md } else { TileSize::Sm };
        let tile = match self.lead.as_ref()? {
            Lead::Symbol(glyph) => {
                let size = if two {
                    tokens::TWO_LINE_ICON
                } else {
                    Type::BodyStrong.icon()
                };
                return Some(icon(look, *glyph, size, inks.ink));
            }
            Lead::Tile(glyph) => icon_tile(*glyph, size),
            Lead::Initial(name) => initial_tile(name, size),
        };
        let tile = if self.accent { tile.accent() } else { tile };
        Some(tile.view(&self.seen(look)))
    }

    /// `look` as what it holds is drawn with: dimmed while it is disabled.
    fn seen(&self, look: &Look) -> Look {
        if self.disabled {
            look.faded(Opacity::DisabledContent.value())
        } else {
            *look
        }
    }

    /// The title over its subtitle.
    fn words(&self, look: &Look, inks: Inks) -> Element<'a, M> {
        let title = if self.matched.is_empty() {
            line(self.title.clone(), Type::BodyStrong, inks.title)
        } else {
            marked(
                self.title.clone(),
                Type::BodyStrong,
                inks.title,
                self.matched.clone(),
                look.colors.primary,
            )
        };
        let title: Element<'a, M> = if inks.glows {
            let drawn = Drawn::Line(self.title.clone(), Type::BodyStrong);
            lit_content(look, title, drawn, true, Tone::Accent, ContentGlow::Label).into()
        } else {
            title
        };
        let gap = if self.shape.tight {
            Gap::NONE
        } else {
            Gap::from(Space::S4)
        };
        let words = stack(look, gap).width(Extent::Fill).push(title);
        let Some(subtitle) = self.subtitle.clone() else {
            return words.into();
        };
        let said = line(subtitle, Type::Small, inks.muted);
        match self.subtitle_icon {
            None => words.push(said),
            Some(glyph) => words.push(
                row(look, Space::S4)
                    .center()
                    .width(Extent::Fill)
                    .push(icon(look, glyph, Type::Small.icon(), inks.muted))
                    .push(said),
            ),
        }
        .into()
    }

    /// `parts` with what is at the row's end after them: chips, the detail, keys, a switch, then
    /// what taking it does.
    fn ends(&self, look: &Look, inks: Inks, mut parts: crate::layout::Row<'a, M>) -> crate::layout::Row<'a, M> {
        for fact in &self.chips {
            let fact_chip = chip(fact.kind, fact.label.clone());
            let fact_chip = match fact.symbol {
                Some(glyph) => fact_chip.icon(glyph).icon_only(),
                None => fact_chip,
            };
            parts = parts.push(fact_chip.view(&self.seen(look)));
        }
        if let Some(detail) = &self.detail {
            parts = parts.push(line(detail.clone(), Type::Mono, inks.muted));
        }
        if !self.keys.is_empty() {
            parts = parts.push(
                row(look, Space::S4)
                    .center()
                    .extend(self.keys.iter().map(|key| toned_keycap(look, *key, inks.keys))),
            );
        }
        if let Some(on) = self.toggle {
            let message = if self.disabled { None } else { self.on_press.clone() };
            parts = parts.push(switch(on).on_toggle_maybe(message).view(look));
        }
        let Some(end) = self.end else {
            return parts;
        };
        let size = Type::BodyStrong.icon();
        let mark = match end {
            End::Opens => icon(look, Icon::ChevronRight, size, inks.muted),
            End::Ticked(ticked) => box_alone(look, ticked, !self.disabled),
            End::Picked(true) => icon(look, Icon::Check, size, inks.tick),
            End::Adds if inks.current => icon(look, Icon::Add, size, inks.title),
            End::Adds | End::Picked(false) | End::Forgets => widget::Space::new()
                .width(f32::from(size.px()))
                .height(f32::from(size.px()))
                .into(),
        };
        parts.push(mark)
    }

    /// `view` with the × that forgets it over its tick's room.
    fn forgettable(&self, look: &Look, view: Element<'a, M>, forget: M) -> Element<'a, M> {
        let cross = icon_button(Icon::Close, "Forget")
            .kind(Kind::Text)
            .size(ButtonSize::Sm)
            .explained()
            .on_press(forget)
            .view(look);
        let fade = (Duration::Micro, Easing::Standard);
        let timing = Timing {
            comes: fade,
            goes: fade,
        };
        let shown = self.current() && !self.disabled;
        let side = f32::from(Size::ControlSm.px());
        let room = f32::from(Type::BodyStrong.icon().px());
        let from_end = f32::from(INSET.px()) + room - side - look.scale.centre(room - side);
        let from_top = look.scale.centre(f32::from(self.height().px()) - side);
        let placed = widget::container(fading(look, cross, shown, timing))
            .width(Length::Fill)
            .align_right(Length::Fill)
            .padding(iced::Padding {
                top: from_top,
                right: from_end,
                ..iced::Padding::ZERO
            });
        widget::Stack::with_children([view, placed.into()])
            .width(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests;
