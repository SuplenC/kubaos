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

/// The QML library's copy of Geist's glyphs, which it weighs other words by.
const GLYPHS: &str = "../../qml/KubaOS/Components/glyphs.js";

/// A kanji numeral's figures.
const KANJI: &str = "一二三四五六七八九十";

/// What a large temperature is centred for.
const TEMPERATURE: &str = "00°";

/// How far apart two masses may be, in ems: a hundredth of a device pixel on the largest figures.
const CLOSE: f32 = 5e-4;

/// How far apart a glyph's two masses may be, in ems: what the browser's hinting moves one by, a
/// fifth of a device pixel on the small words they place.
const HINTED: f32 = 0.016;

/// The masses `Ink.qml` writes as `"family|weight|words": mass`.
fn written(qml: &str) -> Vec<(&str, f32)> {
    qml.lines()
        .filter_map(|line| {
            let (key, mass) = line.trim().strip_prefix('"')?.split_once("\": ")?;
            Some((key, mass.trim_end_matches(',').parse().ok()?))
        })
        .collect()
}

fn load_fonts() {
    let mut system = font_system().write().expect("font system lock poisoned");
    for font in FONTS {
        system.load_font(Cow::Borrowed(font));
    }
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("the QML library's file")
}

#[test]
fn qml_weighs_figures_as_iced_does() {
    load_fonts();
    let qml = read(QML);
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
    let temperature = mass(font(Type::HeroNumber), TEMPERATURE);
    let key = format!(
        "{}|{}|{TEMPERATURE}",
        Type::HeroNumber.family().name(),
        Type::HeroNumber.weight().value()
    );
    if !masses
        .iter()
        .any(|(known, mass)| *known == key && (mass - temperature).abs() < HINTED)
    {
        wrong.push(format!("\"{key}\": {temperature:.4}"));
    }
    wrong.sort();
    wrong.dedup();

    assert!(wrong.is_empty(), "Ink.qml's masses need: {wrong:#?}");
}

#[test]
fn qml_weighs_glyphs_as_iced_does() {
    load_fonts();
    let script = read(GLYPHS);
    let quoted = script
        .lines()
        .find_map(|line| line.strip_prefix("const GLYPHS = \"")?.strip_suffix("\";"))
        .expect("GLYPHS");
    let glyphs = quoted.replace("\\\"", "\"").replace("\\\\", "\\");
    let (_, heights) = script.split_once("const HEIGHT = {").expect("HEIGHT");

    let mut wrong = Vec::new();
    for style in [Type::Body, Type::Title] {
        let weight = style.weight().value();
        let listed = heights
            .split_once(&format!("\"{weight}\": ["))
            .and_then(|(_, rest)| rest.split_once(']'))
            .expect("the weight's heights")
            .0;
        let listed: Vec<f32> = listed
            .split(", ")
            .map(|height| height.trim_end_matches('.').parse().expect("a height"))
            .collect();
        assert_eq!(listed.len(), glyphs.chars().count(), "{weight}");
        for (glyph, height) in glyphs.chars().zip(listed) {
            let weighed = mass(font(style), &glyph.to_string());
            if (height - weighed).abs() > HINTED {
                wrong.push(format!("{weight} {glyph}: {height} for {weighed:.4}"));
            }
        }
    }

    assert!(wrong.is_empty(), "glyphs.js's heights need: {wrong:#?}");
}
