//! The picture a [`super::Backdrop`] shows: the stretch of a picture under the glass, blurred and
//! saturated as the mockups' `backdrop-filter: blur() saturate()` draws it.
//!
//! A Gaussian blur of `size.glass_blur` keeps nothing finer than a tenth of it, so the stretch is
//! first averaged down to a grid a third of the blur apart, blurred there, and drawn back up with
//! linear filtering. The averaging and the filtering spread it too, so the grid's blur is what is
//! left of the whole once theirs is taken off. The browser blurs in the picture's own sRGB values,
//! the edges mirrored, and so does this.

use iced::Color;
use iced::Rectangle;

use super::Pixels;
use crate::tokens::ScaleFactor;
use crate::tokens::Size;

/// How many grid steps a blur's standard deviation spans.
const STEPS_PER_BLUR: f32 = 3.0;

/// A small picture, four bytes a pixel.
#[derive(Debug)]
pub(super) struct Blurred {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The stretch of `picture` under `through`, the picture covering `covers`, blurred and saturated,
/// as a grid to be drawn stretched over `through`; seen under `dim`, a colour laid over the whole
/// picture first (a dialog's scrim), where there is one.
pub(super) fn through(picture: Pixels<'_>, covers: Rectangle, through: Rectangle, dim: Option<Color>) -> Blurred {
    let sigma = f32::from(Size::GlassBlur.px());
    let columns = cells(through.width, sigma);
    let rows = cells(through.height, sigma);
    let mut grid = averaged(picture, covers, through, columns, rows);
    let step_x = through.width / columns as f32;
    let step_y = through.height / rows as f32;
    blur_rows(&mut grid, columns, rows, left_over(sigma, step_x));
    blur_columns(&mut grid, columns, rows, left_over(sigma, step_y));
    // One colour laid evenly over a picture and then blurred is the blurred picture under it, the
    // blur being a weighted mean, so it is laid over the small grid rather than the whole picture.
    if let Some(dim) = dim {
        for pixel in grid.chunks_exact_mut(4) {
            for (channel, over) in pixel.iter_mut().zip([dim.r, dim.g, dim.b]) {
                *channel = *channel * (1.0 - dim.a) + over * 255.0 * dim.a;
            }
        }
    }
    let rgba = grid
        .chunks_exact(4)
        .flat_map(|pixel| {
            let [r, g, b] = saturated([pixel[0], pixel[1], pixel[2]], ScaleFactor::GlassSaturate.value());
            [r, g, b, pixel[3]].map(byte)
        })
        .collect();
    Blurred {
        width: u32::try_from(columns).unwrap_or(u32::MAX),
        height: u32::try_from(rows).unwrap_or(u32::MAX),
        rgba,
    }
}

/// How many grid cells cover `length` logical pixels, a third of a blur of `sigma` apart.
fn cells(length: f32, sigma: f32) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "A positive count of a few hundred cells at most."
    )]
    let count = (length * STEPS_PER_BLUR / sigma).ceil().max(1.0) as usize;
    count
}

/// The blur left to do on a grid `step` apart, in steps, once the averaging over a cell (a box
/// `step` wide, variance step² / 12) and the linear filtering drawing it back (a triangle, step² /
/// 6) have spread it.
fn left_over(sigma: f32, step: f32) -> f32 {
    (sigma * sigma - step * step / 4.0).max(0.0).sqrt() / step
}

/// The average of `picture`'s pixels under each of `columns` by `rows` cells over `through`, the
/// picture covering `covers`, as red, green, blue and alpha from 0 to 255.
fn averaged(picture: Pixels<'_>, covers: Rectangle, through: Rectangle, columns: usize, rows: usize) -> Vec<f32> {
    let (width, height) = (picture.width as f32, picture.height as f32);
    let zoom = (covers.width / width).max(covers.height / height);
    let left = covers.x + (covers.width - width * zoom) / 2.0;
    let top = covers.y + (covers.height - height * zoom) / 2.0;
    let step_x = through.width / columns as f32;
    let step_y = through.height / rows as f32;
    // The picture's pixels whose centres lie in a cell's span from `start` logical pixels, `step`
    // long, along an axis the picture starts at `origin` on and runs `size` pixels of.
    let span = |start: f32, step: f32, origin: f32, size: u32| {
        let first = ((start - origin) / zoom - 0.5).ceil();
        let last = ((start + step - origin) / zoom - 0.5).ceil() - 1.0;
        let clamp = |at: f32| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Clamped to the picture's own pixels first."
            )]
            let index = at.clamp(0.0, (size - 1) as f32) as u32;
            index
        };
        let first = clamp(first);
        first..=clamp(last).max(first)
    };
    let mut grid = vec![0.0; columns * rows * 4];
    for row in 0..rows {
        let ys = span(through.y + row as f32 * step_y, step_y, top, picture.height);
        for column in 0..columns {
            let xs = span(through.x + column as f32 * step_x, step_x, left, picture.width);
            let mut sum = [0.0_f32; 4];
            let mut count = 0.0;
            for y in ys.clone() {
                for x in xs.clone() {
                    let at = ((y * picture.width + x) * 4) as usize;
                    for (channel, total) in sum.iter_mut().enumerate() {
                        *total += f32::from(picture.rgba.get(at + channel).copied().unwrap_or(u8::MAX));
                    }
                    count += 1.0;
                }
            }
            let cell = (row * columns + column) * 4;
            for (channel, total) in sum.into_iter().enumerate() {
                grid[cell + channel] = total / count;
            }
        }
    }
    grid
}

/// The weights of a Gaussian of `sigma` steps, from its centre out.
fn kernel(sigma: f32) -> Vec<f32> {
    if sigma <= f32::EPSILON {
        return vec![1.0];
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Three deviations of a few steps."
    )]
    let reach = (sigma * 3.0).ceil() as usize;
    let weights: Vec<f32> = (0..=reach)
        .map(|at| (-(at as f32).powi(2) / (2.0 * sigma * sigma)).exp())
        .collect();
    let total = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
    weights.into_iter().map(|weight| weight / total).collect()
}

/// `at` steps from the start of a line `length` long, mirrored back in at its ends, the edge
/// pixel repeated: the browser's edge for a backdrop's blur.
fn mirrored(at: isize, length: usize) -> usize {
    let length = isize::try_from(length).unwrap_or(isize::MAX);
    let period = 2 * length;
    let folded = at.rem_euclid(period);
    let index = if folded < length { folded } else { period - 1 - folded };
    usize::try_from(index).unwrap_or(0)
}

/// `count` values `stride` apart from `start` in `grid`, each channel blurred by `weights`.
fn blur_line(grid: &mut [f32], start: usize, stride: usize, count: usize, weights: &[f32]) {
    let line: Vec<[f32; 4]> = (0..count)
        .map(|at| {
            let cell = start + at * stride;
            [grid[cell], grid[cell + 1], grid[cell + 2], grid[cell + 3]]
        })
        .collect();
    for at in 0..count {
        let mut sum = [0.0_f32; 4];
        for (distance, weight) in weights.iter().enumerate() {
            let offsets: &[isize] = if distance == 0 { &[0] } else { &[-1, 1] };
            for sign in offsets {
                let from = isize::try_from(at).unwrap_or(0) + sign * isize::try_from(distance).unwrap_or(0);
                let value = line[mirrored(from, count)];
                for (total, channel) in sum.iter_mut().zip(value) {
                    *total += weight * channel;
                }
            }
        }
        let cell = start + at * stride;
        grid[cell..cell + 4].copy_from_slice(&sum);
    }
}

fn blur_rows(grid: &mut [f32], columns: usize, rows: usize, sigma: f32) {
    let weights = kernel(sigma);
    for row in 0..rows {
        blur_line(grid, row * columns * 4, 4, columns, &weights);
    }
}

fn blur_columns(grid: &mut [f32], columns: usize, rows: usize, sigma: f32) {
    let weights = kernel(sigma);
    for column in 0..columns {
        blur_line(grid, column * 4, columns * 4, rows, &weights);
    }
}

/// `rgb` made `amount` times as colourful, by the matrix of CSS's `saturate()`.
///
/// <https://drafts.fxtf.org/filter-effects/#saturateEquivalent>
fn saturated([r, g, b]: [f32; 3], amount: f32) -> [f32; 3] {
    let s = amount;
    [
        (0.213 + 0.787 * s) * r + (0.715 - 0.715 * s) * g + (0.072 - 0.072 * s) * b,
        (0.213 - 0.213 * s) * r + (0.715 + 0.285 * s) * g + (0.072 - 0.072 * s) * b,
        (0.213 - 0.213 * s) * r + (0.715 - 0.715 * s) * g + (0.072 + 0.928 * s) * b,
    ]
}

/// A channel from 0 to 255 as a byte, rounded.
fn byte(channel: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Clamped to a byte's range first."
    )]
    let value = channel.round().clamp(0.0, 255.0) as u8;
    value
}

#[cfg(test)]
mod tests;
