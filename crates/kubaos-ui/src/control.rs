//! The state model every control shares (`docs/DESIGN.md`, "States"): rest, hovered, pressed, lit
//! and disabled, each its own colours, computed from the live tone.
//!
//! Hovered and pressed are quiet. A control with a fill of its own moves that fill toward its
//! pressed fill: [`rise`] of the way, `opacity.hover` / `opacity.press` of it under the pointer and
//! all of it pressed, over [`Duration::Short`] as the pointer comes and goes and
//! [`Duration::Micro`] as a press goes down. A control with no surface of its own takes the state
//! layer instead, a faint shape of `on_surface`, as far as the same rise. Lit, focused from the
//! keyboard, its fill and its label fade to their lit colours over [`Duration::Short`], those of
//! the signs on or off as the scene has them; the line and the glow are the focus ring's
//! ([`crate::focus`]).
//!
//! # Owns
//!
//! - [`Fill`] and [`Ink`], a control's fill and label in each state and look, [`rise`] and
//!   [`state_layer`], what each shows.
//! - [`control`]: the widget that keeps a control's pointer, press, light, pick and hold, lays its
//!   fill or state layer under its content (or has its [`Face`] draw what lies there), gives the
//!   content its label colour (a text with no colour of its own, a symbol drawn by
//!   [`crate::icon::inked`]) and runs a held control's fill, or its [`HoldRing`], over
//!   [`Duration::Hold`].
//! - Picked or on ([`Control::checked`]): a switch's, a checkbox's or a toggling chip's value,
//!   fading from its colours while off to its own over [`Duration::Short`].
//!
//! # Not here
//!
//! - The line inside the edge and the glow outside it: [`crate::focus`]. Which roles a control
//!   takes in each state: the control (a [`crate::component::button`]'s kinds).
//! - Which control has focus, and whether a key holds it: the app.

use std::cell::Cell;
use std::slice;
use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;

use crate::color;
use crate::component::Pin;
use crate::focus::Light;
use crate::look::Corner;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::scale::Scale;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;

mod ring;

pub use self::ring::HoldRing;

/// A control's own fill in each state and look: at rest, lit with the signs on and off, and
/// pressed. Hovered is part way to pressed ([`rise`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fill {
    pub rest: Color,
    pub lit: Color,
    pub lit_off: Color,
    pub pressed: Color,
}

impl Fill {
    /// A fill that keeps its colour lit, moving only toward `pressed`.
    pub fn steady(rest: Color, pressed: Color) -> Fill {
        Fill {
            rest,
            lit: rest,
            lit_off: rest,
            pressed,
        }
    }

    /// The fill `lit` of the way lit, with the signs `signs` of the way on, `rise` of the way to
    /// its pressed fill.
    pub fn shown(&self, lit: f32, signs: f32, rise: f32) -> Color {
        let lit_fill = color::mix(self.lit_off, self.lit, signs);
        color::mix(color::mix(self.rest, lit_fill, lit), self.pressed, rise)
    }
}

/// A control's label and symbol colour: at rest, and lit with the signs on and off. A pointer's
/// hover and press leave it at rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub rest: Color,
    pub lit: Color,
    pub lit_off: Color,
}

impl Ink {
    /// The same colour in every state.
    pub fn steady(colour: Color) -> Ink {
        Ink {
            rest: colour,
            lit: colour,
            lit_off: colour,
        }
    }

    /// The label `lit` of the way lit, with the signs `signs` of the way on.
    pub fn shown(&self, lit: f32, signs: f32) -> Color {
        color::mix(self.rest, color::mix(self.lit_off, self.lit, signs), lit)
    }
}

/// How far a control's fill has gone toward its pressed fill: `hover` of the way under the pointer
/// gives `opacity.hover` / `opacity.press` of it, `press` of the way down all of it, so hovered is
/// the smaller step in the direction a press goes.
pub fn rise(hover: f32, press: f32) -> f32 {
    (hover * Opacity::Hover.value() / Opacity::Press.value()).max(press)
}

/// The state layer at `rise`: `on_surface` at `opacity.press` once all the way, the faint shape a
/// control with no surface of its own takes under the pointer.
pub fn state_layer(look: &Look, rise: f32) -> Color {
    color::alpha(look.colors.on_surface, Opacity::Press.value() * rise)
}

/// Where a control stands at one moment, each 0 to 1: how far lit, how brightly the signs burn, how
/// far its fill has gone toward its pressed fill ([`rise`]), how far down a press is and how far
/// picked, with the label colour it shows ([`Ink`], dimmed when disabled).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    pub lit: f32,
    pub signs: f32,
    pub rise: f32,
    pub press: f32,
    pub checked: f32,
    pub enabled: bool,
    pub ink: Color,
}

impl Moment {
    /// How much of the neon shows: lit, with the signs on.
    pub fn on(&self) -> f32 {
        self.lit * self.signs
    }
}

/// What a control draws under its content in place of a plain fill, where its shape is no single
/// fill: a switch's track and knob, a checkbox's box beside its label.
pub trait Face {
    /// Draws the face in the control's `bounds` as it stands at `moment`.
    fn draw(&self, renderer: &mut Renderer, bounds: Rectangle, moment: Moment);
}

/// What a held control fills with as it is held, and its label over that fill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoldFill {
    pub fill: Color,
    pub ink: Color,
}

/// `content`, a control with corners `corner` whose label and symbols take `ink`: pressable once
/// it is given an action. Its builder says the rest: [`Control::fill`], [`Control::focused`] and
/// the rest.
pub fn control<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    corner: impl Into<Corner>,
    ink: Ink,
) -> Control<'a, M> {
    Control {
        look: *look,
        content: content.into(),
        corner: corner.into(),
        ink,
        fill: None,
        off_fill: None,
        off_ink: None,
        tinted: false,
        inherits: false,
        press_picks: false,
        dims_ink: false,
        part: false,
        follows: false,
        face: None,
        checked: None,
        focused: false,
        key_pressed: false,
        on_press: None,
        hold: None,
        held: None,
        ring: None,
        pin: None,
        least: 0.0,
        enabled: false,
    }
}

/// A control in the state model, built by [`control`]; it becomes an [`Element`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a control states apart: focused, key pressed and enabled each frame, tinted and inheriting by what it is."
)]
pub struct Control<'a, M> {
    look: Look,
    content: Element<'a, M>,
    corner: Corner,
    ink: Ink,
    fill: Option<Fill>,
    off_fill: Option<Fill>,
    off_ink: Option<Ink>,
    tinted: bool,
    inherits: bool,
    press_picks: bool,
    dims_ink: bool,
    part: bool,
    follows: bool,
    face: Option<Box<dyn Face + 'a>>,
    checked: Option<bool>,
    focused: bool,
    key_pressed: bool,
    on_press: Option<M>,
    hold: Option<(M, HoldFill)>,
    held: Option<(f32, HoldFill)>,
    ring: Option<HoldRing>,
    pin: Option<Pin>,
    least: f32,
    enabled: bool,
}

impl<M> std::fmt::Debug for Control<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Control")
            .field("corner", &self.corner)
            .field("ink", &self.ink)
            .field("fill", &self.fill)
            .field("off_fill", &self.off_fill)
            .field("off_ink", &self.off_ink)
            .field("tinted", &self.tinted)
            .field("checked", &self.checked)
            .field("focused", &self.focused)
            .field("key_pressed", &self.key_pressed)
            .field("pin", &self.pin)
            .finish_non_exhaustive()
    }
}

impl<'a, M: Clone + 'a> Control<'a, M> {
    /// Its own fill in each state. Without one it takes the state layer.
    #[must_use]
    pub fn fill(self, fill: Fill) -> Self {
        Control {
            fill: Some(fill),
            ..self
        }
    }

    /// Its fill is a tint of its tone, not a surface: hovered and pressed, the state layer lies
    /// over it, as far as it is on ([`Control::checked`]).
    #[must_use]
    pub fn tinted(self) -> Self {
        Control { tinted: true, ..self }
    }

    /// Whether it is picked or on: its [`Face`] is told how far, and its fill and label fade from
    /// their colours while off ([`Control::off_fill`], [`Control::off_ink`]) to its own as it turns
    /// on, over [`Duration::Short`].
    #[must_use]
    pub fn checked(self, checked: bool) -> Self {
        Control {
            checked: Some(checked),
            ..self
        }
    }

    /// Its fill while it is off ([`Control::checked`]): a toggling chip's Neutral.
    #[must_use]
    pub fn off_fill(self, fill: Fill) -> Self {
        Control {
            off_fill: Some(fill),
            ..self
        }
    }

    /// Its label colour while it is off ([`Control::checked`]): a toggling chip's Neutral, or an
    /// unpicked checkbox's mark, which shows none of it.
    #[must_use]
    pub fn off_ink(self, ink: Ink) -> Self {
        Control {
            off_ink: Some(ink),
            ..self
        }
    }

    /// Draws `face` under its content in place of a fill: a shape no single fill makes.
    #[must_use]
    pub fn face(self, face: impl Face + 'a) -> Self {
        Control {
            face: Some(Box::new(face)),
            ..self
        }
    }

    /// Its label and symbols take the colour of the control round it, not an ink of its own: a
    /// chip's close button, whose symbol is the chip's label colour as the chip lights.
    #[must_use]
    pub fn inherits_ink(self) -> Self {
        Control { inherits: true, ..self }
    }

    /// A press shows its label as picked ([`Control::checked`]) before letting go picks it: a tab's
    /// words.
    #[must_use]
    pub fn press_picks(self) -> Self {
        Control {
            press_picks: true,
            ..self
        }
    }

    /// Disabled, its label keeps its own colour, dimmed, rather than going grey: a tab, which shows
    /// its pick all the same.
    #[must_use]
    pub fn dims_ink(self) -> Self {
        Control { dims_ink: true, ..self }
    }

    /// It is part of a control round it and only lends its content an ink of its own, which lights
    /// and turns on as that control does (a tile's quieter status line): the pointer is the
    /// control's round it.
    #[must_use]
    pub fn part(self) -> Self {
        Control { part: true, ..self }
    }

    /// A part that is hovered and pressed as the control round it is, its fill or face showing
    /// that one's pointer and press as its own: a choice card's mark.
    #[must_use]
    pub fn follows(self) -> Self {
        Control {
            part: true,
            follows: true,
            ..self
        }
    }

    /// Whether the keyboard is on it.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Control { focused, ..self }
    }

    /// Whether a key holds it down: Enter or Space on a focused control, which presses its fill
    /// and holds a held control.
    #[must_use]
    pub fn key_pressed(self, pressed: bool) -> Self {
        Control {
            key_pressed: pressed,
            ..self
        }
    }

    /// `message` when the pointer presses it and lets go over it; disabled when `None` and it is
    /// not held.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Control {
            on_press: message,
            ..self
        }
    }

    /// Held, not pressed: `message` once it has been held for [`Duration::Hold`], by the pointer
    /// or a key ([`Control::key_pressed`]), its body filling from its start meanwhile with `fill`.
    /// Let go early, the fill runs back over [`Duration::Short`]; once it has acted it empties the
    /// same way.
    #[must_use]
    pub fn on_hold(self, message: M, fill: HoldFill) -> Self {
        Control {
            hold: Some((message, fill)),
            ..self
        }
    }

    /// Drawn `held` of the way through its hold, 0 to 1, whatever the pointer does: a sample's.
    #[must_use]
    pub fn held(self, held: f32, fill: HoldFill) -> Self {
        Control {
            held: Some((held.clamp(0.0, 1.0), fill)),
            ..self
        }
    }

    /// Its hold shown as `ring` round its circle rather than as a fill: a held icon button's. The
    /// ring shows only while it is held, in place of its lit line and glow, and is gone at once as
    /// it is let go.
    #[must_use]
    pub fn hold_ring(self, ring: HoldRing) -> Self {
        Control {
            ring: Some(ring),
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does: the specimen's view of them.
    #[must_use]
    pub(crate) fn pin(self, pin: Option<Pin>) -> Self {
        Control { pin, ..self }
    }

    /// Whether it takes the pointer with no action of its own: one whose press the app reads
    /// from round it, timing a hold of its own.
    #[must_use]
    pub fn enabled(self, enabled: bool) -> Self {
        Control { enabled, ..self }
    }

    /// Never narrower than `least`, its content centred in it on a whole device pixel.
    #[must_use]
    pub fn least_width(self, least: f32) -> Self {
        Control { least, ..self }
    }
}

impl<'a, M: Clone + 'a> From<Control<'a, M>> for Element<'a, M> {
    fn from(control: Control<'a, M>) -> Self {
        let enabled = control.enabled || control.on_press.is_some() || control.hold.is_some() || control.held.is_some();
        Element::new(Pressable {
            look: control.look,
            content: control.content,
            corner: control.corner,
            ink: control.ink,
            fill: control.fill,
            off_fill: control.off_fill,
            off_ink: control.off_ink,
            tinted: control.tinted,
            inherits: control.inherits,
            press_picks: control.press_picks,
            dims_ink: control.dims_ink,
            part: control.part,
            follows: control.follows,
            face: control.face,
            checked: control.checked,
            enabled,
            focused: control.focused && enabled,
            key_pressed: control.key_pressed && control.focused && enabled,
            on_press: control.on_press,
            hold: control.hold,
            held: control.held,
            ring: control.ring,
            pin: control.pin,
            least: control.least,
        })
    }
}

/// A value fading to the last it was given over a duration and a curve, under the motion settings.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fade {
    from: f32,
    to: f32,
    at: Instant,
    duration: Duration,
}

impl Fade {
    pub(crate) fn new(value: f32, duration: Duration, now: Instant) -> Fade {
        Fade {
            from: value,
            to: value,
            at: now,
            duration,
        }
    }

    pub(crate) fn to(&mut self, to: f32, motion: Motion, now: Instant) {
        if (to - self.to).abs() <= f32::EPSILON {
            return;
        }
        self.from = self.value(motion, now);
        self.to = to;
        self.at = now;
    }

    pub(crate) fn value(&self, motion: Motion, now: Instant) -> f32 {
        let t = motion.progress(self.duration, Easing::Standard, now.saturating_duration_since(self.at));
        self.from + (self.to - self.from) * t
    }

    pub(crate) fn moving(&self, motion: Motion, now: Instant) -> bool {
        now.saturating_duration_since(self.at) < motion.duration(self.duration)
            && (self.to - self.from).abs() > f32::EPSILON
    }
}

/// How far a held control's fill has gone: running on toward full on `linear` over what is left of
/// [`Duration::Hold`] while it is held, back to empty over [`Duration::Short`] on `standard`
/// otherwise.
#[derive(Debug, Clone, Copy)]
struct Holding {
    filling: bool,
    from: f32,
    at: Instant,
}

impl Holding {
    fn value(&self, motion: Motion, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.at);
        if self.filling {
            // A hold is a timer, not a move: reduce motion keeps it whole, the speed setting
            // divides it.
            let total = motion.no_reduced().duration(Duration::Hold).as_secs_f32();
            if total <= 0.0 {
                return 1.0;
            }
            (self.from + elapsed.as_secs_f32() / total).min(1.0)
        } else {
            self.from * (1.0 - motion.progress(Duration::Short, Easing::Standard, elapsed))
        }
    }

    fn start(&mut self, motion: Motion, now: Instant) {
        if !self.filling {
            *self = Holding {
                filling: true,
                from: self.value(motion, now),
                at: now,
            };
        }
    }

    fn release(&mut self, motion: Motion, now: Instant) {
        if self.filling {
            *self = Holding {
                filling: false,
                from: self.value(motion, now),
                at: now,
            };
        }
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        self.filling || self.value(motion, now) > 0.0
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "The control's facts, as `Control` states them apart."
)]
struct Pressable<'a, M> {
    look: Look,
    content: Element<'a, M>,
    corner: Corner,
    ink: Ink,
    fill: Option<Fill>,
    off_fill: Option<Fill>,
    off_ink: Option<Ink>,
    tinted: bool,
    inherits: bool,
    press_picks: bool,
    dims_ink: bool,
    part: bool,
    follows: bool,
    face: Option<Box<dyn Face + 'a>>,
    checked: Option<bool>,
    enabled: bool,
    focused: bool,
    key_pressed: bool,
    on_press: Option<M>,
    hold: Option<(M, HoldFill)>,
    held: Option<(f32, HoldFill)>,
    ring: Option<HoldRing>,
    pin: Option<Pin>,
    least: f32,
}

thread_local! {
    /// The hover and press of the control whose content is being drawn, which a part that
    /// [`Control::follows`] it shows as its own. Drawing is on one thread, one control inside
    /// another, so each lends its own to what it holds and gives the outer one's back after.
    static AROUND: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
}

/// A control's pointer, press, light and hold.
struct State {
    hovered: bool,
    pointer_down: bool,
    key_down: bool,
    light: Light,
    hover: Fade,
    press: Fade,
    checked: Fade,
    holding: Holding,
    ring: Ringed,
}

/// Whether a control's hold is drawn as a ring, and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ringed {
    /// No ring: its hold fills it, or it has none.
    No,
    /// A ring while the hold fills.
    Live,
    /// A ring a sample pins part way round.
    Pinned,
}

/// Whether the control whose tree this is shows its hold ring now: held, its ring in place of its
/// lit line and glow, which [`crate::focus`] leaves out meanwhile.
pub(crate) fn rings(tree: &Tree) -> bool {
    if tree.tag != tree::Tag::of::<State>() {
        return false;
    }
    let state = tree.state.downcast_ref::<State>();
    match state.ring {
        Ringed::No => false,
        Ringed::Live => state.holding.filling,
        Ringed::Pinned => true,
    }
}

impl<M> Pressable<'_, M> {
    /// How its hold is drawn: a ring pinned where a sample holds it part way, enabled.
    fn ringed(&self) -> Ringed {
        if self.ring.is_none() {
            Ringed::No
        } else if self.enabled && self.held.is_some_and(|(held, _)| held > 0.0) {
            Ringed::Pinned
        } else {
            Ringed::Live
        }
    }

    /// Whether the pointer is over it and whether it is pressed, as the pin or the pointer and the
    /// keys have it.
    fn targets(&self, state: &State) -> (f32, f32) {
        if !self.enabled {
            return (0.0, 0.0);
        }
        let (hovered, pressed) = match self.pin {
            Some(Pin::Hovered) => (true, false),
            Some(Pin::Pressed) => (true, true),
            None => (state.hovered, (state.pointer_down && state.hovered) || self.key_pressed),
        };
        (f32::from(u8::from(hovered)), f32::from(u8::from(pressed)))
    }

    /// How far picked it is to end: all of it unless it says otherwise.
    fn checked_target(&self) -> f32 {
        f32::from(u8::from(self.checked.unwrap_or(true)))
    }

    fn settle(&self, state: &mut State, now: Instant) {
        let motion = self.look.motion;
        let (hover, press) = self.targets(state);
        state.hover.to(hover, motion, now);
        state.press.to(press, motion, now);
        state.checked.to(self.checked_target(), motion, now);
        state.light.to(self.focused, motion, now);
        state.ring = self.ringed();
        if self.hold.is_some() {
            if self.key_pressed && !state.key_down {
                state.holding.start(motion, now);
            } else if !self.key_pressed && state.key_down && !state.pointer_down {
                state.holding.release(motion, now);
            }
        }
        state.key_down = self.key_pressed;
    }

    fn moving(&self, state: &State, now: Instant) -> bool {
        let motion = self.look.motion;
        state.light.moving(motion, now)
            || state.hover.moving(motion, now)
            || state.press.moving(motion, now)
            || state.checked.moving(motion, now)
            || (self.hold.is_some() && state.holding.moving(motion, now))
    }

    /// Its fill and label colour `lit` of the way lit with the signs `signs` of the way on, `rise`
    /// of the way to its pressed fill and `checked` of the way on; dimmed when disabled. One that
    /// inherits its ink takes `around`, the colour of the control round it.
    fn shown(&self, lit: f32, signs: f32, rise: f32, checked: f32, around: Color) -> (Color, Color) {
        let c = &self.look.colors;
        // The share of an off ink that shows: an unpicked checkbox's mark is none of it.
        let shows = self
            .off_ink
            .map_or(1.0, |ink| 1.0 + (ink.rest.a - 1.0) * (1.0 - checked));
        let on = self.ink.shown(lit, signs);
        let ink = self
            .off_ink
            .map_or(on, |off| color::mix(off.shown(lit, signs), on, checked));
        let (fill, ink) = if self.enabled {
            let fill = match (self.fill, self.off_fill) {
                (Some(on), Some(off)) => color::mix(off.shown(lit, signs, rise), on.shown(lit, signs, rise), checked),
                (Some(on), None) => on.shown(lit, signs, rise),
                (None, _) => state_layer(&self.look, rise),
            };
            (fill, ink)
        } else {
            let fill = match self.fill {
                Some(_) => color::alpha(c.on_surface, Opacity::DisabledContainer.value()),
                None => Color::TRANSPARENT,
            };
            let dimmed = Opacity::DisabledContent.value();
            let ink = if self.dims_ink {
                color::alpha(ink, ink.a * dimmed)
            } else {
                color::alpha(c.on_surface, dimmed * shows)
            };
            (fill, ink)
        };
        (fill, if self.inherits { around } else { ink })
    }
}

/// How far in content `width` wide sits in a control at least `least` wide: centred on a whole
/// device pixel, or none where the content is the wider.
fn centre_offset(scale: Scale, least: f32, width: f32) -> f32 {
    if least > width {
        scale.centre(least - width)
    } else {
        0.0
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Pressable<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let now = Instant::now();
        let mut state = State {
            hovered: false,
            pointer_down: false,
            key_down: self.key_pressed,
            light: Light::new(self.focused, now),
            hover: Fade::new(0.0, Duration::Short, now),
            press: Fade::new(0.0, Duration::Micro, now),
            checked: Fade::new(self.checked_target(), Duration::Short, now),
            holding: Holding {
                filling: false,
                from: 0.0,
                at: now,
            },
            ring: self.ringed(),
        };
        // A pinned state shows at once: nothing moved to it.
        let (hover, press) = self.targets(&state);
        state.hover = Fade::new(hover, Duration::Short, now);
        state.press = Fade::new(press, Duration::Micro, now);
        tree::State::new(state)
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        self.settle(state, Instant::now());
        tree.diff_children(slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    // A parent that sets its width (a stacked button bar's full-width buttons) holds it wider
    // than it needs, as `least` does, and its content is centred in that width too.
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let held = limits.min().width;
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits.loose());
        let size = node.size();
        let least = self.least.max(held);
        let width = size.width.max(least);
        let node = node.move_to((centre_offset(self.look.scale, least, size.width), 0.0));
        layout::Node::with_children(Size::new(width, size.height), vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        let now = Instant::now();
        let motion = self.look.motion;
        // A control inside it (a chip's close button) takes the pointer from it: under the pointer
        // that one answers, and this one rests.
        let inner = layout.children().next().is_some_and(|content| {
            self.content
                .as_widget()
                .mouse_interaction(&tree.children[0], content, cursor, viewport, renderer)
                != mouse::Interaction::default()
        });
        let over = cursor.is_over(layout.bounds()) && !inner && !self.part;
        let captured = shell.is_event_captured();
        let state = tree.state.downcast_mut::<State>();
        let was = self.targets(state);
        state.hovered = over;
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over && self.enabled && !captured => {
                state.pointer_down = true;
                if self.hold.is_some() {
                    state.holding.start(motion, now);
                }
                if self.hold.is_some() || self.on_press.is_some() {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.pointer_down => {
                state.pointer_down = false;
                if self.hold.is_some() {
                    if !self.key_pressed {
                        state.holding.release(motion, now);
                    }
                } else if over && let Some(message) = &self.on_press {
                    shell.publish(message.clone());
                }
            }
            Event::Window(iced::window::Event::RedrawRequested(at)) => {
                if let Some((message, _)) = &self.hold
                    && state.holding.filling
                    && state.holding.value(motion, *at) >= 1.0
                {
                    shell.publish(message.clone());
                    state.holding = Holding {
                        filling: false,
                        from: 1.0,
                        at: *at,
                    };
                }
                if self.moving(state, *at) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
        // The pointer leaving lets a held control go, as letting go does.
        if self.hold.is_some() && state.pointer_down && !over && !self.key_pressed {
            state.holding.release(motion, now);
        }
        if was != self.targets(state) || self.moving(state, now) {
            self.settle(state, now);
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let inner = layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |content| {
                self.content
                    .as_widget()
                    .mouse_interaction(&tree.children[0], content, cursor, viewport, renderer)
            });
        if inner == mouse::Interaction::default() && self.enabled && !self.part && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            inner
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(content) = layout.children().next() else {
            return;
        };
        let now = Instant::now();
        let motion = self.look.motion;
        let state = tree.state.downcast_ref::<State>();
        let signs = self.look.signs();
        let lit = state.light.value(motion, now);
        let (hover, press) = if self.follows {
            AROUND.get()
        } else {
            (state.hover.value(motion, now), state.press.value(motion, now))
        };
        let rise = rise(hover, press);
        let picked = state.checked.value(motion, now);
        let checked = if self.press_picks { picked.max(press) } else { picked };
        let (fill, ink) = self.shown(lit, signs, rise, checked, style.text_color);
        let bounds = layout.bounds();
        let shape = Border::default().rounded(radius(self.corner));
        let quad = |renderer: &mut Renderer, colour: Color| {
            if colour.a > 0.0 {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        border: shape,
                        snap: true,
                        ..renderer::Quad::default()
                    },
                    Background::Color(colour),
                );
            }
        };
        if let Some(face) = &self.face {
            let moment = Moment {
                lit,
                signs,
                rise,
                press,
                checked,
                enabled: self.enabled,
                ink,
            };
            face.draw(renderer, bounds, moment);
        } else {
            quad(renderer, fill);
            if self.tinted && self.enabled {
                quad(renderer, state_layer(&self.look, rise * checked));
            }
        }
        let inked = renderer::Style { text_color: ink };
        let lent = AROUND.replace((hover, press));
        self.content
            .as_widget()
            .draw(&tree.children[0], renderer, theme, &inked, content, cursor, viewport);
        AROUND.set(lent);
        let (held, hold_fill) = match (self.held, &self.hold) {
            (Some((held, fill)), _) => (held, fill),
            (None, Some((_, fill))) => (state.holding.value(motion, now), *fill),
            (None, None) => return,
        };
        if held <= 0.0 || !self.enabled {
            return;
        }
        if let Some(ring) = self.ring {
            if self.held.is_some() || state.holding.filling {
                ring::draw(renderer, bounds, ring, held, self.look.scale);
            }
            return;
        }
        // The fill and a copy of the content in the fill's own label colour, cut at how far it
        // has gone, so the words read on either side of its edge; the clip is the straight edge.
        let swept = Rectangle {
            width: bounds.width * held,
            ..bounds
        };
        let Some(clip) = swept.intersection(viewport) else {
            return;
        };
        renderer.with_layer(clip, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: shape,
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(hold_fill.fill),
            );
            let over_fill = renderer::Style {
                text_color: hold_fill.ink,
            };
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &over_fill,
                content,
                cursor,
                viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let content = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], content, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
