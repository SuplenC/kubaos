//! The library's fonts in iced's font system before any of its text is measured or shaped.
//!
//! iced keeps one font system for the whole process, which a window fills with its settings' fonts
//! when it opens. A part that measures its words before then (built ahead of the first view, or
//! drawn into a picture or a test with no window) reads whatever fonts the machine has installed,
//! or none: a table's numbers then run into each other. So every measure and shaping of the
//! library's text goes through here, which loads [`FONTS`] first, and a width never depends on when
//! it was taken or on the machine. A machine's own copy of one of the type styles' families goes:
//! a font found by its family takes the first face that matches, which is an installed one where
//! the machine has it, a variable Geist, say, whose rasters differ. The whole M PLUS 1 a machine
//! installs is another family ([`crate::tokens::JP_NAMES`]) and stays, for the kana and kanji
//! the library can't know.
//!
//! # Owns
//!
//! - [`load_fonts`], and iced's text calls with the fonts loaded first: [`styled`], iced's text
//!   widget in a type style, which shapes its words in layout; [`paragraph`], [`plain`],
//!   [`reshape`] and [`fonts`].
//!
//! # Not here
//!
//! - The font files: [`FONTS`].

use std::borrow::Cow;
use std::sync::Once;
use std::sync::RwLockWriteGuard;

use iced::Font;
use iced::Pixels;
use iced::Renderer;
use iced::Theme;
use iced::advanced::graphics::text::FontSystem;
use iced::advanced::graphics::text::cosmic_text::fontdb;
use iced::advanced::graphics::text::font_system;
use iced::advanced::text;
use iced::advanced::text::Paragraph as _;
use iced::advanced::text::paragraph::Plain;
use iced::widget;
use iced::widget::text::IntoFragment;

use super::FONTS;
use super::Paragraph;
use super::font;
use super::line_height;
use crate::tokens::Family;
use crate::tokens::Type;

/// Loads [`FONTS`] into iced's font system, once a process, and drops the machine's faces of
/// their families. A window loading them again from its settings adds nothing: iced knows a font by
/// where its bytes are.
///
/// # Panics
///
/// If a thread panicked while it held the font system.
pub fn load_fonts() {
    static LOADED: Once = Once::new();
    LOADED.call_once(|| {
        #[expect(clippy::disallowed_methods, reason = "this is what loads the fonts first")]
        let mut system = font_system().write().expect("font system lock poisoned");
        for font in FONTS {
            system.load_font(Cow::Borrowed(*font));
        }
        let db = system.raw().db_mut();
        let installed: Vec<fontdb::ID> = db
            .faces()
            .filter(|face| !matches!(face.source, fontdb::Source::Binary(_)) && is_ours(face))
            .map(|face| face.id)
            .collect();
        for face in installed {
            db.remove_face(face);
        }
    });
}

/// Whether `face` is of a family the type styles draw with.
fn is_ours(face: &fontdb::FaceInfo) -> bool {
    face.families
        .iter()
        .any(|(name, _)| Family::ALL.iter().any(|family| family.name() == name))
}

/// `content` in iced's text widget, in `style`'s font, size and line height.
pub(crate) fn styled<'a>(content: impl IntoFragment<'a>, style: Type) -> widget::Text<'a, Theme, Renderer> {
    load_fonts();
    widget::text(content)
        .font(font(style))
        .size(Pixels(f32::from(style.size())))
        .line_height(line_height(style))
}

/// `text` shaped, to measure or draw.
#[expect(clippy::disallowed_methods, reason = "this is the call with the fonts loaded first")]
pub(crate) fn paragraph(text: text::Text<&str, Font>) -> Paragraph {
    load_fonts();
    Paragraph::with_text(text)
}

/// `text` shaped and kept, to be reshaped as it changes.
#[expect(clippy::disallowed_methods, reason = "this is the call with the fonts loaded first")]
pub(crate) fn plain(text: text::Text<String, Font>) -> Plain<Paragraph> {
    load_fonts();
    Plain::new(text)
}

/// `kept` reshaped as `text`, where it differs.
#[expect(clippy::disallowed_methods, reason = "this is the call with the fonts loaded first")]
pub(crate) fn reshape(kept: &mut Plain<Paragraph>, text: text::Text<&str, Font>) {
    load_fonts();
    kept.update(text);
}

/// iced's font system, to shape and raster with by hand.
#[expect(clippy::disallowed_methods, reason = "this is the call with the fonts loaded first")]
pub(crate) fn fonts() -> RwLockWriteGuard<'static, FontSystem> {
    load_fonts();
    font_system().write().expect("font system lock poisoned")
}

#[cfg(test)]
mod tests;
