//! Fades: several widgets at one opacity, a view whose edges fade to nothing, and one cut to its
//! surface's rounded corners.
//!
//! What fades is drawn apart and laid down as one picture, so nothing in it shows through anything
//! else in it, and whatever lies behind it (glass, a picture, a lit card's glow) is left as it is:
//! a fade never paints a colour over anything.
//!
//! # Owns
//!
//! - [`group`], [`mask`], [`mask_sides`] and [`rounded`], which a widget draws its content through,
//!   [`fading`], a widget that fades what it holds in and out, and [`at`], one that draws what it
//!   holds at an opacity its owner keeps.
//! - [`Fade`], how far something has come or gone, which a widget keeps in its state.
//!
//! # Not here
//!
//! - Drawing it: both renderers' own, `vendor/iced_wgpu` and `vendor/iced_tiny_skia`.
//! - A colour fading on its own (a thumb, a fill): [`crate::color::mix`], which costs nothing.

mod at;

use std::fmt;
use std::slice;
use std::time::Instant;

pub use at::At;
pub use at::at;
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
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use crate::elevation;
use crate::look::Look;
use crate::motion::Motion;
use crate::tokens::Duration;
use crate::tokens::Easing;

/// Draws what `draw` draws within `bounds` at `opacity`, as one picture. At 1 it is drawn straight
/// onto what is there, and at 0 not at all, so a fade costs nothing at either end.
///
/// Like a layer, it lies over whatever its parent layer draws, after it as well as before it.
///
/// What is drawn past `bounds` is cut, so they hold any shadow or glow that fades with it.
pub fn group(renderer: &mut Renderer, bounds: Rectangle, opacity: f32, draw: impl FnOnce(&mut Renderer)) {
    if opacity <= 0.0 {
        return;
    }
    if opacity >= 1.0 {
        draw(renderer);
        return;
    }
    faded(renderer, bounds, Way::Down, [(bounds.y, opacity); 4], draw);
}

/// How one edge of a view fades to nothing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edge {
    /// How far in from the edge nothing shows.
    pub clear: f32,
    /// How far past that it takes to show whole.
    pub over: f32,
    /// How much of the fade is on, 0 to 1.
    pub strength: f32,
}

/// Draws what `draw` draws within `bounds`, a view cut at `viewport`, its top and its bottom
/// fading to nothing as `top` and `bottom` say. With neither on, it is drawn straight onto what is
/// there.
pub fn mask(
    renderer: &mut Renderer,
    bounds: Rectangle,
    viewport: &Rectangle,
    top: Edge,
    bottom: Edge,
    draw: impl FnOnce(&mut Renderer),
) {
    if top.strength <= 0.0 && bottom.strength <= 0.0 {
        draw(renderer);
        return;
    }
    let Some(shown) = bounds.intersection(viewport) else {
        return;
    };
    faded(
        renderer,
        shown,
        Way::Down,
        stops(bounds.y, bounds.height, top, bottom),
        draw,
    );
}

/// [`mask`], the view's start and its end fading, left and right.
pub fn mask_sides(
    renderer: &mut Renderer,
    bounds: Rectangle,
    viewport: &Rectangle,
    start: Edge,
    end: Edge,
    draw: impl FnOnce(&mut Renderer),
) {
    if start.strength <= 0.0 && end.strength <= 0.0 {
        draw(renderer);
        return;
    }
    let Some(shown) = bounds.intersection(viewport) else {
        return;
    };
    faded(
        renderer,
        shown,
        Way::Across,
        stops(bounds.x, bounds.width, start, end),
        draw,
    );
}

/// Draws what `draw` draws, cut to `bounds` with its corners at `corner`.
///
/// Like [`group`], it is drawn apart, so it is for what would show past the corners, as a list
/// scrolled in a rounded surface does.
pub fn rounded(renderer: &mut Renderer, bounds: Rectangle, corner: f32, draw: impl FnOnce(&mut Renderer)) {
    apart(renderer, draw, |renderer| match renderer {
        Renderer::Primary(wgpu) => wgpu.start_rounded(bounds, corner),
        Renderer::Secondary(software) => software.start_rounded(bounds, corner),
    });
}

/// Where each stop of a mask is along a view `length` long from `from`, and its strength, in the
/// order they come: a view too short for both fades starts the last one where the first one ends.
fn stops(from: f32, length: f32, first: Edge, last: Edge) -> [(f32, f32); 4] {
    let end = from + length;
    let comes = from + first.clear;
    let whole = comes + first.over;
    let goes = (end - last.clear - last.over).max(whole);
    let gone = (end - last.clear).max(goes);
    [
        (comes, 1.0 - first.strength),
        (whole, 1.0),
        (goes, 1.0),
        (gone, 1.0 - last.strength),
    ]
}

/// Which way a fade's stops lie.
#[derive(Clone, Copy)]
enum Way {
    Down,
    Across,
}

fn faded(
    renderer: &mut Renderer,
    bounds: Rectangle,
    way: Way,
    stops: [(f32, f32); 4],
    draw: impl FnOnce(&mut Renderer),
) {
    apart(renderer, draw, |renderer| match (renderer, way) {
        (Renderer::Primary(wgpu), Way::Down) => wgpu.start_fade(bounds, stops),
        (Renderer::Primary(wgpu), Way::Across) => wgpu.start_side_fade(bounds, stops),
        (Renderer::Secondary(software), Way::Down) => software.start_fade(bounds, stops),
        (Renderer::Secondary(software), Way::Across) => software.start_side_fade(bounds, stops),
    });
}

/// Draws what `draw` draws apart, once `start` has begun the fade it is laid down by.
fn apart(renderer: &mut Renderer, draw: impl FnOnce(&mut Renderer), start: impl FnOnce(&mut Renderer)) {
    start(renderer);
    draw(renderer);
    match renderer {
        Renderer::Primary(wgpu) => wgpu.end_fade(),
        Renderer::Secondary(software) => software.end_fade(),
    }
}

/// How something comes and how it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    pub comes: (Duration, Easing),
    pub goes: (Duration, Easing),
}

impl Timing {
    /// A popover's.
    pub const POPOVER: Timing = Timing {
        comes: (Duration::Short, Easing::EmphasizedDecel),
        goes: (Duration::Micro, Easing::EmphasizedAccel),
    };
}

/// How far something has come or gone, 0 to 1. Under reduced motion it comes and goes at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    timing: Timing,
    shown: bool,
    /// When it last started to come or go, and how far it had come then.
    at: Instant,
    from: f32,
}

impl Fade {
    /// At rest, there when `shown`.
    pub fn new(timing: Timing, shown: bool) -> Fade {
        Fade {
            timing,
            shown,
            at: Instant::now(),
            from: f32::from(u8::from(shown)),
        }
    }

    /// It comes or goes from `now`; the same again changes nothing, so a view can say so on every
    /// frame.
    pub fn to(&mut self, shown: bool, motion: Motion, now: Instant) {
        if shown == self.shown {
            return;
        }
        self.from = self.value(motion, now);
        self.shown = shown;
        self.at = now;
    }

    /// Whether it is there or coming, rather than gone or going.
    pub fn shown(&self) -> bool {
        self.shown
    }

    /// How much of it shows at `now`.
    pub fn value(&self, motion: Motion, now: Instant) -> f32 {
        let to = f32::from(u8::from(self.shown));
        if motion.is_reduced() {
            return to;
        }
        let (duration, easing) = self.going();
        let t = motion.progress(duration, easing, now.saturating_duration_since(self.at));
        self.from + (to - self.from) * t
    }

    /// Whether it is still on its way at `now`.
    pub fn moving(&self, motion: Motion, now: Instant) -> bool {
        let to = f32::from(u8::from(self.shown));
        let (duration, _) = self.going();
        !motion.is_reduced()
            && now.saturating_duration_since(self.at) < motion.duration(duration)
            && (to - self.from).abs() > f32::EPSILON
    }

    fn going(&self) -> (Duration, Easing) {
        if self.shown {
            self.timing.comes
        } else {
            self.timing.goes
        }
    }
}

/// `content`, there while `shown`, coming and going as one picture, its shadows with it, as
/// `timing` says. It keeps its room whether it is there or not, and takes no input as it goes or
/// once it is gone.
pub fn fading<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    shown: bool,
    timing: Timing,
) -> Fading<'a, M> {
    Fading {
        content: content.into(),
        shown,
        timing,
        motion: look.motion,
    }
}

/// What fades in and out, built by [`fading`].
pub struct Fading<'a, M> {
    content: Element<'a, M>,
    shown: bool,
    timing: Timing,
    motion: Motion,
}

impl<M> fmt::Debug for Fading<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fading")
            .field("shown", &self.shown)
            .field("timing", &self.timing)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> From<Fading<'a, M>> for Element<'a, M> {
    fn from(fading: Fading<'a, M>) -> Self {
        Element::new(fading)
    }
}

impl<M> Widget<M, Theme, Renderer> for Fading<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Fade>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Fade::new(self.timing, self.shown))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let fade = tree.state.downcast_mut::<Fade>();
        fade.timing = self.timing;
        fade.to(self.shown, self.motion, Instant::now());
        tree.diff_children(slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        // What has gone says nothing: it takes no focus, and the geometry check finds nothing drawn.
        if !self.shown {
            return;
        }
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        if let Event::Window(window::Event::RedrawRequested(at)) = event
            && tree.state.downcast_ref::<Fade>().moving(self.motion, *at)
        {
            shell.request_redraw();
        }
        if !self.shown {
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !self.shown {
            return mouse::Interaction::default();
        }
        self.content
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        let opacity = tree.state.downcast_ref::<Fade>().value(self.motion, Instant::now());
        let Some(bounds) = layout.bounds().expand(elevation::SHADOW_REACH).intersection(viewport) else {
            return;
        };
        group(renderer, bounds, opacity, |renderer| {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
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
        if !self.shown {
            return None;
        }
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
