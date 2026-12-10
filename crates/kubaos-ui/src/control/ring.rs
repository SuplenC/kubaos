//! A held control's ring: the Spinner's unlit ring and lit arc round a circle, the arc running
//! clockwise from the top as the hold fills (`docs/design/components/icon-button.md`).

use std::f32::consts::FRAC_PI_2;
use std::f32::consts::TAU;

use iced::Color;
use iced::Point;
use iced::Radians;
use iced::Rectangle;
use iced::Renderer;
use iced::Vector;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::Renderer as _;
use iced::widget::canvas;
use iced::widget::canvas::Path;
use iced::widget::canvas::Stroke;

use crate::color;
use crate::focus::ContentGlow;
use crate::focus::content_rings;
use crate::scale::Scale;
use crate::tokens::Opacity;

/// How a held icon button shows its hold: a ring in `ink` round its circle, in place of its lit
/// tube, glowing as lit content does `glow` of the way (1 at night, none by day).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoldRing {
    pub ink: Color,
    pub glow: f32,
}

/// Draws `ring` round the circle in `bounds`, `held` of the way round: the unlit ring at
/// `opacity.spinner_track` and the lit arc from the top, both `scale`'s thin stroke inside the
/// circle's edge, the arc's ends round.
pub(super) fn draw(renderer: &mut Renderer, bounds: Rectangle, ring: HoldRing, held: f32, scale: Scale) {
    let width = scale.thin();
    let size = bounds.size();
    let centre = Point::new(size.width / 2.0, size.height / 2.0);
    let radius = size.width.min(size.height) / 2.0 - width / 2.0;
    let arc = Path::new(|b| {
        b.arc(canvas::path::Arc {
            center: centre,
            radius,
            start_angle: Radians(-FRAC_PI_2),
            end_angle: Radians(-FRAC_PI_2 + TAU * held),
        });
    });
    let mut frame = canvas::Frame::new(renderer, size);
    frame.stroke(
        &Path::circle(centre, radius),
        Stroke::default()
            .with_width(width)
            .with_color(color::alpha(ring.ink, Opacity::SpinnerTrack.value())),
    );
    if ring.glow > 0.0 {
        // The glow is the arc widened a device pixel more each band; one band stands for the three
        // copies `content_rings` lays beside a straight stroke.
        for (out, opacity) in content_rings(scale, ContentGlow::Content).into_iter().rev() {
            let covered = 1.0 - (1.0 - opacity).powi(3);
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_width(width + 2.0 * out)
                    .with_color(color::alpha(ring.ink, covered * ring.glow))
                    .with_line_cap(canvas::LineCap::Round),
            );
        }
    }
    frame.stroke(
        &arc,
        Stroke::default()
            .with_width(width)
            .with_color(ring.ink)
            .with_line_cap(canvas::LineCap::Round),
    );
    renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
        renderer.draw_geometry(frame.into_geometry());
    });
}
