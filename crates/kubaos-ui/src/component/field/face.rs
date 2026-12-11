//! A field's box: its fill and the hairline inside its edge, which a shut select takes too.

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Rectangle;
use iced::Renderer;
use iced::advanced::Renderer as _;
use iced::advanced::renderer;

use crate::color;
use crate::elevation::Sunken;
use crate::look::Look;
use crate::look::radius;
use crate::tokens::Opacity;
use crate::tokens::Radius;

/// What a field's box is drawn with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Face {
    pub fill: Color,
    pub line: Color,
}

impl Face {
    /// One that can be used, its fill `up` of the way to its lit fill and its tone `invalid` of the
    /// way to the error's, which keeps its own fill: the error's line is what shows.
    pub(crate) fn usable(look: &Look, up: f32, invalid: f32) -> Face {
        Face {
            fill: rising(look, up * (1.0 - invalid)),
            line: color::mix(Sunken::INPUT.line(look), look.colors.error, invalid),
        }
    }

    /// A read-only one.
    pub(crate) fn locked(look: &Look, up: f32) -> Face {
        Face {
            fill: color::alpha(rising(look, up), Opacity::Locked.value()),
            line: Sunken::LOCKED.line(look),
        }
    }

    /// One that can't be used now: grey, its edge its fill's.
    pub(crate) fn disabled(look: &Look) -> Face {
        let grey = color::alpha(look.colors.on_surface, Opacity::DisabledContainer.value());
        Face { fill: grey, line: grey }
    }

    pub(crate) fn draw(self, renderer: &mut Renderer, look: &Look, bounds: Rectangle) {
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: color::over(self.line, self.fill),
                    width: look.hairline(),
                    radius: radius(Radius::Control).into(),
                },
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(self.fill),
        );
    }
}

fn rising(look: &Look, up: f32) -> Color {
    let c = &look.colors;
    color::mix(c.surface_container_high, c.surface_container_highest, up)
}
