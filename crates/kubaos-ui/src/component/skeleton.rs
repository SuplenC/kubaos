//! Skeletons: the shape of what is loading, held in its place until it arrives.
//!
//! A list being scanned or a picture being decoded shows its skeleton, so what arrives takes the
//! room already kept for it and moves nothing.
//!
//! # Owns
//!
//! - [`skeleton`] and its [`Bone`]s.
//!
//! # Not here
//!
//! - The box a picture loads in, which holds a skeleton of its own: [`crate::component::media`].

use std::sync::OnceLock;
use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Shadow;
use iced::Size as IcedSize;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::renderer;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::mouse;
use iced::window;

use crate::color;
use crate::look::Corner;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::motion::ease;
use crate::probe;
use crate::probe::Fixed;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Type;

/// What a skeleton stands in for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bone {
    /// A line of text in a style: as wide as its room, the style's line tall, the small radius.
    Line(Type),
    /// A symbol or a tile: an icon size's circle.
    Circle(IconSize),
    /// A box: as wide as its room, a size tall, at a radius role.
    Block(Size, Radius),
}

impl Bone {
    fn word(self) -> &'static str {
        match self {
            Bone::Line(_) => "line",
            Bone::Circle(_) => "circle",
            Bone::Block(..) => "block",
        }
    }
}

/// A skeleton of `bone`: glass of the accent with no edge, [`Opacity::Skeleton`] of it
/// ([`Opacity::SkeletonLight`] by day), that breathes while it shows, as a sign's gas warms up
/// before it lights. Every bone rises to [`Opacity::SkeletonPeak`] over [`Duration::Hum`] and
/// falls back over it on [`Easing::Standard`], together; at night a faint glow comes and goes with
/// the peak. With reduced motion it holds still at rest.
pub fn skeleton<'a, M: 'a>(look: &Look, bone: Bone) -> Element<'a, M> {
    let (width, height, corner) = match bone {
        Bone::Line(style) => (Length::Fill, f32::from(style.line()), Radius::Small),
        Bone::Circle(across) => {
            let side = f32::from(across.px());
            (Length::Fixed(side), side, Radius::Full)
        }
        Bone::Block(size, corner) => (Length::Fill, f32::from(size.px()), corner),
    };
    let shape = glass(look, width, Length::Fixed(height), corner);
    probe::component("Skeleton", [bone.word(), "", ""], Fixed::NONE, shape)
}

/// A skeleton's breathing glass, as wide and tall as it is given, for a part that holds a skeleton
/// of its own and says what it is itself.
pub(crate) fn glass<'a, M: 'a>(
    look: &Look,
    width: Length,
    height: Length,
    corner: impl Into<Corner>,
) -> Element<'a, M> {
    let (rest, peak, glow) = match look.mode {
        Mode::Dark => (Opacity::Skeleton, Opacity::SkeletonPeak, Opacity::SkeletonGlow.value()),
        Mode::Light => (Opacity::SkeletonLight, Opacity::SkeletonLightPeak, 0.0),
    };
    Element::new(Glass {
        size: IcedSize::new(width, height),
        corner: radius(corner),
        tone: look.colors.primary,
        rest: rest.value(),
        peak: peak.value(),
        glow,
        motion: look.motion,
    })
}

/// A skeleton's glass at rest, for a part whose placeholder is held still: what it stands in for
/// isn't coming.
pub(crate) fn at_rest(look: &Look) -> Color {
    let rest = match look.mode {
        Mode::Dark => Opacity::Skeleton,
        Mode::Light => Opacity::SkeletonLight,
    };
    color::alpha(look.colors.primary, rest.value())
}

struct Glass {
    size: IcedSize<Length>,
    corner: f32,
    tone: Color,
    /// The fill's opacity at rest and at the breath's peak, and the glow's at the peak.
    rest: f32,
    peak: f32,
    glow: f32,
    motion: Motion,
}

/// Where a bone is in its breath.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Breath {
    /// Not drawn yet.
    New,
    /// Drawn once, at rest: it breathes from its second frame, so a frame drawn alone (a
    /// screenshot) always shows it at rest.
    Drawn,
    /// How warm the glass is, 0 at rest to 1 at the peak.
    At(f32),
}

/// How warm every bone's glass is at `now`, 0 to 1: one clock for them all, so they breathe
/// together whenever each came.
fn hum(motion: Motion, now: Instant) -> f32 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    let half = motion.duration(Duration::Hum).as_secs_f64();
    let passed = now.saturating_duration_since(*EPOCH.get_or_init(|| now)).as_secs_f64();
    #[expect(clippy::cast_possible_truncation, reason = "A share of a breath, 0 to 2.")]
    let at = ((passed / half) % 2.0) as f32;
    ease(Easing::Standard, if at <= 1.0 { at } else { 2.0 - at })
}

impl<M> Widget<M, Theme, Renderer> for Glass {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Breath>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Breath::New)
    }

    fn size(&self) -> IcedSize<Length> {
        self.size
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.size.width, self.size.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let breath = tree.state.downcast_mut::<Breath>();
        if self.motion.is_reduced() {
            *breath = Breath::Drawn;
            return;
        }
        // Out of view it draws no frames.
        if !layout.bounds().intersects(viewport) {
            return;
        }
        *breath = match breath {
            Breath::New => Breath::Drawn,
            Breath::Drawn | Breath::At(_) => Breath::At(hum(self.motion, *now)),
        };
        shell.request_redraw();
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let warm = match tree.state.downcast_ref::<Breath>() {
            Breath::New | Breath::Drawn => 0.0,
            Breath::At(warm) => *warm,
        };
        let fill = color::alpha(self.tone, self.rest + (self.peak - self.rest) * warm);
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: Border::default().rounded(self.corner),
                shadow: Shadow {
                    color: color::alpha(self.tone, self.glow * warm),
                    offset: Vector::ZERO,
                    blur_radius: f32::from(tokens::FOCUS_NEAR),
                },
                snap: true,
            },
            Background::Color(fill),
        );
    }
}

#[cfg(test)]
mod tests;
