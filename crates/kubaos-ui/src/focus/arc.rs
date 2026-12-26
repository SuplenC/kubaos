//! The glow round a lit arc: a spinner's, a timer's.
//!
//! # Owns
//!
//! - [`ArcGlow`]: its bands, how far it reaches and how it is drawn.
//!
//! # Not here
//!
//! - The glow round a straight line: [`super::line_glow`], whose fall this follows.

use std::f32::consts::TAU;

use iced::Color;
use iced::Point;
use iced::Radians;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::widget::canvas;
use iced::widget::canvas::Path;
use iced::widget::canvas::Stroke;

use super::BLUR_REACH;
use crate::color;
use crate::scale::Scale;
use crate::tokens;

/// Lit content's glow round an arc's stroke: the stroke blurred by its spread, so it is as faint
/// as the stroke is thin beside it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ArcGlow {
    /// The stroke's width.
    width: f32,
    /// Strokes laid over one another, each a step wider than the last: how far past the stroke each
    /// reaches either side, and its opacity.
    bands: Vec<(f32, f32)>,
}

/// An arc round `centre`, its angles in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Arc {
    pub centre: Point,
    pub radius: f32,
    pub start: f32,
    pub sweep: f32,
}

impl Arc {
    pub(crate) fn path(self) -> Path {
        Path::new(|path| {
            path.arc(canvas::path::Arc {
                center: self.centre,
                radius: self.radius,
                start_angle: Radians(self.start),
                end_angle: Radians(self.start + self.sweep),
            });
        })
    }

    /// Less `by` along it at either end, but never more than half the gap it leaves in its circle,
    /// where the glows of its two ends meet; none where that is all of it.
    fn shorter(self, by: f32) -> Option<Arc> {
        let gap = (TAU - self.sweep).max(0.0) / 2.0;
        let by = (by / self.radius).min(gap);
        let sweep = self.sweep - 2.0 * by;
        (sweep > 0.0).then_some(Arc {
            start: self.start + by,
            sweep,
            ..self
        })
    }
}

impl ArcGlow {
    /// The glow round a stroke `width` wide at `scale`.
    pub(crate) fn new(scale: Scale, width: f32) -> ArcGlow {
        let spread = f32::from(tokens::FOCUS_CONTENT_NEAR);
        let peak = tokens::FOCUS_CONTENT_GLOW * width / (spread * TAU.sqrt());
        // A logical pixel a band: in finer ones each would be under a step of a colour, and as many
        // layers would round to another tint.
        let step = scale.snap(1.0);
        let reach = f32::from(BLUR_REACH * tokens::FOCUS_CONTENT_NEAR);
        let count = (reach / step).ceil() as u16;
        let at = |band: u16| {
            if band >= count {
                return 0.0;
            }
            let d = step * (f32::from(band) + 0.5) + width / 2.0;
            peak * (-d * d / (2.0 * spread * spread)).exp()
        };
        let bands = (0..count)
            .map(|band| {
                // Every band past this one covers it too, so it adds what they leave of its glow.
                let opacity = 1.0 - (1.0 - at(band)) / (1.0 - at(band + 1));
                (step * f32::from(band + 1), opacity)
            })
            .collect();
        ArcGlow { width, bands }
    }

    /// A frame for a drawing `size` large whose arc glows past its edge.
    pub(crate) fn frame(renderer: &Renderer, size: Size) -> canvas::Frame {
        let reach = f32::from(BLUR_REACH * tokens::FOCUS_CONTENT_NEAR);
        canvas::Frame::with_bounds(renderer, Rectangle::with_size(size).expand(reach))
    }

    /// Draws it round `arc` in `colour`, under the arc itself.
    pub(crate) fn draw(&self, frame: &mut canvas::Frame, arc: Arc, colour: Color) {
        for &(reach, opacity) in &self.bands {
            // A line's glow is only half as bright at its ends as along it, so a band ends the
            // spread short of its reach there.
            let Some(arc) = arc.shorter(f32::from(tokens::FOCUS_CONTENT_NEAR)) else {
                continue;
            };
            frame.stroke(
                &arc.path(),
                Stroke::default()
                    .with_width(self.width + 2.0 * reach)
                    .with_color(color::alpha(colour, opacity))
                    .with_line_cap(canvas::LineCap::Round),
            );
        }
    }
}

#[cfg(test)]
mod tests;
