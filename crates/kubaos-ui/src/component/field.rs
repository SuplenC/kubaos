//! The one-line text field, and its label and note.
//!
//! The app owns the field's value and its editing: it keeps the [`Caret`], turns keys into edits,
//! and gives the field both on every view, so real keys, a scripted tour and the tests all go
//! through one code path.
//!
//! # Owns
//!
//! - Drawing it ([`field`]): the value or the placeholder, the selection, a steady caret that
//!   strikes on and glows while you type, sideways scrolling that keeps the caret in view.
//! - Turning the pointer's presses and drags into [`Pointer`]s, measured on the text it draws.
//! - What goes round it: its label ([`labelled`]) and its [`note`].
//!
//! # Not here
//!
//! - The value, the caret and the edits: the app.

use std::fmt;
use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size as IcedSize;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::mouse::click;
use iced::advanced::renderer;
use iced::advanced::svg;
use iced::advanced::svg::Renderer as _;
use iced::advanced::text;
use iced::advanced::text::Paragraph as _;
use iced::advanced::text::Renderer as _;
use iced::advanced::text::paragraph::Plain;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::keyboard;
use iced::window;

use crate::color;
use crate::component::button::Button;
use crate::control::Fade;
use crate::control::rise;
use crate::elevation::Sunken;
use crate::focus::Light;
use crate::focus::Neon;
use crate::focus::Tone;
use crate::focus::bands;
use crate::focus::fade;
use crate::icon::Icon;
use crate::icon::symbol;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::fill;
use crate::layout::row;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::probe::Role;
use crate::snap::snap;
use crate::snap::snapped;
use crate::text as type_style;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

mod glow;

use glow::Struck;
use glow::Typing;

/// How a field shows its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Editable.
    Normal,
    /// The value is wrong: the error colour, with the reason in the note under it.
    Invalid,
    /// Read-only: dimmed. It lights and selects, and never edits.
    Locked,
    /// Not usable now: grey, with no hover and never lit. Its value can still be selected with the
    /// pointer, and copied.
    Disabled,
}

/// How tall a field is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlSize {
    /// A form's, a dialog's and a search's: `size.control_md`.
    Md,
    /// A list row's: `size.control_sm`, its value and icons `body`'s.
    Sm,
}

impl ControlSize {
    fn height(self) -> f32 {
        f32::from(match self {
            ControlSize::Md => Size::ControlMd.px(),
            ControlSize::Sm => Size::ControlSm.px(),
        })
    }

    /// The type the value and the placeholder are set in.
    fn style(self) -> Type {
        match self {
            ControlSize::Md => Type::BodyLarge,
            ControlSize::Sm => Type::Body,
        }
    }
}

/// Where the caret is in a field's value and what is selected, in `char`s: a field drawn with
/// bullets has one per `char`, so a position means the same thing in the value and on screen.
/// `anchor == pos` is no selection; otherwise the selection runs between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Caret {
    pub pos: usize,
    pub anchor: usize,
}

impl Caret {
    /// The caret at `pos`, nothing selected.
    #[must_use]
    pub fn at(pos: usize) -> Caret {
        Caret { pos, anchor: pos }
    }

    /// Everything selected, the caret at the end.
    #[must_use]
    pub fn all(value: &str) -> Caret {
        Caret {
            pos: value.chars().count(),
            anchor: 0,
        }
    }

    pub fn has_selection(self) -> bool {
        self.pos != self.anchor
    }

    /// The selection as its start and end, in `char`s.
    pub fn range(self) -> (usize, usize) {
        (self.pos.min(self.anchor), self.pos.max(self.anchor))
    }

    /// Held to `value`'s length: the value can change under the caret.
    #[must_use]
    pub fn clamp(self, value: &str) -> Caret {
        let n = value.chars().count();
        Caret {
            pos: self.pos.min(n),
            anchor: self.anchor.min(n),
        }
    }
}

/// What the pointer did in a field, in `char`s of its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointer {
    /// A press at `pos`; with Shift held, `extend` grows the selection to it.
    Press { pos: usize, extend: bool },
    /// A drag from the last press to `pos`.
    Drag(usize),
    /// A double press on the word at `pos`.
    Double(usize),
    /// A triple press: all of it.
    Triple,
}

/// A text field, built up then drawn with [`Field::view`].
pub struct Field<'a, M> {
    value: &'a str,
    placeholder: &'a str,
    icon: Option<Icon>,
    trailing: Option<(Icon, Color)>,
    secret: bool,
    size: ControlSize,
    state: State,
    caret: Option<Caret>,
    on_pointer: Option<Box<dyn Fn(Pointer) -> M + 'a>>,
}

impl<M> fmt::Debug for Field<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Field")
            .field("value", if self.secret { &"<secret>" } else { &self.value })
            .field("placeholder", &self.placeholder)
            .field("icon", &self.icon)
            .field("state", &self.state)
            .field("caret", &self.caret)
            .finish_non_exhaustive()
    }
}

/// A field showing `value`, or the dimmed `placeholder` while it is empty: a hint, never a value
/// that looks typed.
pub fn field<'a, M>(value: &'a str, placeholder: &'a str) -> Field<'a, M> {
    Field {
        value,
        placeholder,
        icon: None,
        trailing: None,
        secret: false,
        size: ControlSize::Md,
        state: State::Normal,
        caret: None,
        on_pointer: None,
    }
}

impl<'a, M: Clone + 'a> Field<'a, M> {
    /// `icon` inside the field, before the text.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        Field {
            icon: Some(icon),
            ..self
        }
    }

    /// `icon` inside the field, after the text, in `color`: another way in, as a fingerprint reader
    /// is.
    #[must_use]
    pub fn trailing(self, icon: Icon, color: Color) -> Self {
        Field {
            trailing: Some((icon, color)),
            ..self
        }
    }

    #[must_use]
    pub fn size(self, size: ControlSize) -> Self {
        Field { size, ..self }
    }

    /// Bullets instead of the value, one per `char`.
    #[must_use]
    pub fn secret(self) -> Self {
        Field { secret: true, ..self }
    }

    #[must_use]
    pub fn state(self, state: State) -> Self {
        Field { state, ..self }
    }

    /// The keyboard is in the field, its caret at `caret`: the focus tube on its edge, and the
    /// caret or the selection. A disabled one given a caret shows only the selection.
    #[must_use]
    pub fn caret(self, caret: Caret) -> Self {
        Field {
            caret: Some(caret),
            ..self
        }
    }

    /// `on_pointer` with each press, drag and double or triple press on the text.
    #[must_use]
    pub fn on_pointer(self, on_pointer: impl Fn(Pointer) -> M + 'a) -> Self {
        Field {
            on_pointer: Some(Box::new(on_pointer)),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let variant = [
            if self.icon.is_some() { "icon" } else { "" },
            match self.size {
                ControlSize::Md => "",
                ControlSize::Sm => "Sm",
            },
            "",
        ];
        let shown = if self.secret {
            "•".repeat(self.value.chars().count())
        } else {
            self.value.to_owned()
        };
        let input = Input {
            caret: self.caret.map(|caret| caret.clamp(self.value)),
            field: self,
            shown,
            look: *look,
        };
        probe::component("Field", variant, Fixed::HEIGHT, Element::new(input))
    }
}

type Paragraph = <Renderer as text::Renderer>::Paragraph;

/// The field itself: its box, its icons, its text, its caret and its light.
struct Input<'a, M> {
    field: Field<'a, M>,
    /// What it draws: the value, or its bullets.
    shown: String,
    /// Where the caret is while the keyboard is in the field, held to the value.
    caret: Option<Caret>,
    look: Look,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts of the pointer and the keyboard that come and go apart: any few hold at once."
)]
struct InputState {
    value: Plain<Paragraph>,
    placeholder: Plain<Paragraph>,
    /// The placeholder and the room it was last fitted to, since measuring isn't free.
    fitted: (String, u32),
    /// How wide the whole placeholder is.
    hint: f32,
    last_click: Option<click::Click>,
    dragging: bool,
    shift: bool,
    hovered: bool,
    hover: Fade,
    invalid: Fade,
    light: Light,
    focused: bool,
    struck: Struck,
    typing: Typing,
    /// What it last drew, so a key's change lights the caret.
    shown: String,
}

/// How far into the value's text `pos` falls, in logical pixels.
fn caret_x(value: &Plain<Paragraph>, pos: usize) -> f32 {
    if pos == 0 {
        return 0.0;
    }
    value
        .raw()
        .grapheme_position(0, pos)
        .map_or_else(|| value.min_width(), |at| at.x)
}

/// What a frame of the field draws with.
struct Paint {
    fill: Color,
    line: Color,
    /// How far lit, 0 to 1.
    lit: f32,
    /// How far its tone has gone from the accent's to the error's.
    invalid: f32,
    value: Color,
    placeholder: Color,
    icon: Color,
    trailing: Color,
}

impl<M> Input<'_, M> {
    fn state(&self) -> State {
        self.field.state
    }

    fn style(&self) -> Type {
        self.field.size.style()
    }

    fn disabled(&self) -> bool {
        self.state() == State::Disabled
    }

    /// Whether it is lit: the keyboard is in it, and it can be used.
    fn lit(&self) -> bool {
        self.caret.is_some() && !self.disabled()
    }

    /// How far in its text starts or ends: past an `icon` there, or at the field's own inset.
    fn inset(&self, icon: bool) -> f32 {
        if icon {
            f32::from(Space::S12.px() + self.style().icon().px() + Space::S8.px())
        } else {
            f32::from(Space::S12.px())
        }
    }

    /// Where its text goes in `bounds`: between its insets, its line in the middle of the height.
    fn room(&self, bounds: Rectangle) -> Rectangle {
        let start = self.inset(self.field.icon.is_some());
        let end = self.inset(self.field.trailing.is_some());
        let line = f32::from(self.style().line());
        let scale = self.look.scale;
        let top = scale.to_device((bounds.height - line) / 2.0).floor() / scale.factor();
        Rectangle {
            x: bounds.x + start,
            y: bounds.y + top,
            width: (bounds.width - start - end).max(0.0),
            height: line,
        }
    }

    /// The box an icon sits in at either end of `bounds`, and the icon in it.
    fn mark(&self, bounds: Rectangle, trailing: bool) -> (Rectangle, Rectangle) {
        let side = f32::from(self.style().icon().px());
        let inset = f32::from(Space::S12.px());
        let width = side + 2.0 * inset;
        let x = if trailing {
            bounds.x + bounds.width - width
        } else {
            bounds.x
        };
        let slot = Rectangle { x, width, ..bounds };
        let top = self.look.scale.centre(bounds.height - side);
        let icon = Rectangle::new(Point::new(x + inset, bounds.y + top), IcedSize::new(side, side));
        (slot, icon)
    }

    /// The icons it has, each with the end it is at.
    fn marks(&self) -> impl Iterator<Item = (Icon, bool)> {
        let leading = self.field.icon.map(|icon| (icon, false));
        let trailing = self.field.trailing.map(|(icon, _)| (icon, true));
        leading.into_iter().chain(trailing)
    }

    /// How far the text is scrolled left, so the caret stays in view.
    fn offset(&self, state: &InputState, room: Rectangle) -> f32 {
        let Some(caret) = self.caret else {
            return 0.0;
        };
        (caret_x(&state.value, caret.pos) + self.look.scale.thin() / 2.0 - room.width).max(0.0)
    }

    /// The caret's line in `bounds`.
    fn caret_at(&self, state: &InputState, bounds: Rectangle, pos: usize) -> Rectangle {
        let scale = self.look.scale;
        let room = self.room(bounds);
        let thin = scale.thin();
        let height = f32::from(tokens::CARET_HEIGHT);
        let x = caret_x(&state.value, pos).min(room.width - thin / 2.0);
        Rectangle {
            x: bounds.x + scale.snap(room.x - bounds.x + x - thin / 2.0),
            y: bounds.y + scale.snap((bounds.height - height) / 2.0),
            width: thin,
            height,
        }
    }

    /// The `char` position nearest `x`.
    fn pos_at(&self, state: &InputState, room: Rectangle, x: f32) -> usize {
        let local = x - room.x + self.offset(state, room);
        let count = self.shown.chars().count();
        if local <= 0.0 {
            return 0;
        }
        if local >= state.value.min_width() {
            return count;
        }
        state
            .value
            .raw()
            .hit_test(Point::new(local, room.height / 2.0))
            .map_or(count, |hit| {
                let byte = hit.cursor().min(self.shown.len());
                self.shown
                    .get(..byte)
                    .map_or(count, |start| start.chars().count())
                    .min(count)
            })
    }

    /// Sends each of its states toward where it is now.
    fn refresh(&self, state: &mut InputState, now: Instant) {
        let motion = self.look.motion;
        let on = |on: bool| if on { 1.0 } else { 0.0 };
        state.hover.to(on(state.hovered && !self.disabled()), motion, now);
        state.invalid.to(on(self.state() == State::Invalid), motion, now);
        state.light.to(self.lit(), motion, now);
    }

    /// Strikes the caret on as the keyboard comes in, and lights it as the value changes.
    fn follow(&self, state: &mut InputState, now: Instant) {
        let motion = self.look.motion;
        let arrived = self.lit() && !state.focused;
        // Nothing is typed into a read-only field, so its caret never glows.
        let glows = self.lit() && self.state() != State::Locked;
        if arrived {
            state.struck.on(now);
        }
        if glows && arrived {
            state.typing.on(motion, Struck::lasts(motion), now);
        } else if glows && state.shown != self.shown {
            state.typing.on(motion, std::time::Duration::ZERO, now);
        }
        state.focused = self.lit();
        state.shown.clone_from(&self.shown);
    }

    /// When it next has a frame to draw: at `now` while it moves, later while the caret's glow
    /// holds, or never.
    fn next(&self, state: &InputState, now: Instant) -> Option<Instant> {
        let motion = self.look.motion;
        let moving = state.hover.moving(motion, now)
            || state.invalid.moving(motion, now)
            || state.light.moving(motion, now)
            || state.struck.moving(motion, now);
        if moving {
            return Some(now);
        }
        state.typing.next(motion, now)
    }

    fn paint(&self, state: &InputState, now: Instant) -> Paint {
        let look = &self.look;
        let c = &look.colors;
        let trailing = self.field.trailing.map_or(c.on_surface_variant, |(_, color)| color);
        if self.disabled() {
            let container = color::alpha(c.on_surface, Opacity::DisabledContainer.value());
            let content = color::alpha(c.on_surface, Opacity::DisabledContent.value());
            return Paint {
                fill: container,
                line: container,
                lit: 0.0,
                invalid: 0.0,
                value: content,
                placeholder: content,
                icon: content,
                trailing: content,
            };
        }
        let motion = look.motion;
        let lit = state.light.value(motion, now);
        let invalid = state.invalid.value(motion, now);
        let locked = self.state() == State::Locked;
        let dim = if locked { Opacity::Locked.value() } else { 1.0 };
        let sunken = if locked { Sunken::LOCKED } else { Sunken::INPUT };
        let rest = c.surface_container_high;
        // A field that is wrong keeps its own fill: the error's line is what shows.
        let lifted = color::mix(c.surface_container_highest, rest, invalid);
        let up = lit.max(rise(state.hover.value(motion, now), 0.0));
        Paint {
            fill: color::alpha(color::mix(rest, lifted, up), dim),
            line: color::mix(sunken.line(look), c.error, invalid),
            lit,
            invalid,
            value: if locked { c.on_surface_variant } else { c.on_surface },
            placeholder: color::alpha(c.on_surface_variant, Opacity::PlaceholderText.value()),
            icon: c.on_surface_variant,
            trailing,
        }
    }

    fn draw_box(&self, renderer: &mut Renderer, bounds: Rectangle, paint: &Paint, viewport: &Rectangle) {
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: color::over(paint.line, paint.fill),
                    width: self.look.scale.hairline(),
                    radius: radius(Radius::Control).into(),
                },
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(paint.fill),
        );
        for (glyph, trailing) in self.marks() {
            let ink = if trailing { paint.trailing } else { paint.icon };
            let (_, at) = self.mark(bounds, trailing);
            renderer.draw_svg(
                svg::Svg::new(symbol(glyph, self.style().icon(), self.look.scale))
                    .color(Color { a: 1.0, ..ink })
                    .opacity(ink.a),
                at,
                *viewport,
            );
        }
    }

    fn draw_text(
        &self,
        renderer: &mut Renderer,
        state: &InputState,
        room: Rectangle,
        paint: &Paint,
        viewport: &Rectangle,
    ) {
        // A layer's clip replaces its parent's instead of narrowing it, and a later layer draws over
        // an earlier one: unclipped to the viewport, the text would show past a scroll's edge and
        // over whatever the scroll sits under.
        let Some(clip) = room.intersection(viewport) else {
            return;
        };
        let offset = self.offset(state, room);
        renderer.with_layer(clip, |renderer| {
            if self.shown.is_empty() {
                renderer.fill_paragraph(state.placeholder.raw(), room.position(), paint.placeholder, clip);
                return;
            }
            if let Some(caret) = self.caret.filter(|caret| caret.has_selection()) {
                let (start, end) = caret.range();
                let (from, to) = (caret_x(&state.value, start), caret_x(&state.value, end));
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: room.x + from - offset,
                            width: to - from,
                            ..room
                        },
                        border: Border::default().rounded(radius(Radius::Small)),
                        ..renderer::Quad::default()
                    },
                    Background::Color(color::alpha(self.look.colors.primary, Opacity::Selection.value())),
                );
            }
            renderer.fill_paragraph(
                state.value.raw(),
                Point::new(room.x - offset, room.y),
                paint.value,
                clip,
            );
        });
    }

    /// The caret, and the glow round it, over the text's layer.
    fn draw_caret(
        &self,
        renderer: &mut Renderer,
        state: &InputState,
        bounds: Rectangle,
        paint: &Paint,
        now: Instant,
        viewport: &Rectangle,
    ) {
        let Some(caret) = self.caret.filter(|caret| !caret.has_selection() && self.lit()) else {
            return;
        };
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let look = &self.look;
        let tone =
            |of: fn(Tone, &Look) -> Color| color::mix(of(Tone::Accent, look), of(Tone::Error, look), paint.invalid);
        let tube = tone(Tone::tube);
        let core = if look.mode == Mode::Light {
            tube
        } else {
            color::mix(tone(Tone::glass), tone(Tone::core), look.signs())
        };
        let brightness = state.struck.value(look.motion, now);
        let glow = state.typing.value(look.motion, now) * look.signs() * brightness;
        let at = self.caret_at(state, bounds, caret.pos);
        let corner = at.width / 2.0;
        renderer.with_layer(clip, |renderer| {
            if glow > 0.0 {
                let near = |d| fade(d, tokens::CARET_NEAR, tokens::CARET_GLOW);
                for (out, opacity) in bands(look.scale, tokens::CARET_NEAR, near) {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: at.expand(out),
                            border: Border {
                                color: color::alpha(tube, opacity * glow),
                                width: out,
                                radius: (corner + out).into(),
                            },
                            snap: true,
                            ..renderer::Quad::default()
                        },
                        Background::Color(Color::TRANSPARENT),
                    );
                }
            }
            renderer.fill_quad(
                renderer::Quad {
                    bounds: at,
                    border: Border::default().rounded(corner),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(color::alpha(core, brightness)),
            );
        });
    }
}

impl<M> Widget<M, Theme, Renderer> for Input<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<InputState>()
    }

    fn state(&self) -> tree::State {
        let now = Instant::now();
        let invalid = if self.field.state == State::Invalid { 1.0 } else { 0.0 };
        tree::State::new(InputState {
            value: Plain::default(),
            placeholder: Plain::default(),
            fitted: (String::new(), 0),
            hint: 0.0,
            last_click: None,
            dragging: false,
            shift: false,
            hovered: false,
            hover: Fade::new(0.0, Duration::Short, now),
            invalid: Fade::new(invalid, Duration::Short, now),
            light: Light::new(self.lit(), now),
            focused: self.lit(),
            struck: Struck::default(),
            typing: Typing::default(),
            shown: self.shown.clone(),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let now = Instant::now();
        let state = tree.state.downcast_mut::<InputState>();
        self.refresh(state, now);
        self.follow(state, now);
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Fill, Length::Fixed(self.field.size.height()))
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let height = self.field.size.height();
        let size = limits.resolve(Length::Fill, height, IcedSize::new(0.0, height));
        let node = snapped(self.look.scale, &layout::Node::new(size));
        let room = self.room(node.bounds()).width;
        let style = self.style();
        let state = tree.state.downcast_mut::<InputState>();
        state.value.update(type_style::one_line(&self.shown, style));
        let fitted = (self.field.placeholder.to_owned(), room.to_bits());
        if state.fitted != fitted {
            state
                .placeholder
                .update(type_style::one_line(self.field.placeholder, style));
            state.hint = state.placeholder.min_width();
            if state.hint > room {
                let cut = type_style::fit(self.field.placeholder, style, room);
                state.placeholder.update(type_style::one_line(&cut, style));
            }
            state.fitted = fitted;
        }
        node
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, _renderer: &Renderer, operation: &mut dyn Operation) {
        let state = tree.state.downcast_ref::<InputState>();
        let bounds = layout.bounds();
        let room = self.room(bounds);
        let (content, advance) = if self.shown.is_empty() {
            (self.field.placeholder, state.hint)
        } else {
            (self.shown.as_str(), state.value.min_width())
        };
        operation.traverse(&mut |operation| {
            for (glyph, trailing) in self.marks() {
                let (slot, at) = self.mark(bounds, trailing);
                operation.custom(None, slot, &mut Role::Box);
                let mut icon = Role::Icon {
                    name: glyph.name().to_owned(),
                };
                operation.traverse(&mut |operation| operation.custom(None, at, &mut icon));
            }
            if content.is_empty() {
                return;
            }
            // What the field says is its room's: longer than that it scrolls, or ends in an
            // ellipsis, so it is never wider than the room.
            let mut words = Role::Text {
                content: content.to_owned(),
                natural: kubaos_geometry::Size {
                    width: advance.min(room.width),
                    height: room.height,
                },
            };
            operation.custom(None, room, &mut words);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let room = self.room(bounds);
        let state = tree.state.downcast_mut::<InputState>();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => state.shift = modifiers.shift(),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let (Some(on_pointer), Some(at)) = (&self.field.on_pointer, cursor.position_over(bounds)) else {
                    return;
                };
                let press = click::Click::new(at, mouse::Button::Left, state.last_click);
                state.last_click = Some(press);
                let pos = self.pos_at(state, room, at.x);
                let pointer = match press.kind() {
                    click::Kind::Single => Pointer::Press {
                        pos,
                        extend: state.shift,
                    },
                    click::Kind::Double => Pointer::Double(pos),
                    click::Kind::Triple => Pointer::Triple,
                };
                state.dragging = matches!(pointer, Pointer::Press { .. });
                shell.publish(on_pointer(pointer));
                shell.capture_event();
            }
            // The cursor, not the event's position: in a scrolled page the cursor is where the
            // field is drawn, the event's position is where it is in the window.
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let hovered = cursor.is_over(bounds);
                if hovered != state.hovered {
                    state.hovered = hovered;
                    shell.request_redraw();
                }
                if state.dragging
                    && let Some(on_pointer) = &self.field.on_pointer
                    && let Some(at) = cursor.position()
                {
                    let pos = self.pos_at(state, room, at.x);
                    if self.caret.is_none_or(|caret| caret.pos != pos) {
                        shell.publish(on_pointer(Pointer::Drag(pos)));
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => state.dragging = false,
            Event::Mouse(mouse::Event::CursorLeft) if state.hovered => {
                state.hovered = false;
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => match self.next(state, *now) {
                Some(at) if at <= *now => shell.request_redraw(),
                Some(at) => shell.request_redraw_at(at),
                None => {}
            },
            _ => {}
        }
        self.refresh(state, Instant::now());
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<InputState>();
        let now = Instant::now();
        let bounds = layout.bounds();
        let paint = self.paint(state, now);
        self.draw_box(renderer, bounds, &paint, viewport);
        self.draw_text(renderer, state, self.room(bounds), &paint, viewport);
        self.draw_caret(renderer, state, bounds, &paint, now, viewport);
        if paint.lit > 0.0 {
            Neon::between(&self.look, Radius::Control, Tone::Accent, Tone::Error, paint.invalid)
                .draw(renderer, bounds, paint.lit, 0.0, viewport);
        }
    }
}

/// What sits at a field's label's right.
pub enum Action<'a, M> {
    /// A button: a Text one hangs its padding past the row's end, so its label ends on the field's
    /// edge.
    Button(Button<'a, M>),
    /// Anything else, a keycap say, ending on the field's edge.
    Part(Element<'a, M>),
}

impl<M> fmt::Debug for Action<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Action::Button(_) => "Button",
            Action::Part(_) => "Part",
        })
    }
}

impl<'a, M> From<Button<'a, M>> for Action<'a, M> {
    fn from(button: Button<'a, M>) -> Self {
        Action::Button(button)
    }
}

impl<'a, M> From<Element<'a, M>> for Action<'a, M> {
    fn from(part: Element<'a, M>) -> Self {
        Action::Part(part)
    }
}

/// `control` under its label, with an optional small action at the label's right (a Show toggle,
/// a small button) and an optional note under it. The label's row is as tall as a small button
/// whether or not there is one, so fields side by side line up.
pub fn labelled<'a, M: Clone + 'a>(
    look: &Look,
    label: &'a str,
    action: Option<Action<'a, M>>,
    control: impl Into<Element<'a, M>>,
    note: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let c = look.colors;
    let mut head = row(look, Gap::NONE)
        .center()
        .height(Extent::Fixed(Size::ControlSm))
        .push(type_style::text(label, Type::Label, c.on_surface_variant))
        .push(fill());
    head = match action {
        None => head,
        Some(Action::Part(part)) => head.push(part),
        Some(Action::Button(button)) => match button.hang() {
            Some(by) => head.hang_end(by).push(button.view(look)),
            None => head.push(button.view(look)),
        },
    };
    // A container of its own, which the geometry check sees through: the label's row, the control
    // and the note are the Labelled's own. Each lands on whole device pixels, as a stack's
    // children do.
    let mut column = iced::widget::column![
        crate::snap::snap(look.scale, head),
        crate::snap::snap(look.scale, control)
    ]
    .spacing(f32::from(Space::S4.px()));
    if let Some(note) = note {
        column = column.push(crate::snap::snap(look.scale, note));
    }
    let view: Element<'a, M> = column.into();
    probe::component("Labelled", ["", "", ""], Fixed::NONE, view)
}

/// A note under a field: `message` in the error colour when `invalid`, otherwise muted.
pub fn note<'a, M: 'a>(look: &Look, message: impl Into<String>, invalid: bool) -> Element<'a, M> {
    let c = look.colors;
    let words = type_style::text(
        message.into(),
        Type::Small,
        if invalid { c.error } else { c.on_surface_variant },
    );
    let view = iced::widget::container(snap(look.scale, words)).width(Length::Fill);
    probe::component("Note", ["", "", ""], Fixed::NONE, view)
}

#[cfg(test)]
mod tests;
