//! KubaOS: fades. A run of layers drawn apart into a pixmap the frame's size, then laid over what
//! is under it at the strength a gradient gives each row or each column: a group of widgets at one
//! opacity, or a view whose edges fade to nothing.
use crate::core::{Rectangle, Transformation};

/// Which way a fade's stops lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Down,
    Across,
}

/// What a layer that opens a fade carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    /// Which way the stops lie.
    pub axis: Axis,
    /// Where each stop is along the frame, and its strength, in the order they come.
    pub stops: [(f32, f32); 4],
    /// The first layer past the fade.
    pub end: usize,
}

impl Fade {
    pub fn new(
        axis: Axis,
        stops: [(f32, f32); 4],
        transformation: Transformation,
        end: usize,
    ) -> Self {
        let translation = transformation.translation();
        let offset = match axis {
            Axis::Down => translation.y,
            Axis::Across => translation.x,
        };
        let scale = transformation.scale_factor();

        Self {
            axis,
            stops: stops.map(|(at, alpha)| (at * scale + offset, alpha)),
            end,
        }
    }

    /// Its strength `at` along the frame, in logical pixels.
    fn strength(&self, at: f32) -> f32 {
        let [first, .., last] = self.stops;

        if at <= first.0 {
            return first.1;
        }

        self.stops
            .windows(2)
            .find(|pair| at < pair[1].0)
            .map_or(last.1, |pair| {
                let ((from, start), (to, end)) = (pair[0], pair[1]);
                let along = (at - from) / (to - from).max(0.0001);

                start + (end - start) * along
            })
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

        let strength = |pixel: u32| {
            let strength = self.strength((pixel as f32 + 0.5) / scale_factor);

            (strength * 255.0 + 0.5) as u32
        };
        // The strength of each column, or the same for a whole row.
        let mut strengths: Vec<u32> = match self.axis {
            Axis::Down => vec![0; bounds.width as usize],
            Axis::Across => {
                (bounds.x..bounds.x + bounds.width).map(strength).collect()
            }
        };

        for row in bounds.y..bounds.y + bounds.height {
            if self.axis == Axis::Down {
                let strength = strength(row);

                if strength == 0 {
                    continue;
                }

                strengths.fill(strength);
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
