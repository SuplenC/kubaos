//! A symbol between two states that morphs from one to the other: play and pause, where a press
//! swaps one for the other (`docs/design/components/icon-button.md`).

use std::time::Instant;

use iced::Color;
use iced::Element;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Vector;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::widget::canvas;
use iced::widget::canvas::Path;

use crate::look::Look;
use crate::motion::Motion;
use crate::probe::Tag;
use crate::probe::probe;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;

/// The symbols' grid, in units.
const GRID: f32 = 24.0;

/// A shape's four corners on the grid.
type Shape = [[f32; 2]; 4];

/// The symbols that morph into each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Morph {
    /// Play, then pause: play's triangle is its two halves, which part into pause's two bars.
    PlayPause,
}

impl Morph {
    /// The pair's name, as a symbol's: what the geometry check reads.
    pub fn name(self) -> &'static str {
        match self {
            Morph::PlayPause => "play_pause",
        }
    }

    /// Its two shapes in its first state and in its second, corner for corner. The first half of
    /// play runs half a unit into the second, so no seam shows between them; both are drawn solid,
    /// a stroke's width out from the outline symbols' paths, so they stand as big.
    fn shapes(self) -> ([Shape; 2], [Shape; 2]) {
        match self {
            Morph::PlayPause => (
                [
                    [[6.0, 3.0], [6.0, 21.0], [14.0, 16.2], [14.0, 7.8]],
                    [[13.5, 7.4], [13.5, 16.6], [21.0, 12.0], [21.0, 12.0]],
                ],
                [
                    [[5.0, 4.0], [5.0, 20.0], [11.0, 20.0], [11.0, 4.0]],
                    [[13.0, 4.0], [13.0, 20.0], [19.0, 20.0], [19.0, 4.0]],
                ],
            ),
        }
    }

    /// Fills its shapes `at` of the way from the first state to the second, in a box `size`
    /// across at `origin`, in `colour`.
    pub(crate) fn fill(self, renderer: &mut Renderer, origin: Point, size: f32, at: f32, colour: Color) {
        let (from, to) = self.shapes();
        let unit = size / GRID;
        let mut frame = canvas::Frame::new(renderer, Size::new(size, size));
        for (off, on) in from.iter().zip(&to) {
            let shape = Path::new(|b| {
                for (i, (&[ax, ay], &[zx, zy])) in off.iter().zip(on).enumerate() {
                    let corner = Point::new((ax + (zx - ax) * at) * unit, (ay + (zy - ay) * at) * unit);
                    if i == 0 {
                        b.move_to(corner);
                    } else {
                        b.line_to(corner);
                    }
                }
                b.close();
            });
            frame.fill(&shape, colour);
        }
        renderer.with_translation(Vector::new(origin.x, origin.y), |renderer| {
            renderer.draw_geometry(frame.into_geometry());
        });
    }
}

/// `pair` at `size` in a square box of its size, in the label colour its control draws its content
/// with, in its second state when `on`: every corner moves to the other state's place over
/// [`Duration::Short`] on [`Easing::Standard`] as `on` changes, never a cross-fade, and at once
/// with reduced motion.
pub fn morphing<'a, M: 'a>(look: &Look, pair: Morph, size: IconSize, on: bool) -> Element<'a, M> {
    probe(
        Tag::Icon(pair.name()),
        Element::new(Morphing {
            pair,
            px: f32::from(size.px()),
            on: f32::from(u8::from(on)),
            motion: look.motion,
        }),
    )
}

/// How far a morphing symbol stands from its first state to its second, 0 to 1: the tree's
/// [`morphing`], what a glow round it draws.
pub(crate) fn morphed(tree: &Tree, motion: Motion) -> f32 {
    if tree.tag != tree::Tag::of::<Moving>() {
        return 0.0;
    }
    tree.state.downcast_ref::<Moving>().value(motion, Instant::now())
}

struct Morphing {
    pair: Morph,
    px: f32,
    on: f32,
    motion: Motion,
}

/// Where a morphing symbol is going, from where, and since when.
struct Moving {
    from: f32,
    to: f32,
    at: Instant,
}

impl Moving {
    fn value(&self, motion: Motion, now: Instant) -> f32 {
        if motion.is_reduced() {
            return self.to;
        }
        let t = motion.progress(
            Duration::Short,
            Easing::Standard,
            now.saturating_duration_since(self.at),
        );
        self.from + (self.to - self.from) * t
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        !motion.is_reduced()
            && now.saturating_duration_since(self.at) < motion.duration(Duration::Short)
            && (self.to - self.from).abs() > f32::EPSILON
    }
}

impl<M> Widget<M, Theme, Renderer> for Morphing {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Moving>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Moving {
            from: self.on,
            to: self.on,
            at: Instant::now(),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let now = Instant::now();
        let moving = tree.state.downcast_mut::<Moving>();
        if (self.on - moving.to).abs() > f32::EPSILON {
            *moving = Moving {
                from: moving.value(self.motion, now),
                to: self.on,
                at: now,
            };
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.px), Length::Fixed(self.px))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::new(self.px, self.px))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        if let iced::Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && tree.state.downcast_ref::<Moving>().moving(self.motion, *now)
        {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let at = tree.state.downcast_ref::<Moving>().value(self.motion, Instant::now());
        self.pair
            .fill(renderer, layout.bounds().position(), self.px, at, style.text_color);
    }
}
