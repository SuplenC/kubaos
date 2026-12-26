//! The keys a surface asks to be pressed now, drawn large and lit.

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
use iced::Size as IcedSize;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;

use super::keys;
use crate::color;
use crate::focus::rings_at;
use crate::layout::row;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Tween;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::snap::snapped;
use crate::text::text;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// The keys of `combination` to press now, large: each key 48 tall and never narrower, its name in
/// `button_large`, 20 either side, on the high container at the control radius in the primary's
/// tube, glowing at night as a lit control does; a `+` in `subheading` between each two, 12 apart.
/// It takes no focus. [`KeyPrompt::pressed`] says while its keys are down.
pub fn key_prompt(combination: &str) -> KeyPrompt<'_> {
    KeyPrompt {
        combination,
        pressed: false,
    }
}

/// A prompt's keys, built by [`key_prompt`] and drawn by [`KeyPrompt::view`].
#[derive(Debug, Clone, Copy)]
pub struct KeyPrompt<'a> {
    combination: &'a str,
    pressed: bool,
}

impl<'a> KeyPrompt<'a> {
    /// Whether its keys are down (or the prompt is clicked, where a click does what the keys do):
    /// each key's fill lifts to the highest container and its glow swells to
    /// `focus.pressed_glow` times its own over `micro`, then settles over `short` once let go.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        KeyPrompt { pressed, ..self }
    }

    #[must_use]
    pub fn view<M: 'a>(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let mut line = row(look, Space::S12).center();
        for (at, key) in keys(self.combination).into_iter().enumerate() {
            if at > 0 {
                line = line.push(text("+", Type::Subheading, c.on_surface_variant));
            }
            line = line.push(Element::new(Cap {
                label: text(key, Type::ButtonLarge, c.on_surface),
                pressed: self.pressed,
                look: *look,
            }));
        }
        probe::component("KeyPrompt", ["", "", ""], Fixed::HEIGHT, line)
    }
}

/// One key of a prompt around its name.
struct Cap<'a, M> {
    label: Element<'a, M>,
    pressed: bool,
    look: Look,
}

/// How far a key is down, 0 to 1: down over `micro`, up over `short`.
struct Press(Tween);

impl Press {
    fn new(pressed: bool) -> Press {
        Press(Tween::new(
            f32::from(u8::from(pressed)),
            Duration::Micro,
            Easing::Standard,
        ))
    }

    fn to(&mut self, pressed: bool, now: Instant) {
        let to = f32::from(u8::from(pressed));
        if (to - self.0.target()).abs() <= f32::EPSILON {
            return;
        }
        let over = if pressed { Duration::Micro } else { Duration::Short };
        let mut moving = Tween::new(self.0.value(now), over, Easing::Standard);
        moving.to(to, now);
        self.0 = moving;
    }
}

impl<M> Widget<M, Theme, Renderer> for Cap<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Press>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Press::new(self.pressed))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.label)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<Press>().to(self.pressed, Instant::now());
        tree.diff_children(std::slice::from_ref(&self.label));
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        let scale = self.look.scale;
        let side = f32::from(Size::ControlLg.px());
        // A key's name is one word that never wraps: it takes the width it needs.
        let unbounded = layout::Limits::new(IcedSize::ZERO, IcedSize::INFINITE);
        let node = snapped(
            scale,
            &self
                .label
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &unbounded),
        );
        let inner = node.size();
        let padded = inner.width + 2.0 * f32::from(Space::S20.px());
        let width = padded.max(side);
        let at = Point::new(scale.centre(width - inner.width), scale.centre(side - inner.height));
        layout::Node::with_children(IcedSize::new(width, side), vec![node.move_to(at)])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.container(None, layout.bounds());
        let Some(label) = layout.children().next() else {
            return;
        };
        let widget = &mut self.label;
        operation.traverse(&mut |operation| {
            widget
                .as_widget_mut()
                .operate(&mut tree.children[0], label, renderer, operation);
        });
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
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && tree.state.downcast_ref::<Press>().0.moving(*now)
        {
            shell.request_redraw();
        }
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
        use iced::advanced::Renderer as _;

        let look = &self.look;
        let c = look.colors;
        let bounds = layout.bounds();
        let corner = radius(Radius::Control);
        let press = tree.state.downcast_ref::<Press>().0.value(Instant::now());
        glow(renderer, look.scale, bounds, c.primary, look.signs(), press);
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: c.primary,
                    width: look.scale.stroke(tokens::FOCUS_TUBE),
                    radius: corner.into(),
                },
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(color::mix(c.surface_container_high, c.surface_container_highest, press)),
        );
        if let Some(label) = layout.children().next() {
            self.label
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, label, cursor, viewport);
        }
    }
}

/// The focus family's near and far glow round a key, as a lit control's, swelling to
/// `focus.pressed_glow` times its own as `press` goes to 1; at `signs` of its strength, so not by
/// day.
fn glow(renderer: &mut Renderer, scale: Scale, bounds: Rectangle, tone: Color, signs: f32, press: f32) {
    use iced::advanced::Renderer as _;

    if signs <= 0.0 {
        return;
    }
    let corner = Radius::Control.corner();
    let gain = 1.0 + (tokens::FOCUS_PRESSED_GLOW - 1.0) * press;
    for (out, opacity) in rings_at(scale, gain) {
        renderer.fill_quad(
            renderer::Quad {
                bounds: bounds.expand(out),
                border: Border {
                    color: color::alpha(tone, opacity * signs),
                    width: out,
                    radius: crate::look::outset(corner, out).into(),
                },
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(Color::TRANSPARENT),
        );
    }
}
