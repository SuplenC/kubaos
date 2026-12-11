//! KubaOS: fades. A run of layers drawn apart into a pixmap the frame's size, then laid over what
//! is under it at the strength a gradient gives each row or each column, or within a shape with rounded
//! corners: a group of widgets at one opacity, a view whose edges fade to nothing, or one cut to
//! its surface's corners.
use crate::core::{Point, Rectangle, Transformation};

/// Which way a fade's stops lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Down,
    Across,
}

/// How strong a fade is at each place on the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Strength {
    /// Along an axis: where each stop is, and its strength, in the order they come.
    Stops(Axis, [(f32, f32); 4]),
    /// Whole within a rectangle whose corners have this radius, and nothing past it.
    Rounded(Rectangle, f32),
}

impl Strength {
    fn moved(self, transformation: Transformation) -> Self {
        let translation = transformation.translation();
        let scale = transformation.scale_factor();

        match self {
            Self::Stops(axis, stops) => {
                let offset = match axis {
                    Axis::Down => translation.y,
                    Axis::Across => translation.x,
                };

                Self::Stops(
                    axis,
                    stops.map(|(at, alpha)| (at * scale + offset, alpha)),
                )
            }
            Self::Rounded(bounds, radius) => {
                Self::Rounded(bounds * transformation, radius * scale)
            }
        }
    }
}

/// What a layer that opens a fade carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    pub strength: Strength,
    /// The first layer past the fade.
    pub end: usize,
}

impl Fade {
    pub fn new(
        strength: Strength,
        transformation: Transformation,
        end: usize,
    ) -> Self {
        Self {
            strength: strength.moved(transformation),
            end,
        }
    }

    /// Lays `drawn` over `pixels`, within `bounds` in physical pixels.
    pub fn lay(
        &self,
        drawn: &tiny_skia::Pixmap,
        pixels: &mut tiny_skia::PixmapMut<'_>,
        bounds: Rectangle<u32>,
        scale_factor: f32,
    ) {
        let stride = pixels.width() as usize * 4;
        let columns = bounds.x as usize * 4
            ..(bounds.x + bounds.width) as usize * 4;

        let middle = |pixel: u32| (pixel as f32 + 0.5) / scale_factor;
        let of_255 = |strength: f32| (strength * 255.0 + 0.5) as u32;
        let across = bounds.x..bounds.x + bounds.width;
        // The strength of each column, or the same for a whole row.
        let mut strengths: Vec<u32> = match self.strength {
            Strength::Stops(Axis::Across, stops) => across
                .clone()
                .map(|column| of_255(between(stops, middle(column))))
                .collect(),
            _ => vec![0; bounds.width as usize],
        };

        for row in bounds.y..bounds.y + bounds.height {
            match self.strength {
                Strength::Stops(Axis::Across, _) => {}
                Strength::Stops(Axis::Down, stops) => {
                    let strength = of_255(between(stops, middle(row)));

                    if strength == 0 {
                        continue;
                    }

                    strengths.fill(strength);
                }
                Strength::Rounded(shape, radius) => {
                    let corner = radius + 1.0 / scale_factor;
                    let from_edge = (middle(row) - shape.y)
                        .min(shape.y + shape.height - middle(row));

                    if from_edge >= corner {
                        strengths.fill(255);
                    } else {
                        for (strength, column) in
                            strengths.iter_mut().zip(across.clone())
                        {
                            let at = Point::new(middle(column), middle(row));

                            *strength = of_255(inside(
                                at,
                                shape,
                                radius,
                                scale_factor,
                            ));
                        }
                    }
                }
            }

            let start = row as usize * stride;
            let over = &drawn.data()[start..start + stride][columns.clone()];
            let under =
                &mut pixels.data_mut()[start..start + stride][columns.clone()];

            for ((under, over), &strength) in under
                .chunks_exact_mut(4)
                .zip(over.chunks_exact(4))
                .zip(&strengths)
            {
                // Most of a fade's bounds is often clear: the room a shadow reaches into.
                if over[3] == 0 || strength == 0 {
                    continue;
                }

                let keep = 255 - scaled(u32::from(over[3]), strength);

                for (under, over) in under.iter_mut().zip(over) {
                    let sum = scaled(u32::from(*over), strength)
                        + scaled(u32::from(*under), keep);

                    *under = sum.min(255) as u8;
                }
            }
        }
    }
}

/// The strength `stops` give `at` along the frame, in logical pixels.
fn between(stops: [(f32, f32); 4], at: f32) -> f32 {
    let [first, .., last] = stops;

    if at <= first.0 {
        return first.1;
    }

    stops
        .windows(2)
        .find(|pair| at < pair[1].0)
        .map_or(last.1, |pair| {
            let ((from, start), (to, end)) = (pair[0], pair[1]);
            let along = (at - from) / (to - from).max(0.0001);

            start + (end - start) * along
        })
}

/// How much of the pixel whose middle is `at` is inside `shape` with its corners at `radius`, all
/// in logical pixels.
fn inside(at: Point, shape: Rectangle, radius: f32, scale_factor: f32) -> f32 {
    let center = shape.center();
    let past_x = (at.x - center.x).abs() - shape.width / 2.0 + radius;
    let past_y = (at.y - center.y).abs() - shape.height / 2.0 + radius;
    let away = past_x.max(0.0).hypot(past_y.max(0.0))
        + past_x.max(past_y).min(0.0)
        - radius;

    (0.5 - away * scale_factor).clamp(0.0, 1.0)
}

/// `value` times `by`, both of 255.
fn scaled(value: u32, by: u32) -> u32 {
    let product = value * by + 128;

    (product + (product >> 8)) >> 8
}

/// Makes every pixel of `pixmap` within `bounds` clear.
pub fn clear(pixmap: &mut tiny_skia::Pixmap, bounds: Rectangle<u32>) {
    let stride = pixmap.width() as usize * 4;
    let columns =
        bounds.x as usize * 4..(bounds.x + bounds.width) as usize * 4;

    for row in bounds.y..bounds.y + bounds.height {
        let start = row as usize * stride;
        pixmap.data_mut()[start..start + stride][columns.clone()].fill(0);
    }
}
