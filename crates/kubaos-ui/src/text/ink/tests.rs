use std::borrow::Cow;
use std::fs;
use std::path::Path;

use iced::advanced::graphics::text::font_system;

use super::digits;
use super::mass;
use crate::text::FONTS;
use crate::text::font;
use crate::tokens::Family;
use crate::tokens::Type;

/// The QML library's copy of the masses, which Qt has no raster to weigh.
const QML: &str = "../../qml/KubaOS/Components/Ink.qml";

/// A kanji numeral's figures.
const KANJI: &str = "一二三四五六七八九十";

/// How far apart two masses may be, in ems: a hundredth of a device pixel on the largest figures.
const CLOSE: f32 = 5e-4;

/// The masses `Ink.qml` writes as `"family|weight|words": mass`.
fn written(qml: &str) -> Vec<(&str, f32)> {
    qml.lines()
        .filter_map(|line| {
            let (key, mass) = line.trim().strip_prefix('"')?.split_once("\": ")?;
            Some((key, mass.trim_end_matches(',').parse().ok()?))
        })
        .collect()
}

#[test]
fn qml_weighs_figures_as_iced_does() {
    let mut system = font_system().write().expect("font system lock poisoned");
    for font in FONTS {
        system.load_font(Cow::Borrowed(font));
    }
    drop(system);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(QML);
    let qml = fs::read_to_string(path).expect("Ink.qml");
    let masses = written(&qml);

    let mut wrong = Vec::new();
    for style in Type::ALL {
        let (words, weighed) = if style.family() == Family::Jp {
            (KANJI, mass(font(style), KANJI))
        } else {
            ("0123456789", digits(style))
        };
        let key = format!("{}|{}|{words}", style.family().name(), style.weight().value());
        if !masses
            .iter()
            .any(|(known, mass)| *known == key && (mass - weighed).abs() < CLOSE)
        {
            wrong.push(format!("\"{key}\": {weighed:.4}"));
        }
    }
    wrong.sort();
    wrong.dedup();

    assert!(wrong.is_empty(), "Ink.qml's masses need: {wrong:#?}");
}
