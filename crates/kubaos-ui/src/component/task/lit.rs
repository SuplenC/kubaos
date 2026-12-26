//! A task's card and its tick, each lighting as the task turns done.
//!
//! # Owns
//!
//! - [`lit`], the card round what a task holds, and [`tick`], its round tick.
//!
//! # Not here
//!
//! - What the card holds: [`super::Task`].

use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Padding;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Transformation;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;

use crate::color;
use crate::control::Fade;
use crate::focus;
use crate::look::Look;
use crate::look::outset;
use crate::look::radius;
use crate::motion::ease;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size as Sized;
use crate::tokens::Space;

/// How large the tick starts as it pops in, a share of its size.
const POP_FROM: f32 = 0.4;

/// `content` on a task's card, `done` or not; `on_press` is what a press sends.
pub(super) fn lit<'a, M: Clone + 'a>(
    look: &Look,
    done: bool,
    on_press: Option<M>,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    Element::new(Card {
        look: *look,
        done,
        on_press,
        content: content.into(),
    })
}

/// A task's tick round `mark`, its check, drawn while `done`.
pub(super) fn tick<'a, M: 'a>(look: &Look, done: bool, mark: Element<'a, M>) -> Element<'a, M> {
    Element::new(Tick {
        look: *look,
        done,
        mark,
    })
}

struct Card<'a, M> {
    look: Look,
    done: bool,
    on_press: Option<M>,
    content: Element<'a, M>,
}

/// How far a card is lit.
struct Lighting {
    done: bool,
    fade: Fade,
    /// Whether a press began on it: only a release that ends one there acts.
    pressed: bool,
}

/// Its padding: `space.s12` above and below, `space.s16` at its sides.
fn padding() -> Padding {
    Padding {
        top: f32::from(Space::S12.px()),
        right: f32::from(Space::S16.px()),
        bottom: f32::from(Space::S12.px()),
        left: f32::from(Space::S16.px()),
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Card<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Lighting>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Lighting {
            done: self.done,
            fade: Fade::new(f32::from(u8::from(self.done)), Duration::Medium, Instant::now()),
            pressed: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
        let state = tree.state.downcast_mut::<Lighting>();
        if state.done == self.done {
            return;
        }
        state.done = self.done;
        let to = f32::from(u8::from(self.done));
        let motion = self.look.motion;
        if motion.is_reduced() {
            state.fade = Fade::new(to, Duration::Medium, Instant::now());
        } else {
            state.fade.to(to, motion, Instant::now());
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    /// As wide as its room and `size.row_two_line` tall at the least, what it holds centred down
    /// what is left inside its padding.
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let pad = padding();
        let width = limits.max().width;
        let least = f32::from(Sized::RowTwoLine.px()) - pad.top - pad.bottom;
        let inner = layout::Limits::new(
            Size::new(width - pad.left - pad.right, least),
            Size::new(width - pad.left - pad.right, f32::INFINITY),
        );
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &inner)
            .move_to(Point::new(pad.left, pad.top));
        let height = content.size().height + pad.top + pad.bottom;
        layout::Node::with_children(Size::new(width, height), vec![content])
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
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        match event {
            Event::Window(iced::window::Event::RedrawRequested(now)) => {
                let state = tree.state.downcast_ref::<Lighting>();
                if state.fade.moving(self.look.motion, *now) {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if self.on_press.is_some() && cursor.is_over(layout.bounds()) && !shell.is_event_captured() =>
            {
                tree.state.downcast_mut::<Lighting>().pressed = true;
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let state = tree.state.downcast_mut::<Lighting>();
                let began = std::mem::take(&mut state.pressed);
                if began
                    && cursor.is_over(layout.bounds())
                    && let Some(message) = self.on_press.clone()
                {
                    shell.publish(message);
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.on_press.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    /// Its fill and hairline at rest; lit, the accent's tint over it, the tube inside its edge and
    /// the near glow outside it at night.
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
        let look = &self.look;
        let c = look.colors;
        let lit = tree
            .state
            .downcast_ref::<Lighting>()
            .fade
            .value(look.motion, Instant::now());
        let bounds = layout.bounds();
        let corner = radius(Radius::Content);
        if look.mode == Mode::Dark && lit > 0.0 {
            let near = |d| focus::fade(d, tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY);
            for (out, opacity) in focus::bands(look.scale, tokens::FOCUS_NEAR, near) {
                quad(
                    renderer,
                    bounds.expand(out),
                    Border {
                        color: color::alpha(c.primary, opacity * lit),
                        width: out,
                        radius: outset(Radius::Content, out).into(),
                    },
                    Color::TRANSPARENT,
                );
            }
        }
        let rest = color::alpha(c.surface_container, 1.0 - lit);
        quad(renderer, bounds, Border::default().rounded(corner), rest);
        let tint = color::alpha(c.primary, Opacity::Tint.value() * lit);
        let edge = Border {
            color: color::alpha(c.outline_variant, 1.0 - lit),
            width: look.hairline(),
            radius: corner.into(),
        };
        quad(renderer, bounds, edge, tint);
        if lit > 0.0 {
            let tube = Border {
                color: color::alpha(c.primary, lit),
                width: look.scale.stroke(tokens::FOCUS_TUBE),
                radius: corner.into(),
            };
            quad(renderer, bounds, tube, Color::TRANSPARENT);
        }
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
        }
    }
}

fn quad(renderer: &mut Renderer, bounds: Rectangle, border: Border, fill: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border,
            snap: true,
            ..renderer::Quad::default()
        },
        Background::Color(fill),
    );
}

struct Tick<'a, M> {
    look: Look,
    done: bool,
    mark: Element<'a, M>,
}

/// Whether a tick is done, and since when it pops in; `None` for one drawn done from the start.
struct Ticked {
    done: bool,
    since: Option<Instant>,
}

impl<M> Tick<'_, M> {
    /// How large the check stands at `now`: from [`POP_FROM`] to its size over `medium` on `pop`,
    /// past it and back.
    fn popped(&self, state: &Ticked, now: Instant) -> f32 {
        let Some(since) = state.since else {
            return 1.0;
        };
        let total = self.look.motion.duration(Duration::Medium).as_secs_f32();
        if total <= 0.0 {
            return 1.0;
        }
        let t = (now.saturating_duration_since(since).as_secs_f32() / total).min(1.0);
        POP_FROM + (1.0 - POP_FROM) * ease(Easing::Pop, t)
    }
}

impl<M> Widget<M, Theme, Renderer> for Tick<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Ticked>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Ticked {
            done: self.done,
            since: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.mark)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.mark));
        let state = tree.state.downcast_mut::<Ticked>();
        if state.done == self.done {
            return;
        }
        state.done = self.done;
        // Reduce motion shows it done at once.
        state.since = (self.done && !self.look.motion.is_reduced()).then(Instant::now);
    }

    fn size(&self) -> Size<Length> {
        let side = f32::from(Sized::Check.px());
        Size::new(Length::Fixed(side), Length::Fixed(side))
    }

    /// `size.check` square, its check centred in it on a whole device pixel.
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        let side = f32::from(Sized::Check.px());
        let mark = self.mark.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(side, side)),
        );
        let spare = side - mark.size().width;
        let at = self.look.scale.snap(spare / 2.0);
        layout::Node::with_children(Size::new(side, side), vec![mark.move_to(Point::new(at, at))])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(mark) = layout.children().next() {
            self.mark
                .as_widget_mut()
                .operate(&mut tree.children[0], mark, renderer, operation);
        }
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
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_ref::<Ticked>();
            if state
                .since
                .is_some_and(|since| now.saturating_duration_since(since) < self.look.motion.duration(Duration::Medium))
            {
                shell.request_redraw();
            }
        }
    }

    /// To do, an empty ring `stroke.thin` thick in `outline`; done, a disc in `primary_fill` with
    /// its check, popping in.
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
        let look = &self.look;
        let c = look.colors;
        let bounds = layout.bounds();
        let round = radius(Radius::Full);
        if !self.done {
            let ring = Border {
                color: c.outline,
                width: look.scale.thin(),
                radius: round.into(),
            };
            quad(renderer, bounds, ring, Color::TRANSPARENT);
            return;
        }
        let state = tree.state.downcast_ref::<Ticked>();
        let popped = self.popped(state, Instant::now());
        let fill = color::recipe(&c, look.mode, &tokens::PRIMARY_FILL);
        let drawn = |renderer: &mut Renderer| {
            quad(renderer, bounds, Border::default().rounded(round), fill);
            if let Some(mark) = layout.children().next() {
                self.mark
                    .as_widget()
                    .draw(&tree.children[0], renderer, theme, style, mark, cursor, viewport);
            }
        };
        if (popped - 1.0).abs() > f32::EPSILON {
            let centre = bounds.center() - Point::ORIGIN;
            renderer.with_transformation(about(centre, popped), drawn);
        } else {
            drawn(renderer);
        }
    }
}

/// Everything drawn `scale` as large about `centre`.
fn about(centre: Vector, scale: f32) -> Transformation {
    Transformation::translate(centre.x, centre.y)
        * Transformation::scale(scale)
        * Transformation::translate(-centre.x, -centre.y)
}
