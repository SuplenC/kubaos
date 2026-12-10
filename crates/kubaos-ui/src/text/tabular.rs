//! Words whose figures are all one width (OpenType `tnum`), for a number that changes in place.
//!
//! iced's own text takes no font features, so these words are shaped here and drawn raw.
//!
//! # Owns
//!
//! - [`Tabular`]: a line of words in a style, shaped, measured and drawn.
//!
//! # Not here
//!
//! - A count that rolls, each figure in a slot of its own: [`crate::component::rolling`].

use std::sync::Arc;

use iced::Color;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::advanced::Renderer as _;
use iced::advanced::graphics::text::Raw;
use iced::advanced::graphics::text::Renderer as _;
use iced::advanced::graphics::text::cosmic_text;
use iced::advanced::graphics::text::font_system;
use iced::advanced::graphics::text::to_attributes;

use super::font;
use crate::tokens::Type;

/// A line of words in a style, its figures tabular.
#[derive(Debug, Clone)]
pub(crate) struct Tabular {
    buffer: Arc<cosmic_text::Buffer>,
    width: f32,
}

impl Tabular {
    /// `content` in `style`, on one line.
    pub(crate) fn new(content: &str, style: Type) -> Tabular {
        let mut system = font_system().write().expect("font system lock poisoned");
        let raw = system.raw();
        let line = f32::from(style.line());
        let mut buffer = cosmic_text::Buffer::new(raw, cosmic_text::Metrics::new(f32::from(style.size()), line));
        buffer.set_wrap(raw, cosmic_text::Wrap::None);
        buffer.set_size(raw, None, Some(line));
        let mut features = cosmic_text::FontFeatures::new();
        features.enable(cosmic_text::FeatureTag::new(b"tnum"));
        // Plain words are unkerned, as iced draws its own.
        if content.is_ascii() {
            features.disable(cosmic_text::FeatureTag::KERNING);
        }
        let attributes = to_attributes(font(style)).font_features(features);
        buffer.set_text(raw, content, &attributes, cosmic_text::Shaping::Advanced, None);
        buffer.shape_until_scroll(raw, false);
        let width = buffer.layout_runs().map(|run| run.line_w).fold(0.0, f32::max);
        Tabular {
            buffer: Arc::new(buffer),
            width,
        }
    }

    /// The words' width, in logical pixels.
    pub(crate) fn width(&self) -> f32 {
        self.width
    }

    /// Draws the words from `at`, their top left, cut to `clip`.
    pub(crate) fn draw(&self, renderer: &mut Renderer, at: Point, colour: Color, clip: Rectangle) {
        // The CPU renderer cuts raw text to its layer alone, so the cut is a layer.
        renderer.with_layer(clip, |renderer| {
            renderer.fill_raw(Raw {
                buffer: Arc::downgrade(&self.buffer),
                position: at,
                color: colour,
                clip_bounds: clip,
            });
        });
    }
}
