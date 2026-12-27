//! The neon focus: the keyboard's place on screen, the focused control lit as a neon sign, one line
//! inside its edge and a glow outside it, in the control's own tone.
//!
//! The line is drawn inside the control's box, at its corner, over its outline and all it holds, so
//! there is only ever one line and nothing dark between it and the glow: on a control without a
//! fill, the tube, [`tokens::FOCUS_TUBE`] wide; on one filled with its tone, the tone's core,
//! [`Scale::thin`] wide. The glow fades out from the control's edge over [`tokens::FOCUS_NEAR`]
//! and, faintly, [`tokens::FOCUS_FAR`]. Neither takes layout space: focus moving never moves
//! anything. Focus is a state of the control, drawn as part of it: the glow is always its full
//! size, clipped by whatever clips the control and covered by whatever is drawn over it.
//!
//! Lit has two looks, and the scene picks one: with the signs on (at night) the line burns and the
//! glow shows; with them off (by day always, and at night while a power change has the lights out)
//! the line is the tone's unlit glass and nothing glows. A key pressed on a lit control swells its
//! glow to [`tokens::FOCUS_PRESSED_GLOW`] times the lit one, and a tube with nothing filled under
//! it runs white-hot, to its core.
//!
//! # Owns
//!
//! - [`focus_ring`] and its [`Tone`]s, the glow's opacity out from the edge ([`glow`], [`rings`]),
//!   and how the light comes and goes ([`Light`]): a fade over [`Duration::Short`] on
//!   [`Easing::Standard`], never the flicker, which is for power changes.
//! - Lit content's glow ([`lit_content`]): a control's label and symbol drawn in its tone, or a
//!   label on its fill, glowing round their letters and strokes.
//! - A thin lit line's glow ([`line_glow`]): a banner's or a collapsible's rail, the echo along a
//!   sheet's top edge; and a lit arc's ([`arc`]).
//!
//! # Not here
//!
//! - Which control has focus, and whether a key holds it: the app, which moves it with Tab and the
//!   arrows.
//! - A control's own fills and labels in each state: the control.
//! - The stutter and reduce-motion settings: [`Motion`], which the app puts in its [`Look`].

use std::cell::Cell;
use std::slice;
use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Pixels;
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
use iced::advanced::svg;
use iced::advanced::text;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment;

use crate::color;
use crate::icon::Icon;
use crate::icon::Morph;
use crate::icon::symbol;
use crate::look::Corner;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::motion::Tween;
use crate::scale::Scale;
use crate::snap::snapped;
use crate::text::advance;
use crate::text::fit;
use crate::text::font;
use crate::text::line_height;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Radius;
use crate::tokens::Type;

/// The tone a control's neon lights in: its own, so focus never hides what a control is for or
/// what is wrong with it (`docs/DESIGN.md`, "States").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The accent: every control without a tone of its own.
    Accent,
    /// The cold accent: a choice card and a picked picture, where the accent already means
    /// picked, and a `Cold` chip.
    Cold,
    /// The error colour: a field whose value is wrong.
    Error,
    /// A control in the success tone.
    Success,
    /// A control in the warning tone.
    Warning,
    /// A control marking what is shared off the machine.
    Sharing,
    /// A `Danger` control, burning on its fixed tone.
    BurnError,
    /// A `Success` control, burning on its fixed tone.
    BurnSuccess,
    /// A `Warning` control, burning on its fixed tone.
    BurnWarning,
}

impl Tone {
    /// The tube's colour, and the glow's.
    pub fn tube(self, look: &Look) -> Color {
        let c = &look.colors;
        match self {
            Tone::Accent => c.primary,
            Tone::Cold => c.cold,
            Tone::Error => c.error,
            Tone::Success => c.success,
            Tone::Warning => c.warning,
            Tone::Sharing => c.sharing,
            Tone::BurnError => c.burn_error,
            Tone::BurnSuccess => c.burn_success,
            Tone::BurnWarning => c.burn_warning,
        }
    }

    /// The core: the line inside a fill's edge with the signs on, and where a hot tube runs to.
    pub fn core(self, look: &Look) -> Color {
        let c = &look.colors;
        let recipe = |r| color::recipe(c, look.mode, r);
        match self {
            Tone::Accent => color::derived(c, tokens::PRIMARY_CORE),
            Tone::Cold => color::derived(c, tokens::COLD_CORE),
            Tone::Error => color::derived(c, tokens::ERROR_CORE),
            Tone::Success => color::derived(c, tokens::SUCCESS_CORE),
            Tone::Warning => color::derived(c, tokens::WARNING_CORE),
            Tone::Sharing => color::derived(c, tokens::SHARING_CORE),
            Tone::BurnError => recipe(&tokens::BURN_ERROR_LINE),
            Tone::BurnSuccess => recipe(&tokens::BURN_SUCCESS_LINE),
            Tone::BurnWarning => recipe(&tokens::BURN_WARNING_LINE),
        }
    }

    /// The tube with the signs off: solid glass, the tone unlit by night and its line by day.
    pub fn glass(self, look: &Look) -> Color {
        let recipe = match self {
            Tone::Accent => &tokens::PRIMARY_GLASS,
            Tone::Cold => &tokens::COLD_GLASS,
            Tone::Error => &tokens::ERROR_GLASS,
            Tone::Success => &tokens::SUCCESS_GLASS,
            Tone::Warning => &tokens::WARNING_GLASS,
            Tone::Sharing => &tokens::SHARING_GLASS,
            Tone::BurnError => &tokens::BURN_ERROR_GLASS,
            Tone::BurnSuccess => &tokens::BURN_SUCCESS_GLASS,
            Tone::BurnWarning => &tokens::BURN_WARNING_GLASS,
        };
        color::recipe(&look.colors, look.mode, recipe)
    }

    /// The core with the signs off, inside a fill's edge: the tone unlit, glass on its own fill.
    pub fn unlit(self, look: &Look) -> Color {
        let recipe = match self {
            Tone::Accent => &tokens::PRIMARY_UNLIT,
            Tone::Cold => &tokens::COLD_UNLIT,
            Tone::Error => &tokens::ERROR_UNLIT,
            Tone::Success => &tokens::SUCCESS_UNLIT,
            Tone::Warning => &tokens::WARNING_UNLIT,
            Tone::Sharing => &tokens::SHARING_UNLIT,
            Tone::BurnError | Tone::BurnSuccess | Tone::BurnWarning => return self.glass(look),
        };
        color::recipe(&look.colors, look.mode, recipe)
    }
}

/// `content`, a control whose corners are `corner`, lit in `tone` when `focused`: the tube inside
/// its edge and the glow outside. The builder's methods say what the control is:
/// [`FocusRing::filled`] for one filled with its tone, [`FocusRing::pressed`] while a key holds it.
pub fn focus_ring<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    corner: impl Into<Corner>,
    focused: bool,
    tone: Tone,
) -> FocusRing<'a, M> {
    FocusRing {
        look: *look,
        content: content.into(),
        corner: corner.into(),
        focused,
        tone,
        filled: false,
        line: None,
        pressed: false,
        hot: false,
    }
}

/// A control's focus ring, built by [`focus_ring`]; it becomes an [`Element`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "Four facts a control states apart: focused and pressed each frame, filled and hot by what it is."
)]
pub struct FocusRing<'a, M> {
    look: Look,
    content: Element<'a, M>,
    corner: Corner,
    focused: bool,
    tone: Tone,
    filled: bool,
    line: Option<(Color, Color)>,
    pressed: bool,
    hot: bool,
}

impl<M> std::fmt::Debug for FocusRing<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FocusRing")
            .field("corner", &self.corner)
            .field("focused", &self.focused)
            .field("tone", &self.tone)
            .field("filled", &self.filled)
            .field("pressed", &self.pressed)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> FocusRing<'a, M> {
    /// Whether the control is filled with its tone's colour (a `Filled` button, a tile that is on):
    /// its line is then the tone's core inside the fill's edge, the thin stroke wide. A control
    /// that fills or empties while lit (a switch, a tile) fades its line between the two over
    /// [`Duration::Short`], as its fill does.
    #[must_use]
    pub fn filled(self, filled: bool) -> Self {
        FocusRing { filled, ..self }
    }

    /// The line's colours on a filled control whose fill has line roles of its own, with the signs
    /// on and off, in place of the tone's core and unlit core.
    #[must_use]
    pub fn line(self, lit: Color, glass: Color) -> Self {
        FocusRing {
            line: Some((lit, glass)),
            ..self
        }
    }

    /// Whether a key holds the control down: lit, its glow swells, and a hot tube runs to its core.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        FocusRing { pressed, ..self }
    }

    /// A tube with nothing filled under it (a Text button, an empty box): a key's press runs it
    /// white-hot, to the core.
    #[must_use]
    pub fn hot(self) -> Self {
        FocusRing { hot: true, ..self }
    }
}

impl<'a, M: 'a> From<FocusRing<'a, M>> for Element<'a, M> {
    fn from(ring: FocusRing<'a, M>) -> Self {
        let look = ring.look;
        let tone = ring.tone;
        let (core, unlit) = ring.line.unwrap_or_else(|| (tone.core(&look), tone.unlit(&look)));
        let width = if ring.filled {
            look.scale.thin()
        } else {
            look.scale.stroke(tokens::FOCUS_TUBE)
        };
        Element::new(Ring {
            content: ring.content,
            glow: tone.tube(&look),
            open: color::mix(tone.glass(&look), tone.tube(&look), look.signs()),
            full: color::mix(unlit, core, look.signs()),
            filled: ring.filled,
            core: ring.hot.then(|| tone.core(&look)),
            width,
            signs: look.signs(),
            focused: ring.focused,
            pressed: ring.pressed,
            corner: ring.corner,
            scale: look.scale,
            motion: look.motion,
        })
    }
}

/// The glow's opacity `d` logical pixels outside the control's edge: the near glow and the far
/// one, each fading from its opacity at the edge to nothing at its reach.
pub fn glow(d: f32) -> f32 {
    let near = fade(d, tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY);
    let far = fade(d, tokens::FOCUS_FAR, tokens::FOCUS_FAR_OPACITY);
    1.0 - (1.0 - near) * (1.0 - far)
}

/// A glow's opacity `d` logical pixels out from the edge, where it is `opacity`, gone at `reach`.
pub(crate) fn fade(d: f32, reach: u16, opacity: f32) -> f32 {
    let reach = f32::from(reach);
    if d >= reach {
        return 0.0;
    }
    opacity * (1.0 - d / reach).powi(2)
}

/// The glow at `scale`, as bands that all start at the control's edge
/// and reach a device pixel further out each: each band's reach, in logical pixels outside the
/// control, and its opacity. Laid over one another they make [`glow`] at the middle of every device
/// pixel out. Bands, not rings side by side, so no two edges meet along a curve: each one's outer
/// edge is smoothed once, with every wider band whole under it, and the corners show no seams.
pub fn rings(scale: Scale) -> impl Iterator<Item = (f32, f32)> {
    rings_at(scale, 1.0)
}

/// [`rings`] for the glow `gain` times as bright, as far as fully opaque: a key's press swells it.
pub fn rings_at(scale: Scale, gain: f32) -> impl Iterator<Item = (f32, f32)> {
    bands(scale, tokens::FOCUS_FAR, move |d| glow(d) * gain)
}

/// Any glow at `scale` as bands, as [`rings`] draws a control's: `opacity` `d` logical pixels out
/// from the edge, gone at `reach`.
pub(crate) fn bands(scale: Scale, reach: u16, opacity: impl Fn(f32) -> f32) -> impl Iterator<Item = (f32, f32)> {
    let hairline = scale.hairline();
    let count = device_reach(reach, scale);
    let at = move |i: u16| {
        if i >= count {
            return 0.0;
        }
        opacity(hairline * (f32::from(i) + 0.5)).min(1.0)
    };
    (0..count).map(move |i| {
        // Every band out to this one covers this device pixel, so this one adds what takes the
        // glow from the next pixel out's to its own.
        let opacity = 1.0 - (1.0 - at(i)) / (1.0 - at(i + 1)).max(f32::EPSILON);
        (hairline * (f32::from(i) + 1.0), opacity)
    })
}

/// How many whole device pixels `logical` pixels reach at `scale`, rounded up.
fn device_reach(logical: u16, scale: Scale) -> u16 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "A glow's reach in device pixels: small, positive and rounded up first."
    )]
    let count = (f32::from(logical) * scale.factor() - 1e-3).ceil().max(0.0) as u16;
    count
}

/// How brightly the line and its glow show, 0 to 1, as focus comes and goes: a fade over
/// [`Duration::Short`] on [`Easing::Standard`] both ways, never the flicker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    focused: bool,
    /// When focus last came or went.
    at: Instant,
    /// The brightness then, which a fade starts from.
    from: f32,
}

impl Light {
    /// At rest, lit when `focused`: a control that shows focused is lit at once, since nothing
    /// moved.
    pub fn new(focused: bool, now: Instant) -> Light {
        Light {
            focused,
            at: now,
            from: if focused { 1.0 } else { 0.0 },
        }
    }

    /// Focus came or went at `now`; the same again changes nothing, so a view can give it on
    /// every frame.
    pub fn to(&mut self, focused: bool, motion: Motion, now: Instant) {
        if focused == self.focused {
            return;
        }
        self.from = self.value(motion, now);
        self.focused = focused;
        self.at = now;
    }

    /// The brightness at `now`.
    pub fn value(&self, motion: Motion, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.at);
        let t = motion.progress(Duration::Short, Easing::Standard, elapsed);
        let to = if self.focused { 1.0 } else { 0.0 };
        self.from + (to - self.from) * t
    }

    /// Whether it is still changing at `now`.
    pub fn moving(&self, motion: Motion, now: Instant) -> bool {
        let elapsed = now.saturating_duration_since(self.at);
        let to = if self.focused { 1.0 } else { 0.0 };
        elapsed < motion.duration(Duration::Short) && (to - self.from).abs() > f32::EPSILON
    }
}

/// A ring's light, how far a key holds it down and how far the control under it has filled.
struct Lit {
    light: Light,
    /// A key's press, 0 to 1, over [`Duration::Micro`].
    press: Tween,
    /// The control's fill, 0 to 1, over [`Duration::Short`].
    fill: Tween,
}

impl Lit {
    fn new(focused: bool, pressed: bool, filled: bool) -> Lit {
        Lit {
            light: Light::new(focused, Instant::now()),
            press: Tween::new(f32::from(u8::from(pressed)), Duration::Micro, Easing::Standard),
            fill: Tween::new(f32::from(u8::from(filled)), Duration::Short, Easing::Standard),
        }
    }

    fn to(&mut self, focused: bool, pressed: bool, filled: bool, motion: Motion) {
        let now = Instant::now();
        self.light.to(focused, motion, now);
        self.press.to(f32::from(u8::from(pressed)), now);
        self.fill.to(f32::from(u8::from(filled)), now);
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        self.light.moving(motion, now) || self.press.moving(now) || self.fill.moving(now)
    }
}

/// A lit edge as drawn: its line inside the edge and its glow outside.
pub(crate) struct Neon {
    /// The glow's colour: the tone.
    glow: Color,
    line: Color,
    width: f32,
    signs: f32,
    corner: Corner,
    scale: Scale,
}

impl Neon {
    /// The tube of a control with nothing filled under it, for a part a widget draws itself.
    pub(crate) fn tube(look: &Look, corner: impl Into<Corner>, tone: Tone) -> Neon {
        Neon {
            glow: tone.tube(look),
            line: color::mix(tone.glass(look), tone.tube(look), look.signs()),
            width: look.scale.stroke(tokens::FOCUS_TUBE),
            signs: look.signs(),
            corner: corner.into(),
            scale: look.scale,
        }
    }

    /// [`Neon::tube`], its tone `t` of the way from `from` to `to`: a field turning invalid.
    pub(crate) fn between(look: &Look, corner: impl Into<Corner>, from: Tone, to: Tone, t: f32) -> Neon {
        let corner = corner.into();
        let (from, to) = (Neon::tube(look, corner, from), Neon::tube(look, corner, to));
        Neon {
            glow: color::mix(from.glow, to.glow, t),
            line: color::mix(from.line, to.line, t),
            ..from
        }
    }

    /// Draws it on `bounds`, `lit` of the way lit and `press` of the way down a key's press.
    pub(crate) fn draw(&self, renderer: &mut Renderer, bounds: Rectangle, lit: f32, press: f32, viewport: &Rectangle) {
        if self.signs > 0.0 {
            let gain = 1.0 + (tokens::FOCUS_PRESSED_GLOW - 1.0) * press;
            for (out, opacity) in rings_at(self.scale, gain) {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: bounds.expand(out),
                        border: Border {
                            color: color::alpha(self.glow, opacity * lit * self.signs),
                            width: out,
                            radius: crate::look::outset(self.corner, out).into(),
                        },
                        snap: true,
                        ..renderer::Quad::default()
                    },
                    Background::Color(Color::TRANSPARENT),
                );
            }
        }
        // The line is the control's edge, over everything the control holds. Left in this layer it
        // would sit under a picture the control holds, since a layer draws its pictures after its
        // quads, and under the layers a control opens of its own (a list's scroll, a stack laid
        // over a picture, a field's text), since a later layer draws over an earlier one. Its own
        // layer, opened after the content's, keeps it on top. A layer's clip replaces its
        // parent's instead of narrowing it, so it is clipped to the viewport by hand, a device
        // pixel wider than the line: the clip has no anti-aliasing, and would cut the line's
        // half-covered outer pixels where a scroll leaves it between device pixels.
        let Some(clip) = bounds.expand(self.scale.hairline()).intersection(viewport) else {
            return;
        };
        renderer.with_layer(clip, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: color::alpha(self.line, lit),
                        width: self.width,
                        radius: radius(self.corner).into(),
                    },
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(Color::TRANSPARENT),
            );
        });
    }
}

struct Ring<'a, M> {
    content: Element<'a, M>,
    /// The glow's colour: the tone.
    glow: Color,
    /// The line's colour with nothing filled under it, and inside the edge of a fill.
    open: Color,
    full: Color,
    filled: bool,
    /// Where a hot tube runs as a key holds it; `None` for one that stays its colour.
    core: Option<Color>,
    /// The line's width in logical pixels, whole device pixels at the scale.
    width: f32,
    /// How brightly the signs burn, 0 to 1.
    signs: f32,
    focused: bool,
    pressed: bool,
    corner: Corner,
    /// The control's box is rounded up to it, so the line on its edge and every band of the glow
    /// land on device pixels too.
    scale: Scale,
    motion: Motion,
}

impl<M> Ring<'_, M> {
    /// The line's colour, `press` of the way down a key's press and `fill` of the way filled.
    fn line(&self, press: f32, fill: f32) -> Color {
        let open = self
            .core
            .map_or(self.open, |core| color::mix(self.open, core, press * self.signs));
        color::mix(open, self.full, fill)
    }
}

impl<M> Widget<M, Theme, Renderer> for Ring<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Lit>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Lit::new(self.focused, self.pressed && self.focused, self.filled))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state
            .downcast_mut::<Lit>()
            .to(self.focused, self.pressed && self.focused, self.filled, self.motion);
        tree.diff_children(slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let node = snapped(
            self.scale,
            &self
                .content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits),
        );
        layout::Node::with_children(node.size(), vec![node])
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
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && tree.state.downcast_ref::<Lit>().moving(self.motion, *now)
        {
            shell.request_redraw();
        }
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
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |content| {
                self.content
                    .as_widget()
                    .mouse_interaction(&tree.children[0], content, cursor, viewport, renderer)
            })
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
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
        }
        let now = Instant::now();
        let state = tree.state.downcast_ref::<Lit>();
        let lit = state.light.value(self.motion, now);
        // A held control's ring stands in for its line and glow while it is held.
        if lit <= 0.0 || crate::control::rings(&tree.children[0]) {
            return;
        }
        let press = state.press.value(now);
        Neon {
            glow: self.glow,
            line: self.line(press, state.fill.value(now)),
            width: self.width,
            signs: self.signs,
            corner: self.corner,
            scale: self.scale,
        }
        .draw(renderer, layout.bounds(), lit, press, viewport);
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

/// Which glow lit content takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentGlow {
    /// Content drawn in its tone with nothing under it (a Text button's label and symbol): it
    /// burns as a tube, with a faint near glow, [`tokens::FOCUS_CONTENT_GLOW`] over
    /// [`tokens::FOCUS_CONTENT_NEAR`].
    Content,
    /// A label on a fill (a Filled button's): a tiny glow, [`tokens::FOCUS_LABEL_GLOW`] over
    /// [`tokens::FOCUS_LABEL_NEAR`].
    Label,
    /// A sign lit on its own (a reached step's symbol in a rail): a control's whole glow, near and
    /// far ([`glow`]), round its strokes.
    Control,
    /// A lit card's words and marks (a picked lg choice card's title): a control's near glow alone,
    /// [`tokens::FOCUS_NEAR_OPACITY`] over [`tokens::FOCUS_NEAR`].
    Near,
}

impl ContentGlow {
    /// Its reach in logical pixels.
    fn reach(self) -> u16 {
        match self {
            ContentGlow::Content => tokens::FOCUS_CONTENT_NEAR,
            ContentGlow::Label => tokens::FOCUS_LABEL_NEAR,
            ContentGlow::Control => tokens::FOCUS_FAR,
            ContentGlow::Near => tokens::FOCUS_NEAR,
        }
    }

    /// Its opacity `d` logical pixels outside the content.
    pub fn at(self, d: f32) -> f32 {
        match self {
            ContentGlow::Content => fade(d, tokens::FOCUS_CONTENT_NEAR, tokens::FOCUS_CONTENT_GLOW),
            ContentGlow::Label => fade(d, tokens::FOCUS_LABEL_NEAR, tokens::FOCUS_LABEL_GLOW),
            ContentGlow::Control => glow(d),
            ContentGlow::Near => fade(d, tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY),
        }
    }
}

/// The directions the glow's copies of the content are moved in, each as how far across and down
/// for every device pixel out: the four sides and the four corners of a square, so that beside a
/// straight stroke, across or down, three copies of each band reach the same pixel.
const DIRECTIONS: [(f32, f32); 8] = [
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
];

/// How many of [`DIRECTIONS`]' copies of a band reach a pixel beside a straight stroke.
const ALONG_A_SIDE: f32 = 3.0;

/// Lit content's glow at `scale`, as copies of the content in the tone moved out from it, one
/// device pixel further each band, in every one of [`DIRECTIONS`]: each band's reach, in logical
/// pixels, and its opacity. A band moved `k` device pixels covers the pixels within `k` of a
/// straight stroke beside it three times over, so laid over one another the bands give `which`'s
/// glow at the middle of every device pixel out from it, and close to it round a curve: each band
/// adds what takes the glow from the next pixel out's to its own, as [`rings`] does.
pub fn content_rings(scale: Scale, which: ContentGlow) -> Vec<(f32, f32)> {
    let count = device_reach(which.reach(), scale);
    let hairline = scale.hairline();
    let at = |i: u16| {
        if i >= count {
            return 0.0;
        }
        which.at(hairline * (f32::from(i) + 0.5))
    };
    (0..count)
        .map(|i| {
            let left = (1.0 - at(i)) / (1.0 - at(i + 1)).max(f32::EPSILON);
            (hairline * (f32::from(i) + 1.0), 1.0 - left.powf(1.0 / ALONG_A_SIDE))
        })
        .collect()
}

/// A control's glow as the blurs a thin line casts: each one's spread and its opacity.
pub const CONTROL_BLURS: &[(u16, f32)] = &[
    (tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY),
    (tokens::FOCUS_FAR, tokens::FOCUS_FAR_OPACITY),
];

/// Lit content's glow as the blur a thin line casts.
pub const CONTENT_BLURS: &[(u16, f32)] = &[(tokens::FOCUS_CONTENT_NEAR, tokens::FOCUS_CONTENT_GLOW)];

/// How many times its nearest blur's spread a line's glow is drawn out to: past it, what is left
/// is under one step of a colour.
const BLUR_REACH: u16 = 3;

/// One ring of a thin line's glow, a device pixel thick, its edges in logical pixels past the line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineRing {
    /// Past either side.
    across: f32,
    /// Past either end: less, and short of it close in, since a line's glow is only half as bright
    /// at its ends as along it.
    along: f32,
    thick: f32,
    opacity: f32,
}

/// The glow round a line `width` thick at `scale`. A line is too thin to cast a control's whole
/// glow: each of `blurs`, the nearest first, is the line blurred by its spread, so it is as faint
/// as the line is thin beside it. Rings side by side, not bands over one another as [`rings`]: at
/// under two steps of a colour each, as many layers would round to another tint.
pub fn line_glow(scale: Scale, width: f32, blurs: &[(u16, f32)]) -> Vec<LineRing> {
    let Some(&(near, _)) = blurs.first() else {
        return Vec::new();
    };
    let hairline = scale.hairline();
    let opacity = |d: f32| {
        let clear: f32 = blurs
            .iter()
            .map(|&(spread, opacity)| {
                let spread = f32::from(spread);
                let peak = width / (spread * std::f32::consts::TAU.sqrt());
                1.0 - opacity * peak * (-d * d / (2.0 * spread * spread)).exp()
            })
            .product();
        1.0 - clear
    };
    (0..device_reach(BLUR_REACH * near, scale))
        .map(|i| {
            let across = hairline * (f32::from(i) + 1.0);
            LineRing {
                across,
                along: across - f32::from(near),
                thick: hairline,
                opacity: opacity(across + (width - hairline) / 2.0),
            }
        })
        .collect()
}

impl LineRing {
    /// Its outer edge round `line`, which stands on end or lies flat.
    fn around(self, line: Rectangle) -> Rectangle {
        let (x, y) = if line.width > line.height {
            (self.along, self.across)
        } else {
            (self.across, self.along)
        };
        Rectangle {
            x: line.x - x,
            y: line.y - y,
            width: line.width + 2.0 * x,
            height: line.height + 2.0 * y,
        }
    }

    /// Draws it in `colour` round `line`, which stands on end or lies flat.
    pub fn draw(self, renderer: &mut Renderer, line: Rectangle, colour: Color) {
        let bounds = self.around(line);
        if bounds.width <= 0.0 || bounds.height <= 0.0 {
            return;
        }
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border::default()
                    .rounded(bounds.width.min(bounds.height) / 2.0)
                    .width(self.thick)
                    .color(color::alpha(colour, self.opacity)),
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(Color::TRANSPARENT),
        );
    }
}

/// What lit content is, for its glow to be drawn round it.
#[derive(Debug, Clone, PartialEq)]
pub enum Drawn {
    /// Words in a type style, laid out on one line as [`crate::text::text`] lays them.
    Words(String, Type),
    /// Words on one line cut where they don't fit, as [`crate::text::line`] cuts them.
    Line(String, Type),
    /// Words wrapped between words to the width they are given, as [`crate::text::text`] wraps
    /// them: a choice card's title.
    Wrapped(String, Type),
    /// A symbol at a size, as [`crate::icon::icon`] draws it.
    Symbol(Icon, IconSize),
    /// A morphing symbol at a size, as [`crate::icon::morphing`] draws it: its glow follows its
    /// shapes where they stand.
    Morph(Morph, IconSize),
    /// A box filling its bounds at a corner: a checkbox's box or a radio's disc.
    Box(Radius),
}

impl Drawn {
    /// What shows in `room`: a line cut where it doesn't fit, anything else as it is.
    fn cut(&self, room: f32) -> Drawn {
        match self {
            Drawn::Line(words, style) if advance(words, *style) > room => Drawn::Line(fit(words, *style, room), *style),
            drawn => drawn.clone(),
        }
    }
}

/// `content` (a control's label or symbol, `drawn` as it is) glowing in `tone` when `focused`,
/// as `which` glows: the copies under it, so the content itself is untouched. Only with the
/// signs on; it fades in and out with the line.
pub fn lit_content<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    drawn: Drawn,
    focused: bool,
    tone: Tone,
    which: ContentGlow,
) -> LitContent<'a, M> {
    LitContent {
        look: *look,
        content: content.into(),
        drawn,
        focused,
        tone,
        which,
        light: Following::Own,
        ink: None,
    }
}

/// Lit content, built by [`lit_content`]; it becomes an [`Element`].
pub struct LitContent<'a, M> {
    look: Look,
    content: Element<'a, M>,
    drawn: Drawn,
    focused: bool,
    tone: Tone,
    which: ContentGlow,
    light: Following,
    ink: Option<(Color, Color)>,
}

/// What lit content's light follows.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Following {
    /// Its own fade as it is lit, over `short` on `standard`.
    Own,
    /// The light of the lit surface round it ([`lending`]).
    Surface,
    /// A level its owner keeps, 0 to 1.
    At(f32),
}

impl<M> LitContent<'_, M> {
    /// Lit as far as the lit surface round it is ([`lending`]), striking on with it, rather than
    /// fading on its own: a picked lg choice card's symbol, title and mark.
    #[must_use]
    pub(crate) fn follows_surface(self) -> Self {
        LitContent {
            light: Following::Surface,
            ..self
        }
    }

    /// Lit `level` of the way, 0 to 1, as its owner moves it, rather than fading on its own.
    #[must_use]
    pub(crate) fn at(self, level: f32) -> Self {
        LitContent {
            light: Following::At(level.clamp(0.0, 1.0)),
            ..self
        }
    }

    /// The content inked `rest` unlit and `lit` lit, mixed by its light, so its colour and its glow
    /// move together: content that takes its control's ink ([`crate::icon::inked`]).
    #[must_use]
    pub(crate) fn inked(self, rest: Color, lit: Color) -> Self {
        LitContent {
            ink: Some((rest, lit)),
            ..self
        }
    }
}

thread_local! {
    /// How lit the lit surface being drawn is, which the parts that follow it take as their own.
    /// Drawing is on one thread, one widget inside another, so a surface lends its light to what
    /// it holds and gives back the one round it after.
    static SURFACE: Cell<Option<f32>> = const { Cell::new(None) };
}

/// Runs `draw` with `lit` lent to what it draws, as the light of the surface it lies on.
pub(crate) fn lending(lit: f32, draw: impl FnOnce()) {
    let round = SURFACE.replace(Some(lit));
    draw();
    SURFACE.set(round);
}

/// How lit the surface being drawn is, 0 to 1: all of it where nothing lends a light.
pub(crate) fn surface_light() -> f32 {
    SURFACE.get().unwrap_or(1.0)
}

impl<M> std::fmt::Debug for LitContent<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LitContent")
            .field("drawn", &self.drawn)
            .field("focused", &self.focused)
            .field("tone", &self.tone)
            .field("which", &self.which)
            .field("light", &self.light)
            .field("ink", &self.ink)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> From<LitContent<'a, M>> for Element<'a, M> {
    fn from(lit: LitContent<'a, M>) -> Self {
        Element::new(Glowing {
            content: lit.content,
            drawn: lit.drawn,
            color: lit.tone.tube(&lit.look),
            rings: content_rings(lit.look.scale, lit.which),
            signs: lit.look.signs(),
            focused: lit.focused,
            light: lit.light,
            ink: lit.ink,
            scale: lit.look.scale,
            motion: lit.look.motion,
        })
    }
}

struct Glowing<'a, M> {
    content: Element<'a, M>,
    drawn: Drawn,
    color: Color,
    rings: Vec<(f32, f32)>,
    signs: f32,
    focused: bool,
    light: Following,
    ink: Option<(Color, Color)>,
    scale: Scale,
    motion: Motion,
}

impl<M> Glowing<'_, M> {
    /// The content once, `drawn` as it shows, at `bounds` in `color`; a morphing symbol `morphed`
    /// of the way to its second state.
    fn copy(
        &self,
        drawn: &Drawn,
        renderer: &mut Renderer,
        bounds: Rectangle,
        color: Color,
        clip: Rectangle,
        morphed: f32,
    ) {
        use iced::advanced::svg::Renderer as _;
        use iced::advanced::text::Renderer as _;
        let at = bounds.position();
        match drawn {
            Drawn::Wrapped(words, style) => renderer.fill_text(
                text::Text {
                    content: words.clone(),
                    bounds: Size::new(bounds.width, bounds.height),
                    size: Pixels(f32::from(style.size())),
                    line_height: line_height(*style),
                    font: font(*style),
                    align_x: text::Alignment::Default,
                    align_y: alignment::Vertical::Top,
                    shaping: text::Shaping::default(),
                    wrapping: text::Wrapping::Word,
                },
                at,
                color,
                clip,
            ),
            Drawn::Words(words, style) | Drawn::Line(words, style) => renderer.fill_text(
                text::Text {
                    content: words.clone(),
                    bounds: Size::new(f32::INFINITY, bounds.height),
                    size: Pixels(f32::from(style.size())),
                    line_height: line_height(*style),
                    font: font(*style),
                    align_x: text::Alignment::Default,
                    align_y: alignment::Vertical::Top,
                    shaping: text::Shaping::default(),
                    wrapping: text::Wrapping::None,
                },
                at,
                color,
                clip,
            ),
            Drawn::Symbol(glyph, size) => renderer.draw_svg(
                svg::Svg::new(symbol(*glyph, *size, self.scale))
                    .color(Color { a: 1.0, ..color })
                    .opacity(color.a),
                bounds,
                clip,
            ),
            Drawn::Morph(pair, size) => pair.fill(renderer, at, f32::from(size.px()), morphed, color),
            Drawn::Box(corner) => renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default().rounded(radius(*corner)),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(color),
            ),
        }
    }
}

impl<M> Widget<M, Theme, Renderer> for Glowing<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Light>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Light::new(self.focused, Instant::now()))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state
            .downcast_mut::<Light>()
            .to(self.focused, self.motion, Instant::now());
        tree.diff_children(slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        // Rounded up to device pixels as a row rounds what it holds, so wrapping a label in its
        // glow never changes its box.
        let node = snapped(
            self.scale,
            &self
                .content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits),
        );
        layout::Node::with_children(node.size(), vec![node])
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
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && tree.state.downcast_ref::<Light>().moving(self.motion, *now)
        {
            shell.request_redraw();
        }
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
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |content| {
                self.content
                    .as_widget()
                    .mouse_interaction(&tree.children[0], content, cursor, viewport, renderer)
            })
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
        let light = match self.light {
            Following::Own => tree.state.downcast_ref::<Light>().value(self.motion, Instant::now()),
            Following::Surface => surface_light(),
            Following::At(level) => level,
        };
        let lit = light * self.signs;
        if lit > 0.0 {
            let bounds = content.bounds();
            let drawn = self.drawn.cut(bounds.width);
            let morphed = crate::icon::morphed(&tree.children[0], self.motion);
            // The copies go under the content, so its own colour is untouched where it is drawn.
            for &(out, opacity) in self.rings.iter().rev() {
                let color = color::alpha(self.color, opacity * lit);
                for (across, down) in DIRECTIONS {
                    self.copy(
                        &drawn,
                        renderer,
                        bounds + Vector::new(across * out, down * out),
                        color,
                        *viewport,
                        morphed,
                    );
                }
            }
        }
        let inked = self.ink.map(|(rest, lit)| renderer::Style {
            text_color: color::mix(rest, lit, light),
        });
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            inked.as_ref().unwrap_or(style),
            content,
            cursor,
            viewport,
        );
    }
}

pub(crate) mod arc;

#[cfg(test)]
mod tests;
