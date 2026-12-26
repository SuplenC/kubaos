//! The on/off switch: a track with a knob that grows as it crosses.
//!
//! Its states are the state model's ([`crate::control`]). Off, nothing is filled with the accent:
//! the track is the highest container with an `outline` hairline and knob, and its line is the
//! tube. On, the track is filled with the accent, unlit at night, its knob the fill's label, and
//! its line is the core inside the fill's edge.
//!
//! # Owns
//!
//! - [`switch`], built up with [`Switch`], and how it draws its track and knob.
//!
//! # Not here
//!
//! - How a control rests, lights and presses: [`crate::control`]. The line and the glow:
//!   [`crate::focus`].

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Rectangle;
use iced::Renderer;
use iced::advanced::Renderer as _;
use iced::advanced::renderer;
use iced::widget;

use crate::color;
use crate::component::button::Preview;
use crate::control::Face;
use crate::control::Ink;
use crate::control::Moment;
use crate::control::control;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::tokens;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;

/// A switch, built up then drawn with [`Switch::view`].
#[derive(Debug)]
pub struct Switch<M> {
    on: bool,
    progress: Option<f32>,
    on_toggle: Option<M>,
    focused: bool,
    pressed: bool,
    preview: Option<Preview>,
}

/// A switch, `on` or off, disabled until it gets [`Switch::on_toggle`].
#[must_use]
pub fn switch<M>(on: bool) -> Switch<M> {
    Switch {
        on,
        progress: None,
        on_toggle: None,
        focused: false,
        pressed: false,
        preview: None,
    }
}

impl<'a, M: Clone + 'a> Switch<M> {
    /// How far it has gone toward its side while it moves, 0 to 1: the knob crosses and grows and
    /// the colours fade with it, as the app plays it. Without one it plays the move itself, over
    /// `short`.
    #[must_use]
    pub fn progress(self, progress: f32) -> Self {
        Switch {
            progress: Some(progress.clamp(0.0, 1.0)),
            ..self
        }
    }

    /// What Space, Enter or a click on it sends.
    #[must_use]
    pub fn on_toggle(self, message: M) -> Self {
        self.on_toggle_maybe(Some(message))
    }

    /// [`Switch::on_toggle`] when there is a message; disabled otherwise.
    #[must_use]
    pub fn on_toggle_maybe(self, message: Option<M>) -> Self {
        Switch {
            on_toggle: message,
            ..self
        }
    }

    /// Whether the keyboard is on it.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Switch { focused, ..self }
    }

    /// Whether Space or Enter holds it down while it is focused: its glow swells.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Switch { pressed, ..self }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Switch {
            preview: Some(preview),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let enabled = self.on_toggle.is_some();
        let t = self
            .progress
            .map(|progress| if self.on { progress } else { 1.0 - progress });
        let lit = self.focused && enabled;
        let space = widget::Space::new()
            .width(f32::from(Size::SwitchWidth.px()))
            .height(f32::from(Size::SwitchHeight.px()));
        let pressable = control(look, space, Radius::Full, Ink::steady(look.colors.outline))
            .face(Track::new(look, t))
            .checked(self.on)
            .focused(lit)
            .key_pressed(self.pressed && lit)
            .on_press_maybe(self.on_toggle)
            .pin(self.preview.map(Preview::pin));
        // On, the track is filled with the accent, so its line is the core inside the fill's edge.
        let filled = self.on && enabled;
        let recipe = |r: &tokens::Recipe| color::recipe(&look.colors, look.mode, r);
        let view: Element<'a, M> = focus_ring(look, pressable, Radius::Full, lit, Tone::Accent)
            .filled(filled)
            .line(recipe(&tokens::PRIMARY_FILL_LINE), recipe(&tokens::PRIMARY_FILL_GLASS))
            .hot()
            .pressed(self.pressed && lit)
            .into();
        probe::component("Switch", ["", "", ""], Fixed::BOTH, view)
    }
}

/// The switch's track and knob, `t` of the way on, or as far as the control has turned on where
/// the app plays no move.
struct Track {
    t: Option<f32>,
    look: Look,
}

impl Track {
    fn new(look: &Look, t: Option<f32>) -> Track {
        Track { t, look: *look }
    }
}

impl Face for Track {
    fn draw(&self, renderer: &mut Renderer, bounds: Rectangle, moment: Moment) {
        let c = &self.look.colors;
        let recipe = |r: &tokens::Recipe| color::recipe(c, self.look.mode, r);
        let t = self.t.unwrap_or(moment.checked);
        let full = Border::default().rounded(bounds.height / 2.0);
        let mut quad = |bounds: Rectangle, border: Border, colour: Color, snap: bool| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border,
                    snap,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        };
        let knob = if moment.enabled {
            let on_fill = color::mix(
                recipe(&tokens::PRIMARY_FILL),
                recipe(&tokens::PRIMARY_FILL_PRESSED),
                moment.rise,
            );
            quad(bounds, full, color::mix(c.surface_container_highest, on_fill, t), true);
            // Off, the track is already the top of the container ladder: the state layer lies on it.
            let layer = color::alpha(c.on_surface, Opacity::Press.value() * moment.rise * (1.0 - t));
            quad(bounds, full, layer, true);
            let edge = Border {
                color: color::alpha(c.outline, 1.0 - t),
                width: self.look.hairline(),
                radius: (bounds.height / 2.0).into(),
            };
            quad(bounds, edge, Color::TRANSPARENT, true);
            let off = color::mix(c.outline, c.on_surface_variant, moment.on());
            let on = color::mix(
                recipe(&tokens::ON_PRIMARY_FILL),
                recipe(&tokens::ON_PRIMARY_FILL_LIT),
                moment.on(),
            );
            color::mix(off, on, t)
        } else {
            quad(
                bounds,
                full,
                color::alpha(c.on_surface, Opacity::DisabledContainer.value()),
                true,
            );
            color::alpha(c.on_surface, Opacity::DisabledContent.value())
        };
        let (off_px, on_px) = (f32::from(Size::SwitchKnobOff.px()), f32::from(Size::SwitchKnobOn.px()));
        let diameter = off_px + (on_px - off_px) * t;
        let (width, height) = (bounds.width, bounds.height);
        let centre_x = bounds.x + height / 2.0 + (width - height) * t;
        let at = Rectangle {
            x: centre_x - diameter / 2.0,
            y: bounds.y + (height - diameter) / 2.0,
            width: diameter,
            height: diameter,
        };
        quad(at, Border::default().rounded(diameter / 2.0), knob, false);
    }
}
