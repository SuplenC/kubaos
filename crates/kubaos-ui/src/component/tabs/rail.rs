//! The rail along a row of tabs' well, and its lit stretch under the picked choice.
//!
//! A pick sends the stretch from the old choice to the new one: its leading edge goes over
//! [`Duration::Short`], its trailing one a [`Duration::Micro`] later over [`Duration::Medium`],
//! so it stretches as it travels and catches up, and its core flashes as it goes. With reduced
//! motion it is on the new choice at once and only the flash plays.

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

use super::well::shares;
use crate::color;
use crate::focus::Light;
use crate::focus::bands;
use crate::focus::fade;
use crate::look::Look;
use crate::motion::Motion;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Space;

/// How far inside its choice's share the lit stretch ends, each side: where the words' room does.
const WORDS_INSET: Space = Space::S12;

/// The lit stretch's two edges along the well, from its left edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Edges {
    pub(super) left: f32,
    pub(super) right: f32,
}

/// The stretch on its way from one choice to another.
#[derive(Debug, Clone, Copy)]
pub(super) struct Travel {
    pub(super) from: Edges,
    pub(super) to: Edges,
    /// When the pick that sent it was made.
    pub(super) at: Instant,
}

impl Travel {
    /// Where the stretch is at `now`.
    pub(super) fn edges(&self, motion: Motion, now: Instant) -> Edges {
        if motion.is_reduced() {
            return self.to;
        }
        let elapsed = now.saturating_duration_since(self.at);
        let lead = motion.progress(Duration::Short, Easing::EmphasizedDecel, elapsed);
        let late = elapsed.saturating_sub(motion.duration(Duration::Micro));
        let trail = motion.progress(Duration::Medium, Easing::EmphasizedDecel, late);
        let (left, right) = if self.to.left >= self.from.left {
            (trail, lead)
        } else {
            (lead, trail)
        };
        Edges {
            left: self.from.left + (self.to.left - self.from.left) * left,
            right: self.from.right + (self.to.right - self.from.right) * right,
        }
    }

    /// How far toward its flash the stretch is at `now`, 0 to 1: up over [`Duration::Micro`] and
    /// back over [`Duration::Long`].
    pub(super) fn flash(&self, motion: Motion, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.at);
        let rise = motion.duration(Duration::Micro);
        if elapsed < rise {
            motion.progress(Duration::Micro, Easing::Standard, elapsed)
        } else {
            1.0 - motion.progress(Duration::Long, Easing::Standard, elapsed.saturating_sub(rise))
        }
    }

    pub(super) fn moving(&self, motion: Motion, now: Instant) -> bool {
        let last = if motion.is_reduced() {
            motion.duration(Duration::Long)
        } else {
            motion.duration(Duration::Medium).max(motion.duration(Duration::Long))
        };
        now.saturating_duration_since(self.at) < motion.duration(Duration::Micro) + last
    }
}

struct State {
    light: Light,
    picked: Option<usize>,
    travel: Option<Travel>,
    /// Every choice's stretch, as last laid out.
    stretches: Vec<Edges>,
}

impl State {
    fn resting(&self) -> Option<Edges> {
        self.picked.and_then(|picked| self.stretches.get(picked).copied())
    }

    fn edges(&self, motion: Motion, now: Instant) -> Option<Edges> {
        match &self.travel {
            Some(travel) if travel.moving(motion, now) => Some(travel.edges(motion, now)),
            _ => self.resting(),
        }
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        self.light.moving(motion, now) || self.travel.is_some_and(|travel| travel.moving(motion, now))
    }
}

/// `content`, a ringed well of `count` choices, with the rail along its foot, lit under the
/// `picked` one.
pub(super) struct Rail<'a, M> {
    content: Element<'a, M>,
    look: Look,
    count: usize,
    picked: Option<usize>,
    lit: bool,
    disabled: bool,
    stranded: bool,
}

impl<'a, M> Rail<'a, M> {
    pub(super) fn new(
        look: &Look,
        content: impl Into<Element<'a, M>>,
        count: usize,
        picked: Option<usize>,
    ) -> Rail<'a, M> {
        Rail {
            content: content.into(),
            look: *look,
            count,
            picked: picked.filter(|&picked| picked < count),
            lit: false,
            disabled: false,
            stranded: false,
        }
    }

    /// Whether the rail is lit and its stretch flares, as the keyboard or a lit list row has it.
    pub(super) fn lit(self, lit: bool) -> Self {
        Rail { lit, ..self }
    }

    /// Whether the row can't be used: the rail and its stretch dimmed, with no glow.
    pub(super) fn disabled(self, disabled: bool) -> Self {
        Rail { disabled, ..self }
    }

    /// Whether the picked choice alone can't be used: its stretch dimmed, with no glow.
    pub(super) fn stranded(self, stranded: bool) -> Self {
        Rail { stranded, ..self }
    }

    /// The rail's thickness: whole device pixels.
    fn thick(&self) -> f32 {
        let logical = match self.look.mode {
            Mode::Dark => tokens::TABS_RAIL,
            Mode::Light => tokens::TABS_RAIL_DAY,
        };
        self.look.scale.stroke(f32::from(logical))
    }
}

/// How opaque the stretch's glow is `d` logical pixels out from it: always its tube's own, and
/// `lit` of the way lit the keyboard's near and far over it, all `gain` times as bright.
fn glow(d: f32, lit: f32, gain: f32) -> f32 {
    let parts = [
        fade(d, tokens::FOCUS_CONTENT_NEAR, tokens::FOCUS_CONTENT_GLOW),
        fade(d, tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY * lit),
        fade(d, tokens::FOCUS_FAR, tokens::FOCUS_FAR_OPACITY * lit),
    ];
    1.0 - parts
        .into_iter()
        .map(|part| 1.0 - (part * gain).min(1.0))
        .product::<f32>()
}

impl<M> Widget<M, Theme, Renderer> for Rail<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            light: Light::new(self.lit, Instant::now()),
            picked: self.picked,
            travel: None,
            stretches: Vec::new(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let now = Instant::now();
        let motion = self.look.motion;
        let state = tree.state.downcast_mut::<State>();
        state.light.to(self.lit, motion, now);
        if state.picked != self.picked {
            // A pick made mid-flight starts from wherever the stretch is, and one from no pick
            // under the choice itself.
            let from = state.edges(motion, now);
            state.picked = self.picked;
            state.travel = state.resting().map(|to| Travel {
                from: from.unwrap_or(to),
                to,
                at: now,
            });
        }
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
        let state = tree.state.downcast_mut::<State>();
        let inset = f32::from(WORDS_INSET.px());
        let stretches: Vec<Edges> = shares(node.size().width, self.count, self.look.scale)
            .into_iter()
            .map(|span| Edges {
                left: span.x + inset,
                right: (span.x + span.width - inset).max(span.x + inset),
            })
            .collect();
        if state.stretches != stretches {
            // A resize puts a stretch on its way where it is going.
            state.travel = None;
            state.stretches = stretches;
        }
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
            && tree.state.downcast_ref::<State>().moving(self.look.motion, *now)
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
        let look = self.look;
        let c = &look.colors;
        let scale = look.scale;
        let state = tree.state.downcast_ref::<State>();
        let lit = if self.disabled {
            0.0
        } else {
            state.light.value(look.motion, now)
        };
        let dimmed = Opacity::DisabledContent.value();
        let bounds = layout.bounds();
        let thick = self.thick();
        let along = |left: f32, right: f32| Rectangle {
            x: bounds.x + left,
            y: bounds.y + bounds.height - thick,
            width: right - left,
            height: thick,
        };
        let solid = |renderer: &mut Renderer, bounds: Rectangle, colour: Color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        };
        let inset = bounds.height / 2.0;
        let (rest, full) = (Opacity::SpinnerTrack.value(), Opacity::TrackLit.value());
        let unlit = (rest + (full - rest) * lit) * if self.disabled { dimmed } else { 1.0 };
        // Over the tube round the well, whose line is a layer of its own.
        renderer.with_layer(*viewport, |renderer| {
            solid(
                renderer,
                along(inset, bounds.width - inset),
                color::alpha(c.primary, unlit),
            );
            let Some(edges) = state.edges(look.motion, now) else {
                return;
            };
            let dark = self.disabled || self.stranded;
            let signs = if dark { 0.0 } else { look.signs() };
            let flash = state.travel.map_or(0.0, |travel| travel.flash(look.motion, now));
            let stretch = along(scale.snap(edges.left), scale.snap(edges.right));
            if signs > 0.0 {
                let gain = signs * (1.0 + (tokens::FOCUS_PRESSED_GLOW - 1.0) * flash);
                for (out, opacity) in bands(scale, tokens::FOCUS_FAR, |d| glow(d, lit, gain)) {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: stretch.expand(out),
                            border: Border {
                                color: color::alpha(c.primary, opacity),
                                width: out,
                                radius: out.into(),
                            },
                            snap: true,
                            ..renderer::Quad::default()
                        },
                        Background::Color(Color::TRANSPARENT),
                    );
                }
            }
            let glass = color::recipe(c, look.mode, &tokens::PRIMARY_GLASS);
            let core = color::derived(c, tokens::PRIMARY_CORE);
            let hot = color::recipe(c, look.mode, &tokens::PRIMARY_FLASH);
            let colour = color::mix(color::mix(glass, core, signs), hot, flash);
            solid(
                renderer,
                stretch,
                color::alpha(colour, if dark { dimmed } else { 1.0 }),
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

impl<'a, M: 'a> From<Rail<'a, M>> for Element<'a, M> {
    fn from(rail: Rail<'a, M>) -> Self {
        Element::new(rail)
    }
}
