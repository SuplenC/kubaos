//! An app's icon on its tile, by what it draws rather than by its file's edges.
//!
//! An icon is measured once, the first time it shows: the box of what it draws, without the margin
//! its theme leaves round it, and whether that box is a plate, a square it covers, or a shape. A
//! plate fills the tile, whose corners cut it, so the two make one edge; a shape fits
//! [`ROUND_A_SHAPE`] inside it. Either is kept whole, never cropped or stretched.
//!
//! # Owns
//!
//! - [`laid`]: the icon laid on a tile at a scale, as one picture the tile's size, kept per icon,
//!   size and scale. [`Source`], an icon's picture or drawing.
//!
//! # Not here
//!
//! - The tile, its corners and what it shows while it has no icon: [`super::IconTile`].

use std::collections::HashMap;
use std::fs;
use std::hash::Hash;
use std::panic;
use std::sync::LazyLock;
use std::sync::Mutex;

use iced::advanced::graphics;
use iced::advanced::image;
use iced::advanced::svg;
use resvg::tiny_skia;
use resvg::tiny_skia::IntSize;
use resvg::tiny_skia::Paint;
use resvg::tiny_skia::Pattern;
use resvg::tiny_skia::Pixmap;
use resvg::tiny_skia::PremultipliedColorU8;
use resvg::tiny_skia::Transform;
use resvg::usvg;

use super::TileSize;
use super::half_up;
use crate::scale::Scale;
use crate::tokens;
use crate::tokens::Space;

/// The room a shape keeps to the tile's edge, on every side.
const ROUND_A_SHAPE: Space = Space::S4;

/// The long side an icon is drawn at to be measured, in pixels, as the mockup and QML draw it: a
/// pixel of the box is under one of the largest tile's.
const MEASURING: f32 = 256.0;

/// The most icons, and the most laid tiles, kept; past it they are all let go. An app's icons are
/// far fewer, but a handle made anew from pixels on every view is a new icon each time.
const KEPT: usize = 1024;

/// An app's icon: a picture, or a drawing.
#[derive(Debug, Clone)]
pub(super) enum Source {
    Raster(image::Handle),
    Vector(svg::Handle),
}

/// Which icon a [`Source`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Id {
    Raster(image::Id),
    Vector(u64),
}

/// A box in shares of something, or in device pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// What an icon draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Drawing {
    /// The box it is placed by, as shares of its picture's long side: a plate's solid pixels, a
    /// shape's every drawn one.
    pub area: Area,
    /// Its picture's sides, as shares of the long one.
    pub picture: (f32, f32),
    /// Square and covered enough to fill the tile; a shape sits inside it.
    pub plate: bool,
}

static DRAWINGS: LazyLock<Kept<Id, Option<Drawing>>> = LazyLock::new(Kept::default);
static LAID: LazyLock<Kept<(Id, TileSize, u32), Option<image::Handle>>> = LazyLock::new(Kept::default);

/// Values worked out once each.
struct Kept<K, V>(Mutex<HashMap<K, V>>);

impl<K, V> Default for Kept<K, V> {
    fn default() -> Self {
        Kept(Mutex::new(HashMap::new()))
    }
}

impl<K: Eq + Hash, V: Clone> Kept<K, V> {
    fn of(&self, key: K, work_out: impl FnOnce() -> V) -> V {
        if let Some(known) = self.0.lock().expect("kept icons mutex poisoned").get(&key) {
            return known.clone();
        }
        let value = work_out();
        let mut kept = self.0.lock().expect("kept icons mutex poisoned");
        if kept.len() >= KEPT {
            kept.clear();
        }
        kept.insert(key, value.clone());
        value
    }
}

/// `source` laid on a `size` tile at `scale`, as a picture the tile's size in device pixels, or
/// none where it can't be read or draws nothing.
///
/// It is laid here rather than by the renderer, which puts a drawing on whole device pixels by
/// cutting its place off and shrinks a picture without averaging it: the box would be up to a pixel
/// off the tile's middle, and a large icon jagged.
pub(super) fn laid(source: &Source, size: TileSize, scale: Scale) -> Option<image::Handle> {
    let id = source.id();
    LAID.of((id, size, scale.factor().to_bits()), || {
        let loaded = Loaded::load(source)?;
        let drawing = DRAWINGS.of(id, || measure(&loaded))?;
        let device = |logical: u16| scale.to_device(f32::from(logical));
        let across = device(size.side().px()).round();
        let at = place(&drawing, across, device(ROUND_A_SHAPE.px()));
        Some(handle(&loaded.drawn((across, across), at)?))
    })
}

impl Source {
    fn id(&self) -> Id {
        match self {
            Source::Raster(handle) => Id::Raster(handle.id()),
            Source::Vector(handle) => Id::Vector(handle.id()),
        }
    }
}

/// Where the picture of `drawing` goes on a tile `side` device pixels across, so its box lands
/// centred on whole ones, an odd one before it, as the symbol is: filling the tile for a plate,
/// `inset` inside it for a shape.
pub(super) fn place(drawing: &Drawing, side: f32, inset: f32) -> Area {
    let Area { x, y, width, height } = drawing.area;
    let room = if drawing.plate { side } else { side - 2.0 * inset };
    // The picture's long side, at which the long side of its box is the room.
    let long = room / width.max(height);
    let from = |start: f32, length: f32| half_up(side - (length * long).round()) - start * long;
    let (across, down) = drawing.picture;
    Area {
        x: from(x, width),
        y: from(y, height),
        width: across * long,
        height: down * long,
    }
}

/// An icon read from its handle.
enum Loaded {
    Raster(Pixmap),
    Vector(Box<usvg::Tree>),
}

impl Loaded {
    fn load(source: &Source) -> Option<Loaded> {
        match source {
            Source::Raster(handle) => {
                let picture = graphics::image::load(handle).ok()?;
                let mut pixels = Pixmap::new(picture.width(), picture.height())?;
                for (to, from) in pixels.pixels_mut().iter_mut().zip(picture.pixels()) {
                    let [r, g, b, a] = from.0;
                    *to = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
                }
                Some(Loaded::Raster(pixels))
            }
            Source::Vector(handle) => {
                let options = usvg::Options::default();
                let tree = match handle.data() {
                    svg::Data::Path(path) => usvg::Tree::from_data(&fs::read(path).ok()?, &options),
                    svg::Data::Bytes(bytes) => usvg::Tree::from_data(bytes, &options),
                };
                Some(Loaded::Vector(Box::new(tree.ok()?)))
            }
        }
    }

    /// Its picture's own size.
    #[expect(clippy::cast_precision_loss, reason = "an icon's sides are far under f32's 2^24")]
    fn size(&self) -> (f32, f32) {
        match self {
            Loaded::Raster(pixels) => (pixels.width() as f32, pixels.height() as f32),
            Loaded::Vector(tree) => (tree.size().width(), tree.size().height()),
        }
    }

    /// Its picture drawn `at` a place on a canvas `sides` pixels wide and tall, clear elsewhere.
    fn drawn(&self, sides: (f32, f32), at: Area) -> Option<Pixmap> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a tile's sides, or a measuring canvas's: small, positive and whole"
        )]
        let mut canvas = Pixmap::new(sides.0 as u32, sides.1 as u32)?;
        let (width, height) = self.size();
        let (across, down) = (at.width / width, at.height / height);
        match self {
            Loaded::Raster(pixels) => {
                // Halved while it is still at least twice the size it shows at, so every one of its
                // pixels counts: the filter below reads only the four nearest.
                let mut halved = None;
                let mut pitch = 1.0;
                while across.max(down) * pitch <= 0.5 {
                    halved = Some(halve(halved.as_ref().unwrap_or(pixels))?);
                    pitch *= 2.0;
                }
                let shown = halved.as_ref().unwrap_or(pixels);
                let paint = Paint {
                    shader: Pattern::new(
                        shown.as_ref(),
                        tiny_skia::SpreadMode::Pad,
                        tiny_skia::FilterQuality::Bilinear,
                        1.0,
                        Transform::from_row(across * pitch, 0.0, 0.0, down * pitch, at.x, at.y),
                    ),
                    anti_alias: true,
                    ..Paint::default()
                };
                let place = tiny_skia::Rect::from_xywh(at.x, at.y, at.width, at.height)?;
                canvas.fill_rect(place, &paint, Transform::identity(), None);
            }
            Loaded::Vector(tree) => {
                let to = Transform::from_row(across, 0.0, 0.0, down, at.x, at.y);
                // HAZARD: resvg can panic on a malformed drawing, and an app's icon is whatever its
                // vendor shipped: uncaught, one bad icon closes the window. iced's renderers catch
                // it too.
                panic::catch_unwind(panic::AssertUnwindSafe(|| {
                    resvg::render(tree, to, &mut canvas.as_mut());
                }))
                .ok()?;
            }
        }
        Some(canvas)
    }
}

/// `pixels` at half the size, each pixel the mean of the four it stands for.
fn halve(pixels: &Pixmap) -> Option<Pixmap> {
    let size = IntSize::from_wh(pixels.width().div_ceil(2), pixels.height().div_ceil(2))?;
    let mut half = Pixmap::new(size.width(), size.height())?;
    let width = size.width() as usize;
    for (i, to) in half.pixels_mut().iter_mut().enumerate() {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a place in a picture whose sides are u32"
        )]
        let (x, y) = ((i % width * 2) as u32, (i / width * 2) as u32);
        // Past an odd side's end there is no pixel: the mean is of those there are.
        let mean = |channel: fn(PremultipliedColorU8) -> u8| {
            let (sum, count) = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)]
                .into_iter()
                .filter_map(|(x, y)| pixels.pixel(x, y))
                .fold((0_u16, 0_u16), |(sum, count), pixel| {
                    (sum + u16::from(channel(pixel)), count + 1)
                });
            u8::try_from((sum + count / 2) / count.max(1)).unwrap_or(u8::MAX)
        };
        *to = PremultipliedColorU8::from_rgba(
            mean(PremultipliedColorU8::red),
            mean(PremultipliedColorU8::green),
            mean(PremultipliedColorU8::blue),
            mean(PremultipliedColorU8::alpha),
        )?;
    }
    Some(half)
}

/// What `loaded` draws, or none where it draws nothing.
fn measure(loaded: &Loaded) -> Option<Drawing> {
    let (width, height) = loaded.size();
    let to = MEASURING / width.max(height);
    let sides = ((width * to).round().max(1.0), (height * to).round().max(1.0));
    let canvas = loaded.drawn(
        sides,
        Area {
            x: 0.0,
            y: 0.0,
            width: sides.0,
            height: sides.1,
        },
    )?;
    let (drawn, _) = over(&canvas, tokens::ICON_TILE_INK)?;
    // A plate is judged, and placed, by its solid pixels alone: the soft shadow many themes draw
    // under one reaches further on one side, and a box that took it in would sit the plate off the
    // tile's centre, the tile's corners cutting some of its corners and not the others.
    let solid = over(&canvas, tokens::ICON_TILE_OPAQUE).filter(|(area, covered)| {
        let square = area.width.min(area.height) / area.width.max(area.height);
        square >= tokens::ICON_TILE_SQUARE && covered / (area.width * area.height) >= tokens::ICON_TILE_PLATE
    });
    let area = solid.map_or(drawn, |(area, _)| area);
    let long = width.max(height);
    let (across, down) = (width / long, height / long);
    Some(Drawing {
        area: Area {
            x: area.x / sides.0 * across,
            y: area.y / sides.1 * down,
            width: area.width / sides.0 * across,
            height: area.height / sides.1 * down,
        },
        picture: (across, down),
        plate: solid.is_some(),
    })
}

/// The box of the pixels of `canvas` more opaque than `alpha`, and how many they are; none where
/// there are none.
#[expect(
    clippy::cast_precision_loss,
    reason = "places and counts on a canvas 256 pixels a side are far under f32's 2^24"
)]
fn over(canvas: &Pixmap, alpha: f32) -> Option<(Area, f32)> {
    let width = canvas.width() as usize;
    let least = alpha * f32::from(u8::MAX);
    let mut count = 0_usize;
    let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
    for (i, pixel) in canvas.pixels().iter().enumerate() {
        if f32::from(pixel.alpha()) <= least {
            continue;
        }
        let (x, y) = (i % width, i / width);
        count += 1;
        (left, right) = (left.min(x), right.max(x));
        (top, bottom) = (top.min(y), bottom.max(y));
    }
    (count > 0).then(|| {
        let area = Area {
            x: left as f32,
            y: top as f32,
            width: (right + 1 - left) as f32,
            height: (bottom + 1 - top) as f32,
        };
        (area, count as f32)
    })
}

/// `canvas` as a picture iced draws.
fn handle(canvas: &Pixmap) -> image::Handle {
    let pixels: Vec<u8> = canvas
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let straight = pixel.demultiply();
            [straight.red(), straight.green(), straight.blue(), straight.alpha()]
        })
        .collect();
    image::Handle::from_rgba(canvas.width(), canvas.height(), pixels)
}

#[cfg(test)]
mod tests;
