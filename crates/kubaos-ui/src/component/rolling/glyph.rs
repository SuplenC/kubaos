//! One glyph of a rolling number, shaped with tabular figures.
//!
//! iced's own text takes no font features, so a figure is shaped here and handed to the renderer as
//! it is.
//!
//! # Owns
//!
//! - [`Glyph`], a figure or a mark shaped once and drawn on a given baseline; [`advance`] and
//!   [`natural`], the room one needs.
//!
//! # Not here
//!
//! - Which glyphs are shown, and where: [`super`].

use std::sync::Arc;

use iced::Color;
use iced::Font;
use iced::Pixels;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::advanced::Renderer as _;
use iced::advanced::graphics::text::Raw;
use iced::advanced::graphics::text::Renderer as _;
use iced::advanced::graphics::text::cosmic_text;
use iced::advanced::graphics::text::font_system;
use iced::advanced::graphics::text::to_attributes;
use iced::advanced::text;
use iced::advanced::text::Paragraph as _;
use iced::alignment;

use crate::scale::Scale;
use crate::text::font;
use crate::text::line_height;
use crate::tokens::Type;

type Paragraph = <Renderer as text::Renderer>::Paragraph;

/// Every figure one width, OpenType's `tnum`.
const TABULAR: cosmic_text::FeatureTag = cosmic_text::FeatureTag::new(b"tnum");

/// A glyph shaped in a style, its figures tabular.
pub(super) struct Glyph {
    buffer: Arc<cosmic_text::Buffer>,
    advance: f32,
    /// Its baseline under its line's top.
    baseline: f32,
}

impl Glyph {
    pub(super) fn new(style: Type, shown: char) -> Self {
        let mut features = cosmic_text::FontFeatures::new();
        features.enable(TABULAR);
        let attributes = to_attributes(font(style)).font_features(features);
        let metrics = cosmic_text::Metrics::new(f32::from(style.size()), f32::from(style.line()));
        let mut system = font_system().write().expect("font system lock poisoned");
        let raw = system.raw();
        let mut buffer = cosmic_text::Buffer::new(raw, metrics);
        buffer.set_size(raw, None, None);
        // Basic shaping takes no features.
        buffer.set_text(
            raw,
            shown.encode_utf8(&mut [0; 4]),
            &attributes,
            cosmic_text::Shaping::Advanced,
            None,
        );
        buffer.shape_until_scroll(raw, false);
        let (advance, baseline) = buffer
            .layout_runs()
            .next()
            .map_or((0.0, 0.0), |run| (run.line_w, run.line_y));
        Glyph {
            buffer: Arc::new(buffer),
            advance,
            baseline,
        }
    }

    pub(super) fn advance(&self) -> f32 {
        self.advance
    }

    /// Where its line's top goes for its baseline to land `baseline` device pixels down.
    pub(super) fn top_for(&self, baseline: f32, scale: Scale) -> f32 {
        let laid = scale.to_device(self.baseline).round();
        // HAZARD: the renderers truncate a glyph's top to a device pixel and add the line's
        // baseline, rounded, after. A top a hair under the whole pixel the baseline needs drops
        // the figure a row; half a pixel down keeps it on that pixel.
        (baseline - laid + 0.5) / scale.factor()
    }

    pub(super) fn draw(&self, renderer: &mut Renderer, at: Point, color: Color, clip: Rectangle) {
        // The CPU renderer cuts raw text to its layer alone, so the cut is a layer.
        renderer.with_layer(clip, |renderer| {
            renderer.fill_raw(Raw {
                buffer: Arc::downgrade(&self.buffer),
                position: at,
                color,
                clip_bounds: clip,
            });
        });
    }
}

/// The advance of `shown` in `style` as iced's text sets it.
pub(super) fn advance(style: Type, shown: char) -> f32 {
    let mut encoded = [0; 4];
    let shaped: text::Text<&str, Font> = text::Text {
        content: shown.encode_utf8(&mut encoded),
        bounds: Size::INFINITE,
        size: Pixels(f32::from(style.size())),
        line_height: line_height(style),
        font: font(style),
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Auto,
        wrapping: text::Wrapping::None,
    };
    Paragraph::with_text(shaped).min_width()
}

/// The advance of `shown` as `style` asks for it, tabular where its figures are.
pub(super) fn natural(style: Type, shown: char) -> f32 {
    if style.tabular() {
        Glyph::new(style, shown).advance
    } else {
        advance(style, shown)
    }
}
