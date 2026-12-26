//! One step of a stepper: its bead holding its number, then its label, fading to each new look.
//!
//! # Owns
//!
//! - [`bead`], the widget, and [`Place`], where its step stands.
//!
//! # Not here
//!
//! - The line of them: [`super::Stepper`].

use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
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
use crate::component::icon_tile::initial::painted_inked;
use crate::control::Fade;
use crate::focus;
use crate::look::Look;
use crate::look::outset;
use crate::motion::Motion;
use crate::scale::Scale;
use crate::snap::snapped;
use crate::text::inked_line;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Mode;
use crate::tokens::Radius;
use crate::tokens::Space;
use crate::tokens::Type;

/// Where a step stands against the one the page is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Todo,
    Current,
    Done,
}

impl Place {
    /// Where the step at `index` stands while the page is on `current`.
    pub(super) fn of(index: usize, current: usize) -> Place {
        match index.cmp(&current) {
            std::cmp::Ordering::Less => Place::Done,
            std::cmp::Ordering::Equal => Place::Current,
            std::cmp::Ordering::Greater => Place::Todo,
        }
    }
}

/// A step's colours in one place: its ring, its bead's fill, its number, its label, and how much
/// of its near glow shows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Colours {
    ring: Color,
    fill: Color,
    number: Color,
    label: Color,
    glow: f32,
}

impl Colours {
    fn of(look: &Look, place: Place) -> Colours {
        let c = look.colors;
        let recipe = |r: &tokens::Recipe| color::recipe(&c, look.mode, r);
        // The current bead glows near at night, as the rail's lit symbols do; never by day.
        let night = if look.mode == Mode::Dark { 1.0 } else { 0.0 };
        // Unfilled is the done fill with no alpha, so the fill fades in its own hue, not through
        // black.
        let unfilled = color::alpha(recipe(&tokens::PRIMARY_FILL), 0.0);
        match place {
            Place::Todo => Colours {
                ring: c.outline,
                fill: unfilled,
                number: c.on_surface_variant,
                label: c.on_surface_variant,
                glow: 0.0,
            },
            Place::Current => Colours {
                ring: c.primary,
                fill: unfilled,
                number: c.primary,
                label: recipe(&tokens::PRIMARY_LIT),
                glow: night,
            },
            Place::Done => {
                let fill = recipe(&tokens::PRIMARY_FILL);
                Colours {
                    ring: fill,
                    fill,
                    number: recipe(&tokens::ON_PRIMARY_FILL),
                    label: c.on_surface,
                    glow: 0.0,
                }
            }
        }
    }

    /// `self` `t` of the way to `to`.
    fn toward(self, to: Colours, t: f32) -> Colours {
        Colours {
            ring: color::mix(self.ring, to.ring, t),
            fill: color::mix(self.fill, to.fill, t),
            number: color::mix(self.number, to.number, t),
            label: color::mix(self.label, to.label, t),
            glow: self.glow + (to.glow - self.glow) * t,
        }
    }
}

/// The step at `number` (from 1) reading `label`, standing at `place`; `on_back` is what a press
/// sends, a done step's only.
pub(super) fn bead<'a, M: Clone + 'a>(
    look: &Look,
    number: usize,
    label: String,
    place: Place,
    on_back: Option<M>,
) -> Element<'a, M> {
    Element::new(Bead {
        look: *look,
        number: painted_inked(number.to_string(), Type::Label, look.scale),
        label: inked_line(label, Type::Label),
        place,
        on_back,
    })
}

struct Bead<'a, M> {
    look: Look,
    number: Element<'a, M>,
    label: Element<'a, M>,
    place: Place,
    on_back: Option<M>,
}

/// The look a step fades from and to, and how far along it is.
struct State {
    from: Colours,
    to: Colours,
    place: Place,
    fade: Fade,
    /// Whether a press began on it: only a release that ends one there goes back.
    pressed: bool,
}

impl State {
    fn shown(&self, motion: Motion, now: Instant) -> Colours {
        self.from.toward(self.to, self.fade.value(motion, now))
    }
}

/// The bead's side: `type.body`'s symbol.
fn side() -> f32 {
    f32::from(Type::Body.icon().px())
}

impl<M: Clone> Widget<M, Theme, Renderer> for Bead<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let colours = Colours::of(&self.look, self.place);
        tree::State::new(State {
            from: colours,
            to: colours,
            place: self.place,
            fade: Fade::new(1.0, Duration::Short, Instant::now()),
            pressed: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.number), Tree::new(&self.label)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.number, &self.label].map(Element::as_widget));
        let state = tree.state.downcast_mut::<State>();
        let to = Colours::of(&self.look, self.place);
        if state.place == self.place && state.to == to {
            return;
        }
        let now = Instant::now();
        let motion = self.look.motion;
        // A change of mode or theme recolours at once; only a step moving fades.
        state.from = if state.place == self.place {
            to
        } else {
            state.shown(motion, now)
        };
        state.to = to;
        state.place = self.place;
        // Reduce motion changes it at once.
        state.fade = Fade::new(if motion.is_reduced() { 1.0 } else { 0.0 }, Duration::Short, now);
        state.fade.to(1.0, motion, now);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    /// The bead, then the label `space.s8` after it, both centred down the step on whole device
    /// pixels.
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let scale = self.look.scale;
        let side = side();
        let after = side + f32::from(Space::S8.px());
        let room = (limits.max().width - after).max(0.0);
        // Its box ends on a whole device pixel, as every text's does, though its words end between.
        let label = snapped(
            scale,
            &self.label.as_widget_mut().layout(
                &mut tree.children[1],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(room, limits.max().height)),
            ),
        );
        let height = side.max(label.size().height);
        let disc = layout::Node::new(Size::new(side, side));
        let number = self.number.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(side, side)),
        );
        let disc = layout::Node::with_children(disc.size(), vec![number])
            .move_to(Point::new(0.0, scale.centre(height - side)));
        let label_height = label.size().height;
        let label = label.move_to(Point::new(after, scale.centre(height - label_height)));
        let width = after + label.size().width;
        layout::Node::with_children(Size::new(width, height), vec![disc, label])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let mut parts = layout.children();
        let (Some(_), Some(label)) = (parts.next(), parts.next()) else {
            return;
        };
        self.label
            .as_widget_mut()
            .operate(&mut tree.children[1], label, renderer, operation);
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
                let state = tree.state.downcast_ref::<State>();
                if state.fade.moving(self.look.motion, *now) {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if self.on_back.is_some() && cursor.is_over(layout.bounds()) && !shell.is_event_captured() =>
            {
                tree.state.downcast_mut::<State>().pressed = true;
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let began = std::mem::take(&mut tree.state.downcast_mut::<State>().pressed);
                if began
                    && cursor.is_over(layout.bounds())
                    && let Some(back) = self.on_back.clone()
                {
                    shell.publish(back);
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
        if self.on_back.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut parts = layout.children();
        let (Some(disc), Some(label)) = (parts.next(), parts.next()) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let shown = state.shown(self.look.motion, Instant::now());
        let bounds = disc.bounds();
        glow(renderer, self.look.scale, bounds, self.look.colors.primary, shown.glow);
        let ring = self.look.scale.thin().max(self.look.hairline());
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: shown.ring,
                    width: ring,
                    radius: crate::look::radius(Radius::Full).into(),
                },
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(shown.fill),
        );
        if let Some(number) = disc.children().next() {
            let style = renderer::Style {
                text_color: shown.number,
            };
            self.number
                .as_widget()
                .draw(&tree.children[0], renderer, theme, &style, number, cursor, viewport);
        }
        let style = renderer::Style {
            text_color: shown.label,
        };
        self.label
            .as_widget()
            .draw(&tree.children[1], renderer, theme, &style, label, cursor, viewport);
    }
}

/// The current bead's near glow round `bounds` in `colour`, `shown` of the way on.
fn glow(renderer: &mut Renderer, scale: Scale, bounds: Rectangle, colour: Color, shown: f32) {
    if shown <= 0.0 {
        return;
    }
    let near = |d| focus::fade(d, tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY);
    for (out, opacity) in focus::bands(scale, tokens::FOCUS_NEAR, near) {
        renderer.fill_quad(
            renderer::Quad {
                bounds: bounds.expand(out),
                border: Border {
                    color: color::alpha(colour, opacity * shown),
                    width: out,
                    radius: outset(Radius::Full, out).into(),
                },
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(Color::TRANSPARENT),
        );
    }
}
