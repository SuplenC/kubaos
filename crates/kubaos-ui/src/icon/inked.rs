//! A symbol drawn in the colour its control gives it, turned a half where it discloses something.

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
        Element::new(Inked::new(look, glyph, size, Some(open))),
    )
}

struct Inked {
    handle: svg::Handle,
    px: f32,
    open: Option<bool>,
    motion: Motion,
}

impl Inked {
    fn new(look: &Look, glyph: Icon, size: IconSize, open: Option<bool>) -> Inked {
        Inked {
            handle: symbol(glyph, size, look.scale),
            px: f32::from(size.px()),
            open,
            motion: look.motion,
        }
    }

    fn target(&self) -> f32 {
        f32::from(u8::from(self.open == Some(true)))
    }
}

/// How far a disclosing symbol has turned, 0 to 1, and since when it moves.
struct Turn {
    from: f32,
    to: f32,
    at: Instant,
}

impl Turn {
    fn value(&self, motion: Motion, now: Instant) -> f32 {
        let t = motion.progress(
            Duration::Medium,
            Easing::Standard,
            now.saturating_duration_since(self.at),
        );
        self.from + (self.to - self.from) * t
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        now.saturating_duration_since(self.at) < motion.duration(Duration::Medium)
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
        if (to - turn.to).abs() > f32::EPSILON {
            *turn = Turn {
                from: turn.value(self.motion, now),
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
            && tree.state.downcast_ref::<Turn>().moving(self.motion, *now)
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
        let turned = tree.state.downcast_ref::<Turn>().value(self.motion, Instant::now());
        renderer.draw_svg(
            svg::Svg::new(self.handle.clone())
                .color(iced::Color { a: 1.0, ..colour })
                .opacity(colour.a)
                .rotation(turned * PI),
            layout.bounds(),
            *viewport,
        );
    }
}
