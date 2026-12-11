//! Where text draws its ink: the top and bottom of what its glyphs fill, measured from the glyphs
//! the font draws.
//!
//! # Owns
//!
//! - [`middle`]: the middle of a text's ink, top to bottom, above its baseline, [`mass`], the
//!   centre of its ink's mass; and [`digits`], a style's figures'. Each is measured once per font
//!   and words and kept.
//!
//! # Not here
//!
//! - Placing text by it: an icon tile's initial ([`crate::component::icon_tile`]), a rolling
//!   number's figures ([`crate::component::rolling`]).

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::Mutex;

use iced::Font;
use iced::advanced::graphics::text::cosmic_text;
use iced::advanced::graphics::text::font_system;
use iced::advanced::graphics::text::to_attributes;
use iced::advanced::graphics::text::to_shaping;
use iced::advanced::text::Shaping;

use super::font;
use crate::tokens::Family;
use crate::tokens::Type;
use crate::tokens::Weight;

/// The size the ink is drawn at to be measured, in pixels: a row of it is under a pixel of the
/// largest style it places, as the mockup's `inkMiddle` (`design/mockups/src/lib/text.ts`) draws
/// it.
const WEIGHED_AT: f32 = 64.0;

/// The alpha from which a pixel counts as ink: half covered, as the mockup reads its canvas.
const INKED: u8 = 128;

/// The mass of all ten digits by family and weight, as the mockups' browser weighs them: its hinted
/// rasters put some a hair higher than [`mass`] does, enough to land a baseline on the next pixel.
const DIGITS: [(Family, Weight, f32); 6] = [
    (Family::Sans, Weight::Light, 0.3694),
    (Family::Sans, Weight::Regular, 0.3679),
    (Family::Sans, Weight::Medium, 0.3671),
    (Family::Sans, Weight::Semibold, 0.3636),
    (Family::Mono, Weight::Regular, 0.3598),
    (Family::Mono, Weight::Medium, 0.3604),
];

/// Every middle measured, by font and words.
static MIDDLES: LazyLock<Kept> = LazyLock::new(Kept::default);

/// Every mass weighed, by font and words.
static MASSES: LazyLock<Kept> = LazyLock::new(Kept::default);

#[derive(Default)]
struct Kept(Mutex<HashMap<(Font, String), f32>>);

impl Kept {
    fn of(&self, font: Font, words: &str, measure: fn(Font, &str) -> f32) -> f32 {
        let key = (font, words.to_owned());
        if let Some(known) = self.0.lock().expect("ink measures mutex poisoned").get(&key) {
            return *known;
        }
        let measured = measure(font, words);
        self.0
            .lock()
            .expect("ink measures mutex poisoned")
            .insert(key, measured);
        measured
    }
}

/// The middle of `words`' ink in `font`, top to bottom, in ems above the baseline, below it
/// counted: where a lone glyph on a square looks centred. A capital's is half its cap height,
/// whatever its strokes weigh, so B, L and K sit alike; an ideograph's takes in what it draws below
/// the baseline. Words that draw nothing give 0.
pub(crate) fn middle(font: Font, words: &str) -> f32 {
    MIDDLES.of(font, words, measure_middle)
}

/// The centre of the mass of `words`' ink in `font`, in ems above the baseline, what they draw
/// below it left out: where the eye reads a line as centred. Words that draw nothing give 0.
pub(crate) fn mass(font: Font, words: &str) -> f32 {
    MASSES.of(font, words, measure_mass)
}

/// The [`mass`] of all ten digits in `style`.
pub(crate) fn digits(style: Type) -> f32 {
    DIGITS
        .iter()
        .find(|(family, weight, _)| (*family, *weight) == (style.family(), style.weight()))
        .map_or_else(|| mass(font(style), "0123456789"), |(_, _, mass)| *mass)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a glyph's rows at 64 px are far under f32's 2^24"
)]
fn measure_middle(font: Font, words: &str) -> f32 {
    let mut inked: Option<(i32, i32)> = None;
    rows(font, words, |y, alphas| {
        if alphas.iter().any(|&alpha| alpha >= INKED) {
            inked = Some(inked.map_or((y, y), |(top, bottom)| (top.min(y), bottom.max(y))));
        }
    });
    inked.map_or(0.0, |(top, bottom)| -((top + bottom + 1) as f32) / 2.0 / WEIGHED_AT)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a height in ems needs no more than f32's digits"
)]
fn measure_mass(font: Font, words: &str) -> f32 {
    let mut sum = 0.0_f64;
    let mut moment = 0.0_f64;
    rows(font, words, |y, alphas| {
        if y >= 0 {
            return;
        }
        let ink = alphas.iter().copied().map(f64::from).sum::<f64>();
        sum += ink;
        moment += ink * (f64::from(y) + 0.5);
    });
    if sum == 0.0 {
        return 0.0;
    }
    (-moment / sum) as f32 / WEIGHED_AT
}

/// Reads the rasters of `words` at [`WEIGHED_AT`], `visit` taking each glyph's rows in turn: how
/// far the row's top is below the baseline, above it negative, and its pixels' alphas.
fn rows(font: Font, words: &str, mut visit: impl FnMut(i32, &[u8])) {
    let mut system = font_system().write().expect("font system lock poisoned");
    let raw = system.raw();
    let mut buffer = cosmic_text::Buffer::new(raw, cosmic_text::Metrics::new(WEIGHED_AT, WEIGHED_AT * 2.0));
    buffer.set_size(raw, None, None);
    buffer.set_text(raw, words, &to_attributes(font), to_shaping(Shaping::Auto, words), None);
    buffer.shape_until_scroll(raw, false);
    let mut swash = cosmic_text::SwashCache::new();
    for run in buffer.layout_runs() {
        for glyph in run.glyphs {
            let physical = glyph.physical((0.0, 0.0), 1.0);
            let Some(image) = swash.get_image_uncached(raw, physical.cache_key) else {
                continue;
            };
            let channels = match image.content {
                cosmic_text::SwashContent::Mask => 1,
                cosmic_text::SwashContent::Color | cosmic_text::SwashContent::SubpixelMask => 4,
            };
            let width = image.placement.width as usize * channels;
            if width == 0 {
                continue;
            }
            for (index, row) in image.data.chunks_exact(width).enumerate() {
                let y = physical.y - image.placement.top + i32::try_from(index).unwrap_or(i32::MAX);
                let alphas: Vec<u8> = row.iter().skip(channels - 1).step_by(channels).copied().collect();
                visit(y, &alphas);
            }
        }
    }
}

#[cfg(test)]
mod tests;
