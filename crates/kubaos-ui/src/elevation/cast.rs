//! The shadows a raised or glass part casts, as the mockups' CSS `box-shadow` draws them: the
//! part's rounded box blurred by a Gaussian whose standard deviation is half the shadow's blur,
//! moved by its offset, and left out under the part itself.
//!
//! iced's own quad shadow fades over the blur from the box's edge whatever the box's size, so under
//! a part smaller than its blur it is as dark as under a large one: a tooltip at step 4 shaded the
//! page twice as much as the mockup's. The recipe draws its shadows as pictures instead, worked out
//! on the CPU once for a shape at a scale and kept, which both renderers draw alike, a pixel of the
//! picture to a device pixel. A picture is nine pieces: four corners, four edges stretched along
//! the part's sides, where the shadow is the same all along, and a middle the part covers, which is
//! left out. So a part that grows or shrinks draws the pieces it has.
//!
//! # Owns
//!
//! - [`draw`]: a part's shadows, drawn as their pictures, and the pictures kept.
//!
//! # Not here
//!
//! - Which shadows a part casts: [`super::Step::shadows`] and the glass's.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::LazyLock;
use std::sync::Mutex;

use iced::Radians;
use iced::Rectangle;
use iced::Renderer;
use iced::Shadow;
use iced::advanced::image;
use iced::advanced::image::Renderer as _;

/// How many standard deviations out a shadow is followed: past it a layer is under a hundredth of
/// a level of a byte at the strongest opacity the tokens give.
pub(super) const REACH: f32 = 3.5;

/// The most shapes kept at once; past it the least lately drawn goes.
const KEPT: usize = 64;

/// A shadow in device pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layer {
    /// Red, green, blue and opacity, from 0 to 1, not premultiplied.
    colour: [f32; 4],
    x: f32,
    y: f32,
    /// The Gaussian's standard deviation: half the blur.
    sigma: f32,
}

impl Layer {
    fn new(shadow: Shadow, scale: f32) -> Layer {
        let c = shadow.color;
        Layer {
            colour: [c.r, c.g, c.b, c.a],
            x: shadow.offset.x * scale,
            y: shadow.offset.y * scale,
            sigma: (shadow.blur_radius * scale / 2.0).max(MIN_SIGMA),
        }
    }

    fn bits(self) -> [u32; 7] {
        let [r, g, b, a] = self.colour;
        [r, g, b, a, self.x, self.y, self.sigma].map(f32::to_bits)
    }
}

/// The least standard deviation a layer is blurred by, a sharp edge's: the Gaussian's formula
/// divides by it.
const MIN_SIGMA: f32 = 0.05;

/// How one axis of a shape's picture is laid out, in device pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Axis {
    /// The picture's reach before the box's start.
    before: u32,
    /// The box's length in the picture.
    length: u32,
    /// Its reach after the box's end.
    after: u32,
    /// The one pixel, from the box's start, at which the shadow and the box are the same all along
    /// the axis, stretched to the part's length; none when the box is too short to have one.
    flat: Option<u32>,
}

impl Axis {
    /// The axis of a box `length` long with corners `corner`, under layers at `offsets`, each with
    /// its standard deviation.
    fn new(length: u32, corner: f32, offsets: &[(f32, f32)]) -> Axis {
        let reach = |towards: f32| {
            offsets
                .iter()
                .map(|(offset, sigma)| REACH * sigma + towards * offset)
                .fold(0.0_f32, f32::max)
        };
        let corner_zone = |towards: f32| {
            offsets
                .iter()
                .map(|(offset, sigma)| corner + REACH * sigma + towards * offset)
                .fold(corner, f32::max)
        };
        let start = pixels(corner_zone(1.0));
        let end = pixels(corner_zone(-1.0));
        let flat = (length > start + end).then_some(start);
        Axis {
            before: pixels(reach(-1.0)),
            length: flat.map_or(length, |_| start + 1 + end),
            after: pixels(reach(1.0)),
            flat,
        }
    }

    fn total(self) -> u32 {
        self.before + self.length + self.after
    }

    /// The pieces along the axis: where each starts in the picture, how long it is there, and where
    /// it goes on the screen and how long, from the box's start, for a box `length` long.
    fn pieces(self, length: u32) -> Vec<Piece> {
        let start = -i64::from(self.before);
        let Some(flat) = self.flat else {
            return vec![Piece {
                from: 0,
                taken: self.total(),
                at: start,
                drawn: self.total(),
                middle: false,
            }];
        };
        let end = self.length - flat - 1;
        let head = self.before + flat;
        let tail = end + self.after;
        vec![
            Piece {
                from: 0,
                taken: head,
                at: start,
                drawn: head,
                middle: false,
            },
            Piece {
                from: head,
                taken: 1,
                at: i64::from(flat),
                drawn: length - flat - end,
                middle: true,
            },
            Piece {
                from: head + 1,
                taken: tail,
                at: i64::from(length - end),
                drawn: tail,
                middle: false,
            },
        ]
    }
}

/// A stretch of one axis: `taken` pixels of the picture from `from`, drawn `drawn` long from `at`
/// device pixels after the box's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Piece {
    from: u32,
    taken: u32,
    at: i64,
    drawn: u32,
    middle: bool,
}

/// A whole number of device pixels covering `length`.
fn pixels(length: f32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "A reach of a few hundred device pixels at most, never under 0."
    )]
    let count = length.max(0.0).ceil() as u32;
    count
}

/// What a shape's shadows look like, and so what its picture is kept under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    width: Axis,
    height: Axis,
    corner: u32,
    layers: [[u32; 7]; 2],
}

/// A shape's shadows as the pieces of their picture, each with the stretches of the two axes it
/// spans, by their place in [`Axis::pieces`].
#[derive(Debug)]
struct Cast {
    pieces: Vec<(image::Handle, usize, usize)>,
}

/// The shapes drawn lately, with when each was last drawn.
#[derive(Debug, Default)]
struct Kept {
    casts: HashMap<Key, (Arc<Cast>, u64)>,
    clock: u64,
}

impl Kept {
    /// The picture for `key`, made by `make` the first time.
    fn get(&mut self, key: Key, make: impl FnOnce() -> Cast) -> Arc<Cast> {
        self.clock += 1;
        let now = self.clock;
        if let Some((cast, used)) = self.casts.get_mut(&key) {
            *used = now;
            return Arc::clone(cast);
        }
        if self.casts.len() >= KEPT
            && let Some(oldest) = self
                .casts
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(key, _)| *key)
        {
            self.casts.remove(&oldest);
        }
        let cast = Arc::new(make());
        self.casts.insert(key, (Arc::clone(&cast), now));
        cast
    }
}

static KEPT_CASTS: LazyLock<Mutex<Kept>> = LazyLock::new(Mutex::default);

/// Draws `shadows` cast by a box at `bounds` with corners `corner`, at `scale` device pixels a
/// logical one, under the box and never inside it.
pub(super) fn draw(renderer: &mut Renderer, bounds: Rectangle, corner: f32, shadows: &[Shadow; 2], scale: f32) {
    let layers = shadows.map(|shadow| Layer::new(shadow, scale));
    if layers.iter().all(|layer| layer.colour[3] <= 0.0) {
        return;
    }
    let width = device(bounds.width * scale);
    let height = device(bounds.height * scale);
    if width == 0 || height == 0 {
        return;
    }
    let corner = (corner * scale).min(width as f32 / 2.0).min(height as f32 / 2.0);
    let key = Key {
        width: Axis::new(width, corner, &layers.map(|layer| (layer.x, layer.sigma))),
        height: Axis::new(height, corner, &layers.map(|layer| (layer.y, layer.sigma))),
        corner: corner.to_bits(),
        layers: layers.map(Layer::bits),
    };
    let cast = KEPT_CASTS
        .lock()
        .expect("the kept shadows' lock poisoned")
        .get(key, || make(key.width, key.height, corner, &layers));
    let left = (bounds.x * scale).round();
    let top = (bounds.y * scale).round();
    let columns = key.width.pieces(width);
    let rows = key.height.pieces(height);
    for (handle, column, row) in &cast.pieces {
        let (column, row) = (columns[*column], rows[*row]);
        let target = Rectangle {
            x: (left + column.at as f32) / scale,
            y: (top + row.at as f32) / scale,
            width: column.drawn as f32 / scale,
            height: row.drawn as f32 / scale,
        };
        renderer.draw_image(
            image::Image {
                handle: handle.clone(),
                filter_method: image::FilterMethod::Nearest,
                rotation: Radians(0.0),
                border_radius: 0.0.into(),
                opacity: 1.0,
                snap: true,
            },
            target,
            target,
        );
    }
}

/// `length` logical pixels' worth of device pixels, whole.
fn device(length: f32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "A part's side, a few thousand device pixels at most, never under 0."
    )]
    let count = length.max(0.0).round() as u32;
    count
}

/// The picture of `layers` cast by a box laid out as `width` and `height` say with corners
/// `corner`, cut into its pieces.
fn make(width: Axis, height: Axis, corner: f32, layers: &[Layer; 2]) -> Cast {
    let shade = shade(width, height, corner, layers);
    let stride = width.total() as usize;
    let mut pieces = Vec::new();
    for (r, row) in height.pieces(height.length).into_iter().enumerate() {
        for (c, column) in width.pieces(width.length).into_iter().enumerate() {
            if row.middle && column.middle {
                continue;
            }
            let mut rgba = Vec::with_capacity(column.taken as usize * row.taken as usize * 4);
            for y in row.from..row.from + row.taken {
                let start = (y as usize * stride + column.from as usize) * 4;
                rgba.extend_from_slice(&shade[start..start + column.taken as usize * 4]);
            }
            if rgba.chunks_exact(4).all(|pixel| pixel[3] == 0) {
                continue;
            }
            pieces.push((image::Handle::from_rgba(column.taken, row.taken, rgba), c, r));
        }
    }
    Cast { pieces }
}

/// The whole picture, four bytes a pixel, red, green, blue and alpha not premultiplied: every
/// layer over the one before it, the first on top as CSS lays a list of shadows, each left out
/// under the box.
fn shade(width: Axis, height: Axis, corner: f32, layers: &[Layer; 2]) -> Vec<u8> {
    let size = (width.length as f32, height.length as f32);
    let fields = layers.map(|layer| Field::new(&layer, width, height, corner));
    let total = width.total() as usize;
    // With no layer moved sideways, each row is the same both ways from its middle, so only its
    // first half is worked out, which halves the time a picture takes.
    let mirrored = layers.iter().all(|layer| layer.x == 0.0);
    let worked = if mirrored { total.div_ceil(2) } else { total };
    let mut rgba = vec![0; total * height.total() as usize * 4];
    for (row, line) in (0..height.total()).zip(rgba.chunks_exact_mut(total * 4)) {
        let y = row as f32 - height.before as f32 + 0.5;
        for (column, pixel) in (0..).zip(line.chunks_exact_mut(4).take(worked)) {
            let x = column as f32 - width.before as f32 + 0.5;
            let open = 1.0 - coverage((x, y), size, corner);
            let mut colour = [0.0_f32; 3];
            let mut alpha = 0.0_f32;
            for (layer, field) in layers.iter().zip(&fields).rev() {
                let a = layer.colour[3] * field.at(column, row) * open;
                for (channel, own) in colour.iter_mut().zip(layer.colour) {
                    *channel = own * a + *channel * alpha * (1.0 - a);
                }
                alpha = a + alpha * (1.0 - a);
                if alpha > 0.0 {
                    for channel in &mut colour {
                        *channel /= alpha;
                    }
                }
            }
            let [red, green, blue] = colour;
            pixel.copy_from_slice(&[red, green, blue, alpha].map(byte));
        }
        for column in worked..total {
            let from = (total - 1 - column) * 4;
            line.copy_within(from..from + 4, column * 4);
        }
    }
    rgba
}

/// How much of the pixel centred at `x`, `y` a box `width` by `height` with corners `corner`
/// covers, from its distance to the edge: the same antialiasing the renderers give its fill.
fn coverage((x, y): (f32, f32), (width, height): (f32, f32), corner: f32) -> f32 {
    if x < -1.0 || y < -1.0 || x > width + 1.0 || y > height + 1.0 {
        return 0.0;
    }
    let qx = (x - width / 2.0).abs() - (width / 2.0 - corner);
    let qy = (y - height / 2.0).abs() - (height / 2.0 - corner);
    let outside = qx.max(0.0).hypot(qy.max(0.0));
    let distance = outside + qx.max(qy).min(0.0) - corner;
    (0.5 - distance).clamp(0.0, 1.0)
}

/// One layer's shadow over the picture's pixels: how much of a Gaussian of the layer's deviation
/// centred on a pixel the box, moved by the layer's offset, covers.
///
/// The box is a band of whole rows between its corners and the rows the corners cut in. Along a
/// row the Gaussian's integral over the row's span is exact, the difference of two normal
/// distributions; down the rows, the band's is exact too, and the corners' rows are summed a
/// device pixel or less apart. Only a pixel near a corner both ways needs that sum: elsewhere the
/// corners' rows are whole or out of reach.
///
/// Every factor that depends on the column alone or the row alone is worked out once, so a pixel
/// near a corner costs one sum of products over the corners' rows, and a pixel out of the box's
/// reach costs nothing: a step 4 tooltip's picture at 2 takes about 6 ms, where an exponential
/// for each pixel and corner row took 500.
struct Field {
    /// Each column's share of the box's width, whether the corners are out of its reach, and
    /// whether the whole box is.
    across: Vec<f32>,
    clear_across: Vec<bool>,
    out_across: Vec<bool>,
    /// Each row's share of the band between the corners, of the corners' own rows, whether the
    /// corners are out of its reach, and whether the whole box is.
    band: Vec<f32>,
    corners: Vec<f32>,
    clear_down: Vec<bool>,
    out_down: Vec<bool>,
    /// How many rows the corners are cut into.
    count: usize,
    /// Each column's share of each corner row's span, a column's `count` together.
    spans: Vec<f32>,
    /// Each picture row's weight of each corner row, top and bottom together, a row's `count`
    /// together.
    weights: Vec<f32>,
}

impl Field {
    fn new(layer: &Layer, width: Axis, height: Axis, corner: f32) -> Field {
        let sigma = layer.sigma;
        let (w, h, r) = (width.length as f32, height.length as f32, corner);
        let reach = REACH * sigma;
        let xs: Vec<f32> = (0..width.total())
            .map(|column| column as f32 - width.before as f32 + 0.5 - layer.x)
            .collect();
        let ys: Vec<f32> = (0..height.total())
            .map(|row| row as f32 - height.before as f32 + 0.5 - layer.y)
            .collect();
        let below = |edge: f32, y: f32| normal((edge - y) / sigma);
        let step = (sigma / 8.0).clamp(0.25, 4.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "A corner of a few dozen device pixels, over a step of at least a quarter."
        )]
        let count = (r / step).ceil() as usize;
        let step = if count == 0 { 0.0 } else { r / count as f32 };
        let rows: Vec<(f32, f32)> = (0..count)
            .map(|at| {
                let v = (at as f32 + 0.5) * step;
                let up = r - v;
                (v, r - (r * r - up * up).max(0.0).sqrt())
            })
            .collect();
        let density = |distance: f32| (-(distance * distance) / (2.0 * sigma * sigma)).exp();
        let scale = step / (sigma * std::f32::consts::TAU.sqrt());
        let clear_across: Vec<bool> = xs.iter().map(|x| *x >= r + reach && *x <= w - r - reach).collect();
        let out_across: Vec<bool> = xs.iter().map(|x| *x < -reach || *x > w + reach).collect();
        let clear_down: Vec<bool> = ys.iter().map(|y| *y >= r + reach && *y <= h - r - reach).collect();
        let out_down: Vec<bool> = ys.iter().map(|y| *y < -reach || *y > h + reach).collect();
        // The corners' rows are summed only where a pixel is near a corner both ways.
        let summed_across: Vec<bool> = clear_across
            .iter()
            .zip(&out_across)
            .map(|(clear, out)| !clear && !out)
            .collect();
        let summed_down: Vec<bool> = clear_down
            .iter()
            .zip(&out_down)
            .map(|(clear, out)| !clear && !out)
            .collect();
        Field {
            across: xs.iter().map(|x| between(*x, 0.0, w, sigma)).collect(),
            clear_across,
            out_across,
            clear_down,
            out_down,
            band: ys.iter().map(|y| (below(h - r, *y) - below(r, *y)).max(0.0)).collect(),
            corners: ys
                .iter()
                .map(|y| below(r, *y) - below(0.0, *y) + below(h, *y) - below(h - r, *y))
                .collect(),

            count,
            spans: xs
                .iter()
                .zip(&summed_across)
                .flat_map(|(x, summed)| {
                    rows.iter().map(move |(_, inset)| {
                        if *summed {
                            between(*x, *inset, w - inset, sigma)
                        } else {
                            0.0
                        }
                    })
                })
                .collect(),
            weights: ys
                .iter()
                .zip(&summed_down)
                .flat_map(|(y, summed)| {
                    rows.iter().map(move |(v, _)| {
                        if *summed {
                            (density(y - v) + density(y - (h - v))) * scale
                        } else {
                            0.0
                        }
                    })
                })
                .collect(),
        }
    }

    fn at(&self, column: u32, row: u32) -> f32 {
        let (column, row) = (column as usize, row as usize);
        if self.out_across[column] || self.out_down[row] {
            return 0.0;
        }
        let across = self.across[column];
        let band = across * self.band[row];
        if self.clear_across[column] {
            return band + across * self.corners[row];
        }
        if self.clear_down[row] {
            return band;
        }
        let spans = &self.spans[column * self.count..][..self.count];
        let weights = &self.weights[row * self.count..][..self.count];
        band + spans
            .iter()
            .zip(weights)
            .map(|(span, weight)| span * weight)
            .sum::<f32>()
    }
}

/// How much of a Gaussian of `sigma` centred at `x` lies between `from` and `to`.
fn between(x: f32, from: f32, to: f32, sigma: f32) -> f32 {
    (normal((to - x) / sigma) - normal((from - x) / sigma)).max(0.0)
}

/// The standard normal distribution's share below `t`, by Abramowitz and Stegun's 7.1.26, to within
/// 1e-7.
///
/// <https://personal.math.ubc.ca/~cbm/aands/page_299.htm>
fn normal(t: f32) -> f32 {
    let x = f64::from(t) / std::f64::consts::SQRT_2;
    let z = x.abs();
    let k = 1.0 / (1.0 + 0.327_591_1 * z);
    let poly =
        k * (0.254_829_592 + k * (-0.284_496_736 + k * (1.421_413_741 + k * (-1.453_152_027 + k * 1.061_405_429))));
    let erf = 1.0 - poly * (-z * z).exp();
    let signed = if x < 0.0 { -erf } else { erf };
    #[expect(clippy::cast_possible_truncation, reason = "A share from 0 to 1.")]
    let share = (0.5 * (1.0 + signed)) as f32;
    share
}

/// A share from 0 to 1 as a byte, rounded.
fn byte(share: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Clamped to a byte's range first."
    )]
    let value = (share * 255.0).round().clamp(0.0, 255.0) as u8;
    value
}

#[cfg(test)]
mod tests;
