//! A symbol drawn in the colour its control gives it, turned a half or a quarter where it discloses
//! something.

use std::f32::consts::FRAC_PI_2;
use std::f32::consts::PI;
use std::time::Instant;

use iced::Element;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::svg;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;

use super::symbol;
use crate::look::Look;
use crate::motion::Motion;
use crate::probe::Tag;
use crate::probe::probe;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Icon;
use crate::tokens::IconSize;

/// `glyph` at `size` in a square box of its size, in the label colour its control draws its content
/// with ([`crate::control`]), so it fades with the label as the control lights.
pub fn inked<'a, M: 'a>(look: &Look, glyph: Icon, size: IconSize) -> Element<'a, M> {
    probe(
        Tag::Icon(glyph.name()),
        Element::new(Inked::new(look, glyph, size, None)),
    )
}

/// [`inked`], turned a half while what it discloses is `open`, turning with it over
/// [`Duration::Medium`] on [`Easing::Standard`]: a disclosing button's chevron.
pub fn turning<'a, M: 'a>(look: &Look, glyph: Icon, size: IconSize, open: bool) -> Element<'a, M> {
    probe(
        Tag::Icon(glyph.name()),
        Element::new(Inked::new(look, glyph, size, Some((Arc::Half, open)))),
    )
}

/// [`inked`], pointing on while what it discloses is shut, a quarter turn back, and as it is drawn
/// while that is `open`: a collapsible's chevron. It turns with the room it opens, over
/// [`Duration::Medium`] on [`Easing::StandardDecel`] and back over [`Duration::Short`] on
/// [`Easing::StandardAccel`]; with reduce motion it jumps.
pub fn pointing<'a, M: 'a>(look: &Look, glyph: Icon, size: IconSize, open: bool) -> Element<'a, M> {
    probe(
        Tag::Icon(glyph.name()),
        Element::new(Inked::new(look, glyph, size, Some((Arc::Quarter, open)))),
    )
}

/// How far a disclosing symbol turns as it opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arc {
    /// From as it is drawn, half round.
    Half,
    /// From a quarter back, to as it is drawn.
    Quarter,
}

impl Arc {
    /// How long a turn toward open, or back, takes and on which curve; none when it jumps.
    fn pace(self, opening: bool, motion: Motion) -> Option<(Duration, Easing)> {
        match (self, opening) {
            (Arc::Half, _) => Some((Duration::Medium, Easing::Standard)),
            (Arc::Quarter, _) if motion.is_reduced() => None,
            (Arc::Quarter, true) => Some((Duration::Medium, Easing::StandardDecel)),
            (Arc::Quarter, false) => Some((Duration::Short, Easing::StandardAccel)),
        }
    }

    /// Its angle `turned` of the way open.
    fn angle(self, turned: f32) -> f32 {
        match self {
            Arc::Half => turned * PI,
            Arc::Quarter => (turned - 1.0) * FRAC_PI_2,
        }
    }
}

struct Inked {
    handle: svg::Handle,
    px: f32,
    turns: Option<(Arc, bool)>,
    motion: Motion,
}

impl Inked {
    fn new(look: &Look, glyph: Icon, size: IconSize, turns: Option<(Arc, bool)>) -> Inked {
        Inked {
            handle: symbol(glyph, size, look.scale),
            px: f32::from(size.px()),
            turns,
            motion: look.motion,
        }
    }

    fn target(&self) -> f32 {
        f32::from(u8::from(self.turns.is_some_and(|(_, open)| open)))
    }
}

/// How far a disclosing symbol has turned, 0 to 1, and since when it moves.
struct Turn {
    from: f32,
    to: f32,
    at: Instant,
}

impl Turn {
    fn value(&self, arc: Arc, motion: Motion, now: Instant) -> f32 {
        let t = arc.pace(self.to > self.from, motion).map_or(1.0, |(duration, easing)| {
            motion.progress(duration, easing, now.saturating_duration_since(self.at))
        });
        self.from + (self.to - self.from) * t
    }

    fn moving(&self, arc: Arc, motion: Motion, now: Instant) -> bool {
        arc.pace(self.to > self.from, motion)
            .is_some_and(|(duration, _)| now.saturating_duration_since(self.at) < motion.duration(duration))
            && (self.to - self.from).abs() > f32::EPSILON
    }
}

impl<M> Widget<M, Theme, Renderer> for Inked {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Turn>()
    }

    fn state(&self) -> tree::State {
        let at = self.target();
        tree::State::new(Turn {
            from: at,
            to: at,
            at: Instant::now(),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let now = Instant::now();
        let turn = tree.state.downcast_mut::<Turn>();
        let to = self.target();
        let Some((arc, _)) = self.turns else {
            return;
        };
        if (to - turn.to).abs() > f32::EPSILON {
            *turn = Turn {
                from: turn.value(arc, self.motion, now),
                to,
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
            && let Some((arc, _)) = self.turns
            && tree.state.downcast_ref::<Turn>().moving(arc, self.motion, *now)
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
        viewport: &Rectangle,
    ) {
        use iced::advanced::svg::Renderer as _;
        let colour = style.text_color;
        let angle = self.turns.map_or(0.0, |(arc, _)| {
            arc.angle(
                tree.state
                    .downcast_ref::<Turn>()
                    .value(arc, self.motion, Instant::now()),
            )
        });
        renderer.draw_svg(
            svg::Svg::new(self.handle.clone())
                .color(iced::Color { a: 1.0, ..colour })
                .opacity(colour.a)
                .rotation(angle),
            layout.bounds(),
            *viewport,
        );
    }
}
