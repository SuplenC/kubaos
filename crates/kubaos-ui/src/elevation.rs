//! The recipes every raised or sunken part is drawn with (`docs/DESIGN.md`, "Space and shape"):
//! the ladder a part rises on inside its window or card, the one hairline a sunken part keeps, and
//! the glass the windows, the dialogs, the small popups and the shell's surfaces are made of.
//!
//! A raised part ([`raised`]) stands at a [`Step`] over its plane's surface: its fill is its day
//! container role, one role lighter at night; it casts two layers of `shadow`, a contact layer the
//! same at every step and an ambient one that falls further and softer with each step; and a rim, a
//! hairline inside its edge in the colour its words are in, at `elevation.rim`.
//!
//! The glass ([`glass`]) is `surface` at the glass setting over a blurred, more colourful picture
//! of what is behind it, with a highlight inside its top edge and a ring inside its whole edge by
//! night (by day the ring is the soft hairline and there is no highlight), and the glass's two
//! shadows. What is behind it is blurred by whoever can see it: the compositor, for a surface that
//! is a window or a layer of its own, which the glass leaves translucent for it; or the glass
//! itself, over a picture the app hands it as a [`Backdrop`], or over the app's own widgets from a
//! [`Snapshot`] of the window taken as the glass opens, since iced can't read back what it has
//! drawn in the middle of a frame.
//!
//! # Owns
//!
//! - [`Step`], [`Raised`] and [`raised`]: a step's fill, its two shadows and its rim.
//! - [`Cast`] and [`shadowed`]: the glass's, a step's or the lifted shadow alone, under a part that
//!   brings its own fill.
//! - [`Sunken`]: the hairline inside a sunken part's edge.
//! - [`Glass`], [`glass`], [`Backdrop`], [`Snapshot`] and [`snapshot`]: the glass and the picture
//!   it is seen over; [`Turning`], a control's surface turning to it as the control opens.
//!
//! # Not here
//!
//! - Which part stands at which step, and which is glass: each component.
//! - The compositor's blur: Hyprland's `decoration:blur` and its layer rules, `config/hypr/`.

use std::cell::RefCell;
use std::fmt;
use std::slice;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Radians;
use iced::Rectangle;
use iced::Renderer;
use iced::Shadow;
use iced::Size;
use iced::Task;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::image;
use iced::advanced::image::Renderer as _;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::widget::canvas;
use iced::widget::canvas::Path;
use iced::window;

use crate::color;
use crate::look::Corner;
use crate::look::Look;
use crate::look::radius;
use crate::tokens;
use crate::tokens::ELEVATION_LIGHT_RIM;
use crate::tokens::ELEVATION_LIGHTER_AT_NIGHT;
use crate::tokens::ELEVATION_RIM;
use crate::tokens::ElevationLayer;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Role;
use crate::tokens::Shadow as ShadowToken;

/// A step of the ladder over the plane's surface, a window's or a card's own: 1 a tucked
/// notification or a card being dragged, 2 a menu, a popover, an open select, a toast or a lifted
/// notification, 3 a dialog inside an app or a card, 4 a tooltip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    One,
    Two,
    Three,
    Four,
}

impl Step {
    /// Every step, lowest first.
    pub const ALL: [Step; tokens::ELEVATION_STEPS as usize] = [Step::One, Step::Two, Step::Three, Step::Four];

    /// The step's number, 1 to 4.
    #[must_use]
    pub const fn number(self) -> u16 {
        match self {
            Step::One => 1,
            Step::Two => 2,
            Step::Three => 3,
            Step::Four => 4,
        }
    }

    /// The step's contact and ambient layers in `look`'s mode, measured from the plane's surface
    /// whatever the part lies on.
    #[must_use]
    pub fn shadows(self, look: &Look) -> [Shadow; 2] {
        [ElevationLayer::Contact, ElevationLayer::Ambient].map(|layer| {
            let opacity = match look.mode {
                Mode::Dark => layer.opacity(),
                Mode::Light => layer.light_opacity(),
            };
            Shadow {
                color: color::alpha(look.colors.shadow, opacity),
                offset: Vector::new(0.0, f32::from(layer.y(self.number()))),
                blur_radius: f32::from(layer.blur(self.number())),
            }
        })
    }
}

/// How far past a part's box the furthest shadow any part casts still shows: the room a fade draws
/// a part in.
pub const SHADOW_REACH: f32 = {
    let glass = reach(ShadowToken::Glass.y(), ShadowToken::Glass.blur());
    let highest = reach(
        ElevationLayer::Ambient.y(tokens::ELEVATION_STEPS),
        ElevationLayer::Ambient.blur(tokens::ELEVATION_STEPS),
    );
    if glass > highest { glass } else { highest }
};

/// How far past its part's box a shadow `y` down, blurred `blur`, still shows.
const fn reach(y: u16, blur: u16) -> f32 {
    y as f32 + cast::REACH * blur as f32 / 2.0
}

/// The container roles from the darkest up, which a raised part climbs at night.
const CONTAINERS: [Role; 5] = [
    Role::SurfaceContainerLowest,
    Role::SurfaceContainerLow,
    Role::SurfaceContainer,
    Role::SurfaceContainerHigh,
    Role::SurfaceContainerHighest,
];

/// What a raised part is filled with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fill {
    /// A role by day, the container role `ELEVATION_LIGHTER_AT_NIGHT` above it at night; a role
    /// that isn't a container keeps itself.
    Role(Role),
    /// The inverse fill, `on_surface` by day and night: a toast's.
    Inverse,
}

/// A part raised on the ladder: its step and its fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Raised {
    step: Step,
    fill: Fill,
}

impl Raised {
    /// A part at `step` on `day`, its fill by day; at night it takes the container role above it.
    #[must_use]
    pub const fn new(step: Step, day: Role) -> Raised {
        Raised {
            step,
            fill: Fill::Role(day),
        }
    }

    /// A part at `step` on the inverse fill, `on_surface` by day and night, with its words and rim
    /// in `surface`: a toast.
    #[must_use]
    pub const fn inverse(step: Step) -> Raised {
        Raised {
            step,
            fill: Fill::Inverse,
        }
    }

    /// The step it stands at.
    #[must_use]
    pub const fn step(self) -> Step {
        self.step
    }

    /// Its fill in `look`'s mode.
    #[must_use]
    pub fn fill(self, look: &Look) -> Color {
        match self.fill {
            Fill::Inverse => look.colors.on_surface,
            Fill::Role(day) => lifted(day, look.mode).of(&look.colors),
        }
    }

    /// The colour its words are in: `surface` on the inverse fill, `on_surface` on any other.
    #[must_use]
    pub fn ink(self, look: &Look) -> Color {
        match self.fill {
            Fill::Inverse => look.colors.surface,
            Fill::Role(_) => look.colors.on_surface,
        }
    }

    /// Its rim: the colour of its words at `elevation.rim`, `light_rim` by day.
    #[must_use]
    pub fn rim(self, look: &Look) -> Color {
        let strength = match look.mode {
            Mode::Dark => ELEVATION_RIM,
            Mode::Light => ELEVATION_LIGHT_RIM,
        };
        color::alpha(self.ink(look), strength)
    }

    /// Its two layers of shadow: [`Step::shadows`].
    #[must_use]
    pub fn shadows(self, look: &Look) -> [Shadow; 2] {
        self.step.shadows(look)
    }
}

/// `day`, or at night the container role [`ELEVATION_LIGHTER_AT_NIGHT`] above it, the highest at
/// most.
fn lifted(day: Role, mode: Mode) -> Role {
    let Some(at) = CONTAINERS.iter().position(|role| *role == day) else {
        return day;
    };
    let lift = match mode {
        Mode::Dark => usize::from(ELEVATION_LIGHTER_AT_NIGHT),
        Mode::Light => 0,
    };
    CONTAINERS[(at + lift).min(CONTAINERS.len() - 1)]
}

/// The container role a part lying flat on `on` takes: one above it, the highest at most. A part on
/// a surface that is no container takes `surface_container`.
#[must_use]
pub fn above(on: Role) -> Role {
    match CONTAINERS.iter().position(|role| *role == on) {
        Some(at) => CONTAINERS[(at + 1).min(CONTAINERS.len() - 1)],
        None => Role::SurfaceContainer,
    }
}

/// `content` raised as `part` says, its corners `corner`: its fill, its rim and its two shadows.
/// The content keeps its own padding.
pub fn raised<'a, M: 'a>(
    look: &Look,
    part: Raised,
    corner: impl Into<Corner>,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    Element::new(Surface {
        content: content.into(),
        paint: Paint {
            corner: radius(corner),
            fill: part.fill(look),
            edge: Some(Edge {
                colour: part.rim(look),
                width: look.hairline(),
            }),
            highlight: None,
            shadows: part.shadows(look),
            scale: look.scale.factor(),
            behind: Behind::Compositor,
            shown: 1.0,
            rise: 0.0,
        },
    })
}

/// The shadow a part that brings its own fill casts, with none of a recipe's fill or line: a
/// picture, a window's still.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cast {
    /// The glass's two layers, `shadow.glass` and `shadow.glass_contact`: a window's.
    Glass,
    /// A step's two layers: [`Step::shadows`].
    Step(Step),
    /// `shadow.lifted`, one layer straight under it: a thing lifted off what it lay on.
    Lifted,
}

impl Cast {
    /// Its layers in `look`'s mode; [`Cast::Lifted`]'s second casts nothing.
    #[must_use]
    pub fn shadows(self, look: &Look) -> [Shadow; 2] {
        match self {
            Cast::Glass => [ShadowToken::Glass, ShadowToken::GlassContact].map(|token| layer(look, token)),
            Cast::Step(step) => step.shadows(look),
            Cast::Lifted => [
                layer(look, ShadowToken::Lifted),
                Shadow {
                    color: Color::TRANSPARENT,
                    ..Shadow::default()
                },
            ],
        }
    }
}

/// One layer of shadow by its token, at its opacity in `look`'s mode.
fn layer(look: &Look, token: ShadowToken) -> Shadow {
    let opacity = match look.mode {
        Mode::Dark => token.opacity(),
        Mode::Light => token.light_opacity(),
    };
    Shadow {
        color: color::alpha(look.colors.shadow, opacity),
        offset: Vector::new(0.0, f32::from(token.y())),
        blur_radius: f32::from(token.blur()),
    }
}

/// `content`, which brings its own fill, over the shadow `cast` lays under its box, its corners
/// `corner`; none of the shadow lies under the box itself.
pub fn shadowed<'a, M: 'a>(
    look: &Look,
    cast: Cast,
    corner: impl Into<Corner>,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    Element::new(Surface {
        content: content.into(),
        paint: Paint {
            corner: radius(corner),
            fill: Color::TRANSPARENT,
            edge: None,
            highlight: None,
            shadows: cast.shadows(look),
            scale: look.scale.factor(),
            behind: Behind::Compositor,
            shown: 1.0,
            rise: 0.0,
        },
    })
}

/// The one hairline inside a sunken part's edge: a part set into its surface or lying flat on it,
/// a tone at a strength.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sunken {
    tone: Role,
    strength: f32,
}

impl Sunken {
    /// The soft outline, `outline_variant` at `opacity.outline_soft`: a list well's, a scroll
    /// panel's, a card's. Decoration, with no contrast minimum.
    pub const SOFT: Sunken = Sunken {
        tone: Role::OutlineVariant,
        strength: Opacity::OutlineSoft.value(),
    };

    /// `outline` at full: what takes input (a field, a shut select), which keeps 3:1 against what
    /// is round it.
    pub const INPUT: Sunken = Sunken {
        tone: Role::Outline,
        strength: 1.0,
    };

    /// A read-only field's: the input line at `opacity.locked`.
    pub const LOCKED: Sunken = Sunken {
        tone: Role::Outline,
        strength: Opacity::Locked.value(),
    };

    /// The hairline's colour.
    #[must_use]
    pub fn line(self, look: &Look) -> Color {
        color::alpha(self.tone.of(&look.colors), self.strength)
    }

    /// A border drawing the hairline inside the edge of a part with corners `corner`.
    #[must_use]
    pub fn border(self, look: &Look, corner: impl Into<Corner>) -> Border {
        Border {
            color: self.line(look),
            width: look.hairline(),
            radius: radius(corner).into(),
        }
    }
}

/// The glass setting in `mode` with nothing set: `opacity.glass` by night, `glass_day` by day.
fn default_setting(mode: Mode) -> f32 {
    match mode {
        Mode::Dark => Opacity::Glass.value(),
        Mode::Light => Opacity::GlassDay.value(),
    }
}

/// The least the glass setting may be in `mode`: `opacity.glass_floor` by night, `glass_floor_day`
/// by day, where the text on it keeps its contrast over any wallpaper.
fn floor(mode: Mode) -> f32 {
    match mode {
        Mode::Dark => Opacity::GlassFloor.value(),
        Mode::Light => Opacity::GlassFloorDay.value(),
    }
}

/// A surface of the glass, built up and then turned into an element.
pub struct Glass<'a, M> {
    look: Look,
    corner: f32,
    content: Element<'a, M>,
    setting: Option<f32>,
    flush: bool,
    lifted: bool,
    behind: Behind,
    shown: f32,
    rise: f32,
}

/// `content` on the glass, its corners `corner`, translucent for the compositor's blur: a surface
/// that is a window or a layer of its own. [`Glass::over`] blurs a picture under it instead. The
/// content keeps its own padding.
pub fn glass<'a, M: 'a>(look: &Look, corner: impl Into<Corner>, content: impl Into<Element<'a, M>>) -> Glass<'a, M> {
    Glass {
        look: *look,
        corner: radius(corner),
        content: content.into(),
        setting: None,
        flush: false,
        lifted: false,
        behind: Behind::Compositor,
        shown: 1.0,
        rise: 0.0,
    }
}

impl<M> fmt::Debug for Glass<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Glass")
            .field("corner", &self.corner)
            .field("setting", &self.setting)
            .field("flush", &self.flush)
            .field("lifted", &self.lifted)
            .field("behind", &self.behind)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> Glass<'a, M> {
    /// The glass setting, a share up to 1 that a screen sets for every glass on it, held to its
    /// floor; unset it is `opacity.glass` by night and `opacity.glass_day` by day.
    #[must_use]
    pub fn setting(self, setting: f32) -> Self {
        Glass {
            setting: Some(setting),
            ..self
        }
    }

    /// Flush with the screen's edges, as the bar's band lies: an edge of its own would draw a line
    /// along the screen's, so it keeps only its shadows, and a corner would show the desktop in the
    /// screen's own.
    #[must_use]
    pub fn flush(self) -> Self {
        Glass { flush: true, ..self }
    }

    /// Lying on the glass's own edge, the default.
    #[must_use]
    pub fn no_flush(self) -> Self {
        Glass { flush: false, ..self }
    }

    /// Lifted off what it lay on, carried: it casts `shadow.lifted` ([`Cast::Lifted`]) in place of
    /// the glass's two layers.
    #[must_use]
    pub fn lifted(self) -> Self {
        Glass { lifted: true, ..self }
    }

    /// Over `backdrop`, a picture under the glass, which it draws blurred under its tint, the
    /// stretch it was made for laid where the glass is, wherever a page's scroll puts it.
    #[must_use]
    pub fn over(self, backdrop: &Backdrop) -> Self {
        Glass {
            behind: Behind::Picture(backdrop.handle.clone(), backdrop.through),
            ..self
        }
    }

    /// Over the window's own content, as `snapshot` caught it: the stretch under the glass is
    /// blurred once, the first time it is drawn there. Until the snapshot is there, `None`, the
    /// glass and its content are not drawn and take no input, so a snapshot taken meanwhile is of
    /// what is under it alone. The glass is cut from the snapshot where it is laid out: an overlay
    /// (a dialog, a menu, a tooltip) or a part outside any scroll is where the window draws it,
    /// and a part in a scroll takes the scroll's offset with [`Snapshot::scrolled`]. Where the
    /// snapshot doesn't hold all of what is under the glass (it lay out of the window's view), or
    /// once the window's size is no longer the snapshot's and what was under the glass has moved,
    /// the glass is drawn opaque.
    #[must_use]
    pub fn over_window(self, snapshot: Option<&Snapshot>) -> Self {
        Glass {
            behind: Behind::Window(snapshot.cloned()),
            ..self
        }
    }

    /// How far it has faded in or out, 0 to 1, as the look it was built with is faded: the picture
    /// under it fades with its colours.
    #[must_use]
    pub fn fading(self, shown: f32) -> Self {
        Glass {
            shown: shown.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Over the window's own content with no picture of it, so drawn opaque: a glass whose snapshot
    /// hasn't come and that doesn't wait for it.
    #[must_use]
    pub fn opaque(self) -> Self {
        Glass {
            behind: Behind::Unseen,
            ..self
        }
    }

    /// How far it rises into place from where it is first drawn, in logical pixels: the stretch of
    /// the window blurred for it takes in all it rises over, so it is blurred once.
    #[must_use]
    pub fn rising(self, rise: f32) -> Self {
        Glass { rise, ..self }
    }

    /// The share of `surface` the glass is drawn at.
    fn alpha(&self) -> f32 {
        let mode = self.look.mode;
        self.setting
            .unwrap_or_else(|| default_setting(mode))
            .clamp(floor(mode), 1.0)
    }
}

impl<'a, M: 'a> From<Glass<'a, M>> for Element<'a, M> {
    fn from(glass: Glass<'a, M>) -> Self {
        let paint = glass.paint();
        Element::new(Surface {
            content: glass.content,
            paint,
        })
    }
}

impl<M> Glass<'_, M> {
    /// What it draws under its content.
    fn paint(&self) -> Paint {
        let look = &self.look;
        let c = look.colors;
        let alpha = self.alpha();
        let night = look.mode == Mode::Dark;
        let edge = (!self.flush).then(|| Edge {
            colour: if night {
                color::alpha(c.on_surface, Opacity::GlassRing.value())
            } else {
                look.outline_soft()
            },
            width: look.hairline(),
        });
        let highlight = (night && !self.flush).then(|| color::alpha(c.on_surface, Opacity::GlassHighlight.value()));
        let shadows = if self.lifted { Cast::Lifted } else { Cast::Glass }.shadows(look);
        Paint {
            corner: if self.flush { 0.0 } else { self.corner },
            fill: color::alpha(c.surface, alpha),
            edge,
            highlight,
            shadows,
            scale: look.scale.factor(),
            behind: self.behind.clone(),
            shown: self.shown,
            rise: self.rise,
        }
    }
}

/// A control's surface that turns to the glass as the control opens, a select's growing into its
/// list: [`Glass`]'s paint coming up out of the control's own fill. Its owner draws it, under what
/// the glass holds: a control, or a [`crate::layout::backdrop`].
#[derive(Debug)]
pub(crate) struct Turning {
    paint: Paint,
}

impl Turning {
    /// What turns to `glass`; what the glass holds is left out.
    pub(crate) fn to<M>(glass: &Glass<'_, M>) -> Turning {
        Turning { paint: glass.paint() }
    }

    /// Whether the glass waits for the snapshot of the window it is over.
    pub(crate) fn waits(&self) -> bool {
        self.paint.waits()
    }

    /// Draws the glass itself on `bounds`, over its picture, which was made for a screen that now
    /// starts `by` from where the window does.
    pub(crate) fn rest(&self, renderer: &mut Renderer, bounds: Rectangle, viewport: &Rectangle, by: Vector) {
        let picture = self
            .paint
            .seen(&Kept::default(), bounds)
            .map(|(handle, through)| (handle, through + by));
        let opaque = self.paint.unseen(picture.as_ref());
        self.paint.draw(renderer, bounds, viewport, picture.as_ref(), opaque);
    }

    /// Draws it on `bounds`, `open` of the way from `fill`, the control's own, to the glass, which
    /// blurs the stretch `whole`, as large as it grows, once.
    pub(crate) fn draw(
        &self,
        renderer: &mut Renderer,
        kept: &Kept,
        [bounds, whole]: [Rectangle; 2],
        viewport: &Rectangle,
        (fill, open): (Color, f32),
    ) {
        let glass = &self.paint;
        let picture = glass.seen(kept, whole);
        let solid = if glass.unseen(picture.as_ref()) {
            Color { a: 1.0, ..glass.fill }
        } else {
            glass.fill
        };
        let fill = blended(fill, solid, open);
        let paint = Paint {
            fill,
            // The ring is laid over the fill: a border takes the fill's place, and one fading in
            // would cut a gap round it.
            edge: glass.edge.map(|edge| Edge {
                colour: color::over(color::alpha(edge.colour, open), fill),
                ..edge
            }),
            highlight: glass.highlight.map(|colour| color::alpha(colour, open)),
            shadows: glass.shadows.map(|shadow| Shadow {
                color: color::alpha(shadow.color, open),
                ..shadow
            }),
            ..glass.clone()
        };
        paint.draw(renderer, bounds, viewport, picture.as_ref(), false);
    }
}

/// `t` of the way from `a` to `b`, each counting as much as it covers.
fn blended(a: Color, b: Color, t: f32) -> Color {
    let alpha = a.a + (b.a - a.a) * t;
    if alpha <= 0.0 {
        return Color { a: 0.0, ..b };
    }
    Color {
        a: alpha,
        ..color::mix(a, b, b.a * t / alpha)
    }
}

/// A picture as the glass sees it: the stretch of it under the glass, blurred `size.glass_blur`
/// and made `scale.glass_saturate` times as colourful, as the mockups' backdrop filter draws it,
/// edges mirrored. Made once for a picture and a place, and handed to every frame.
#[derive(Debug, Clone)]
pub struct Backdrop {
    handle: image::Handle,
    /// Where the glass is, in the logical pixels the picture's place is given in.
    through: Rectangle,
}

/// A picture as its pixels: `width` by `height`, four bytes a pixel, red, green, blue and alpha.
#[derive(Debug, Clone, Copy)]
pub struct Pixels<'p> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'p [u8],
}

impl Backdrop {
    /// The glass at `through` over `picture`, which covers `covers` as a wallpaper does: as large
    /// as it takes to fill it, centred, its overflow cut. Both are in the same logical pixels,
    /// from wherever the picture's own place starts: a glass over it finds its own place on the
    /// page.
    #[must_use]
    pub fn cover(picture: Pixels<'_>, covers: Rectangle, through: Rectangle) -> Backdrop {
        let blurred = blur::through(picture, covers, through, None);
        Backdrop {
            handle: image::Handle::from_rgba(blurred.width, blurred.height, blurred.rgba),
            through,
        }
    }

    /// Draws the stretch of it under a thing at `bounds` with corners `corner`, seen through `dim`:
    /// what a compositor blurs under a translucent dialog, where the picture starts `by` from where
    /// the window does.
    pub(crate) fn under(
        &self,
        renderer: &mut Renderer,
        (bounds, corner): (Rectangle, impl Into<Corner>),
        clip: Rectangle,
        by: Vector,
        dim: Color,
    ) {
        let corner = radius(corner);
        renderer.with_layer(clip, |renderer| {
            renderer.draw_image(cut(&self.handle, corner, 1.0), self.through + by, bounds);
        });
        // A layer of its own: a layer draws its pictures over its quads, whatever their order.
        renderer.with_layer(clip, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default().rounded(corner),
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(dim),
            );
        });
    }
}

/// `handle`'s picture cut to corners `corner`.
fn cut(handle: &image::Handle, corner: f32, opacity: f32) -> image::Image {
    image::Image {
        handle: handle.clone(),
        filter_method: image::FilterMethod::Linear,
        rotation: Radians(0.0),
        border_radius: corner.into(),
        opacity,
        snap: false,
    }
}

/// A picture of a window as it was last drawn, which a glass over the window's own content blurs
/// the stretch under it of: what [`snapshot`] takes.
#[derive(Clone)]
pub struct Snapshot {
    /// Told apart from every other snapshot, so a glass blurs each once.
    id: u64,
    picture: window::Screenshot,
    /// The offset of the scroll the glass lies in when the snapshot was taken.
    scrolled: Vector,
    /// What lies over the whole window under the glass, which it sees through: a dialog's scrim.
    dim: Option<Color>,
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Snapshot")
            .field("id", &self.id)
            .field("size", &self.picture.size)
            .field("scale", &self.picture.scale_factor)
            .field("scrolled", &self.scrolled)
            .field("dim", &self.dim)
            .finish_non_exhaustive()
    }
}

/// A number no snapshot has had.
fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl From<window::Screenshot> for Snapshot {
    fn from(screenshot: window::Screenshot) -> Snapshot {
        Snapshot {
            id: next_id(),
            picture: screenshot,
            scrolled: Vector::ZERO,
            dim: None,
        }
    }
}

impl Snapshot {
    /// For a glass inside a scroll, the scroll's offset when the snapshot was taken: the window
    /// drew what was under the glass that much further up and to the left. While the scroll
    /// moves, the glass and what is under it move together, so the stretch stays the one under
    /// it.
    #[must_use]
    pub fn scrolled(self, offset: Vector) -> Snapshot {
        Snapshot {
            id: next_id(),
            scrolled: offset,
            ..self
        }
    }

    /// Seen under `dim`, a colour laid over the whole window between it and the glass: a dialog's
    /// glass sees the window as it shows under the scrim, which the snapshot, taken as the dialog
    /// opens, doesn't hold.
    #[must_use]
    pub fn dimmed(self, dim: Color) -> Snapshot {
        // The same picture: it keeps its id, and the blur kept for it is told apart by its dim.
        Snapshot { dim: Some(dim), ..self }
    }

    /// The window's size in logical pixels when it was taken.
    fn logical(&self) -> Size {
        let Size { width, height } = self.picture.size;
        let scale = self.picture.scale_factor;
        Size::new(width as f32 / scale, height as f32 / scale)
    }

    /// Where the window drew what is under `through` when the snapshot was taken.
    fn drawn(&self, through: Rectangle) -> Rectangle {
        Rectangle {
            x: through.x - self.scrolled.x,
            y: through.y - self.scrolled.y,
            ..through
        }
    }

    /// `through` and `rise` more above it, as far as the window shows it.
    fn reach(&self, through: Rectangle, rise: f32) -> Rectangle {
        let rise = rise.min(self.drawn(through).y).max(0.0);
        Rectangle {
            y: through.y - rise,
            height: through.height + rise,
            ..through
        }
    }

    /// Whether the window held all of what is under `through` when the snapshot was taken.
    fn holds(&self, through: Rectangle) -> bool {
        let drawn = self.drawn(through);
        let window = self.logical();
        drawn.x >= 0.0
            && drawn.y >= 0.0
            && drawn.x + drawn.width <= window.width
            && drawn.y + drawn.height <= window.height
    }

    /// The stretch under `through`, blurred and saturated as the glass sees it.
    fn under(&self, through: Rectangle) -> image::Handle {
        let picture = Pixels {
            width: self.picture.size.width,
            height: self.picture.size.height,
            rgba: &self.picture.rgba,
        };
        let blurred = blur::through(
            picture,
            Rectangle::with_size(self.logical()),
            self.drawn(through),
            self.dim,
        );
        image::Handle::from_rgba(blurred.width, blurred.height, blurred.rgba)
    }
}

/// A snapshot of the latest window as it was last drawn: what a glass opening over the window's
/// own content is handed. The app asks for it as the glass opens and hands the glass `None` until
/// it comes. The window may draw a frame between the asking and the taking, and the glass, waiting,
/// is in neither; what is under it must be drawn by then, so a view that changes as the glass opens
/// (a page it switches to) asks once a frame of it is drawn.
pub fn snapshot() -> Task<Snapshot> {
    window::latest().and_then(window::screenshot).map(Snapshot::from)
}

/// What is under a surface, and who blurs it.
#[derive(Debug, Clone)]
enum Behind {
    /// Nothing the toolkit sees: the compositor blurs what is under the window or the layer.
    Compositor,
    /// A picture the app handed, blurred, laid over the stretch in logical pixels it shows.
    Picture(image::Handle, Rectangle),
    /// The window's own content, of which there is no picture.
    Unseen,
    /// The window's own content, once its snapshot is there.
    Window(Option<Snapshot>),
}

/// What a surface over the window's own content keeps between frames: the stretch of the snapshot
/// it blurred, and the window's size, once it has been resized.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    blurred: RefCell<Option<Blurred>>,
    resized: Option<Size>,
}

impl Kept {
    /// The window was resized.
    pub(crate) fn resized(&mut self, size: Size) {
        self.resized = Some(size);
    }
}

/// A stretch of a snapshot, blurred: which snapshot, seen under which dim, and where.
#[derive(Debug)]
struct Blurred {
    id: u64,
    dim: Option<Color>,
    through: Rectangle,
    handle: image::Handle,
}

/// Whether `outer` holds all of `inner`.
fn holds(outer: Rectangle, inner: Rectangle) -> bool {
    outer.x <= inner.x
        && outer.y <= inner.y
        && outer.x + outer.width >= inner.x + inner.width
        && outer.y + outer.height >= inner.y + inner.height
}

/// A line inside a surface's edge.
#[derive(Debug, Clone, Copy)]
struct Edge {
    colour: Color,
    width: f32,
}

/// What a surface draws under its content: shadows, a picture under the fill, the fill with a line
/// inside its edge, and a highlight along its top edge.
#[derive(Debug, Clone)]
struct Paint {
    corner: f32,
    fill: Color,
    edge: Option<Edge>,
    highlight: Option<Color>,
    shadows: [Shadow; 2],
    /// Device pixels a logical one, which the shadows' pictures are made at.
    scale: f32,
    behind: Behind,
    /// How far the picture under the fill shows, as the surface fades in or out.
    shown: f32,
    /// How far over where it is first drawn the surface rises into place.
    rise: f32,
}

impl Paint {
    /// Whether it waits for the snapshot of the window it is over, drawn nowhere meanwhile.
    fn waits(&self) -> bool {
        matches!(self.behind, Behind::Window(None))
    }

    /// Whether it is over the window's own content with no `picture` of it: what was under the
    /// glass has moved, so it is drawn opaque rather than over that content unblurred.
    fn unseen(&self, picture: Option<&(image::Handle, Rectangle)>) -> bool {
        matches!(self.behind, Behind::Unseen | Behind::Window(Some(_))) && picture.is_none()
    }

    /// The picture under the fill and the stretch it is laid over, if any; for the window's own
    /// content, its snapshot's stretch under `bounds`, blurred the first time, and none where the
    /// snapshot doesn't hold it or once the window is no longer the snapshot's size.
    fn seen(&self, kept: &Kept, bounds: Rectangle) -> Option<(image::Handle, Rectangle)> {
        match &self.behind {
            Behind::Compositor | Behind::Unseen | Behind::Window(None) => None,
            Behind::Picture(handle, through) => Some((handle.clone(), *through)),
            Behind::Window(Some(snapshot)) => {
                if kept.resized.is_some_and(|size| size != snapshot.logical()) || !snapshot.holds(bounds) {
                    return None;
                }
                let mut blurred = kept.blurred.borrow_mut();
                if let Some(kept) = blurred.as_ref()
                    && kept.id == snapshot.id
                    && kept.dim == snapshot.dim
                    && holds(kept.through, bounds)
                {
                    return Some((kept.handle.clone(), kept.through));
                }
                let through = snapshot.reach(bounds, self.rise);
                let handle = snapshot.under(through);
                *blurred = Some(Blurred {
                    id: snapshot.id,
                    dim: snapshot.dim,
                    through,
                    handle: handle.clone(),
                });
                Some((handle, through))
            }
        }
    }

    /// Where the stretch `through` of what is under a glass laid out at `bounds` is drawn: a
    /// picture the app handed was made for a place of its own, the window's content where the
    /// window has it.
    fn placed(&self, through: Rectangle, bounds: Rectangle) -> Rectangle {
        match self.behind {
            Behind::Picture(..) => Rectangle::new(bounds.position(), through.size()),
            _ => through,
        }
    }

    /// Draws it on `bounds` over `picture`, the fill opaque when `opaque`, and says whether it took
    /// layers of its own, which what lies on it then needs one over.
    fn draw(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        viewport: &Rectangle,
        picture: Option<&(image::Handle, Rectangle)>,
        opaque: bool,
    ) -> bool {
        if picture.is_none() && self.highlight.is_none() {
            // The shadows are pictures, which a layer draws after its quads whatever the order,
            // but they lie outside the box, over nothing of the surface's own.
            self.shadows(renderer, bounds);
            self.fill(renderer, bounds, opaque);
            return false;
        }
        // A layer draws its quads, then its shapes, then its pictures, whatever order they came
        // in, and a later layer over an earlier one. So the shadows and the picture take a layer,
        // the fill and its highlight the next, over the picture, and the content the one after,
        // which nothing of the surface's covers. A layer's clip replaces its parent's rather than
        // narrowing it, so each is clipped to the viewport, which already is the parent's.
        renderer.with_layer(*viewport, |renderer| {
            self.shadows(renderer, bounds);
            self.picture(renderer, bounds, picture);
        });
        renderer.with_layer(*viewport, |renderer| self.fill(renderer, bounds, opaque));
        true
    }

    /// The corner at `bounds`' size: a pill's is half its shorter side.
    fn corner(&self, bounds: Rectangle) -> f32 {
        self.corner.min(bounds.width / 2.0).min(bounds.height / 2.0)
    }

    /// The shadows, left out under the shape, so a fill short of opaque never shows a shadow
    /// through it.
    fn shadows(&self, renderer: &mut Renderer, bounds: Rectangle) {
        cast::draw(renderer, bounds, self.corner(bounds), &self.shadows, self.scale);
    }

    /// `picture`, a picture and the stretch it is laid over, under the fill, cut to the shape.
    fn picture(&self, renderer: &mut Renderer, bounds: Rectangle, picture: Option<&(image::Handle, Rectangle)>) {
        let Some((handle, through)) = picture else {
            return;
        };
        renderer.draw_image(cut(handle, self.corner(bounds), self.shown), *through, bounds);
    }

    /// The fill, its edge and the highlight; the fill opaque when `opaque`.
    fn fill(&self, renderer: &mut Renderer, bounds: Rectangle, opaque: bool) {
        let corner = self.corner(bounds);
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: self.edge.map_or_else(
                    || Border::default().rounded(corner),
                    |edge| Border {
                        color: edge.colour,
                        width: edge.width,
                        radius: corner.into(),
                    },
                ),
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(if opaque {
                Color {
                    a: self.shown,
                    ..self.fill
                }
            } else {
                self.fill
            }),
        );
        if let (Some(colour), Some(edge)) = (self.highlight, self.edge) {
            let mut frame = canvas::Frame::new(renderer, bounds.size());
            frame.fill(&crescent(bounds.size(), corner, edge.width), colour);
            renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
                renderer.draw_geometry(frame.into_geometry());
            });
        }
    }
}

/// The highlight inside the top edge of a shape `size` large with corners `corner`: the shape less
/// itself moved `thickness` down, so it is `thickness` tall along the top and thins to nothing down
/// the corners' curves.
fn crescent(size: Size, corner: f32, thickness: f32) -> Path {
    let (w, r, t) = (size.width, corner, thickness);
    // Tangent arcs, each turning the way the outline goes: an `Arc` from a larger angle to a
    // smaller one sweeps the long way round, three quarters of a circle.
    Path::new(|b| {
        b.move_to(Point::new(0.0, r));
        b.arc_to(Point::ORIGIN, Point::new(r, 0.0), r);
        b.line_to(Point::new(w - r, 0.0));
        b.arc_to(Point::new(w, 0.0), Point::new(w, r), r);
        b.line_to(Point::new(w, r + t));
        b.arc_to(Point::new(w, t), Point::new(w - r, t), r);
        b.line_to(Point::new(r, t));
        b.arc_to(Point::new(0.0, t), Point::new(0.0, r + t), r);
        b.close();
    })
}

/// `content` drawn over `paint`: what [`raised`] and [`glass`] are.
struct Surface<'a, M> {
    content: Element<'a, M>,
    paint: Paint,
}

impl<M> Widget<M, Theme, Renderer> for Surface<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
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
        if let Event::Window(window::Event::Resized(size)) = event {
            tree.state.downcast_mut::<Kept>().resized(*size);
        }
        if self.paint.waits() {
            return;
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
        if self.paint.waits() {
            return mouse::Interaction::default();
        }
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
        let bounds = layout.bounds();
        let Some(content) = layout.children().next() else {
            return;
        };
        if self.paint.waits() {
            return;
        }
        let draw_content = |renderer: &mut Renderer| {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
        };
        let picture = self
            .paint
            .seen(tree.state.downcast_ref::<Kept>(), bounds)
            .map(|(handle, through)| (handle, self.paint.placed(through, bounds)));
        let opaque = self.paint.unseen(picture.as_ref());
        if self.paint.draw(renderer, bounds, viewport, picture.as_ref(), opaque) {
            renderer.with_layer(*viewport, draw_content);
        } else {
            draw_content(renderer);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        if self.paint.waits() {
            return None;
        }
        let content = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], content, renderer, viewport, translation)
    }
}

mod blur;
mod cast;

#[cfg(test)]
mod tests;
