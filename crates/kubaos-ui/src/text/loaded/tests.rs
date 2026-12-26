use std::fs;
use std::path::Path;
use std::path::PathBuf;

use iced::Font;
use iced::advanced::graphics::text::cosmic_text;
use iced::advanced::graphics::text::cosmic_text::fontdb;
use iced::advanced::graphics::text::to_attributes;

use super::fonts;
use crate::text::font;
use crate::text::japanese;
use crate::text::names_font;
use crate::tokens::Family;
use crate::tokens::JP_NAMES;
use crate::tokens::Type;
use crate::tokens::Weight;

/// The repo's root, which `assets/accent-sources` names its folders from.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file under `at`, as `make-fonts.sh` reads them: tests and `.tsv` files left out.
fn sources(at: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(at) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if name == "tests" || name == "tests.rs" || path.extension().is_some_and(|ext| ext == "tsv") {
            continue;
        }
        if path.is_dir() {
            sources(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// Every kana and kanji written in the folders `assets/accent-sources` names, but half-width kana,
/// which KubaOS never writes and M PLUS 1 draws none of: the sources have them only as names.
fn written() -> Vec<char> {
    let list = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/accent-sources"))
        .expect("the accent sources' list");
    let mut files = Vec::new();
    for folder in list.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        sources(&root().join(folder), &mut files);
    }
    let mut chars: Vec<char> = files
        .iter()
        .filter_map(|file| fs::read_to_string(file).ok())
        .flat_map(|words| {
            let kana_or_kanji = |c: char| japanese(c) && !('\u{ff66}'..='\u{ff9f}').contains(&c);
            words.chars().filter(|&c| kana_or_kanji(c)).collect::<Vec<_>>()
        })
        .collect();
    chars.sort_unstable();
    chars.dedup();
    chars
}

/// The face that draws each of `words`' characters in `font`, and whether it has a glyph for it.
fn drawn_by(font: Font, words: &str) -> Vec<(char, fontdb::FaceInfo, bool)> {
    let mut system = fonts();
    let raw = system.raw();
    let mut buffer = cosmic_text::Buffer::new(raw, cosmic_text::Metrics::new(16.0, 20.0));
    buffer.set_size(raw, None, None);
    buffer.set_text(raw, words, &to_attributes(font), cosmic_text::Shaping::Advanced, None);
    buffer.shape_until_scroll(raw, false);
    let glyphs: Vec<(usize, fontdb::ID, u16)> = buffer
        .layout_runs()
        .flat_map(|run| {
            run.glyphs
                .iter()
                .map(|glyph| (glyph.start, glyph.font_id, glyph.glyph_id))
        })
        .collect();
    glyphs
        .into_iter()
        .map(|(start, id, glyph)| {
            let shown = words[start..].chars().next().expect("a glyph's character");
            let face = raw.db().face(id).expect("the face a glyph came from").clone();
            (shown, face, glyph != 0)
        })
        .collect()
}

fn bundled(face: &fontdb::FaceInfo) -> bool {
    matches!(face.source, fontdb::Source::Binary(_))
}

fn named(face: &fontdb::FaceInfo, family: &str) -> bool {
    face.families.iter().any(|(name, _)| name == family)
}

#[test]
fn every_kana_and_kanji_kubaos_writes_is_drawn_from_the_bundled_accents_at_its_weight() {
    let written: String = written().into_iter().collect();
    assert!("構成曜".chars().all(|c| written.contains(c)), "{written}");

    for style in Type::ALL.into_iter().filter(|style| style.family() == Family::Jp) {
        let missing: String = drawn_by(font(style), &written)
            .into_iter()
            .filter(|(_, face, has)| !(*has && bundled(face) && named(face, Family::Jp.name()) && face.weight.0 == 500))
            .map(|(shown, ..)| shown)
            .collect();

        assert_eq!(
            style.weight(),
            Weight::Medium,
            "{style:?}: the accents are bundled at Medium"
        );
        assert!(missing.is_empty(), "{style:?}: make-fonts.sh must cut in {missing}");
    }
}

#[test]
fn an_initial_asks_for_the_installed_m_plus_1_never_the_accents() {
    assert_ne!(JP_NAMES, Family::Jp.name());

    for weight in [Weight::Medium, Weight::Semibold] {
        let installed = {
            let mut system = fonts();
            let want = to_attributes(names_font(weight)).weight.0;
            system
                .raw()
                .db()
                .faces()
                .any(|face| named(face, JP_NAMES) && face.weight.0 == want)
        };
        for (shown, face, has) in drawn_by(names_font(weight), "日写") {
            if installed {
                assert!(
                    has && named(&face, JP_NAMES) && !bundled(&face),
                    "{weight:?} {shown}: {face:?}"
                );
            }
        }
    }
}
