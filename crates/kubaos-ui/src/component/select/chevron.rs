//! A select's chevron, turned up as its list opens.

use std::f32::consts::PI;
use std::time::Instant;

use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::svg;
use iced::advanced::svg::Renderer as _;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use super::List;
use super::picker::starts;
use crate::fade::Fade;
use crate::fade::Timing;
use crate::icon::Icon;
use crate::icon::symbol;
use crate::look::Look;
use crate::motion::Motion;
use crate::probe::Tag;
use crate::probe::probe;
use crate::tokens::IconSize;

/// A chevron at `size` in `ink`, its control's where `None`, turned up while `open`, as `timing`
/// says.
pub(super) fn chevron<'a, M: 'a>(
    look: &Look,
    size: IconSize,
    ink: Option<Color>,
    timing: Timing,
    open: bool,
    list: &List,
) -> Element<'a, M> {
    let glyph = Icon::ExpandMore;
    let drawn = Chevron {
        handle: symbol(glyph, size, look.scale),
        side: f32::from(size.px()),
        ink,
        timing,
        open,
        taken: list.taken().is_some(),
        motion: look.motion,
    };
    probe(Tag::Icon(glyph.name()), Element::new(drawn))
}

struct Chevron {
    handle: svg::Handle,
    side: f32,
    ink: Option<Color>,
    timing: Timing,
    open: bool,
    taken: bool,
    motion: Motion,
}

impl<M> Widget<M, Theme, Renderer> for Chevron {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Fade>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Fade::new(self.timing, self.open))
    }

    fn diff(&self, tree: &mut Tree) {
        let at = starts(self.open, self.taken, self.motion);
        tree.state.downcast_mut::<Fade>().to(self.open, self.motion, at);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.side), Length::Fixed(self.side))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::new(self.side, self.side))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && tree.state.downcast_ref::<Fade>().moving(self.motion, *now)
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
        let ink = self.ink.unwrap_or(style.text_color);
        let turned = tree.state.downcast_ref::<Fade>().value(self.motion, Instant::now());
        renderer.draw_svg(
            svg::Svg::new(self.handle.clone())
                .color(Color { a: 1.0, ..ink })
                .opacity(ink.a)
                .rotation(turned * PI),
            layout.bounds(),
            *viewport,
        );
    }
}
