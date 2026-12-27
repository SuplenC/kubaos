use iced::Element;
use iced::Rectangle;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::key_hints;
use super::key_prompt;
use super::keycap;
use super::keys;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;

fn settings() -> iced::Settings {
    iced::Settings {
        fonts: crate::text::FONTS.iter().map(|f| (*f).into()).collect(),
        default_font: crate::text::default_font(),
        ..iced::Settings::default()
    }
}

/// The bounds of `element`, laid out alone in a wide window.
fn bounds(element: Element<'_, ()>) -> Rectangle {
    let probe = widget::container(element).id("probe");
    let mut ui = Simulator::with_size(settings(), Size::new(800.0, 200.0), probe);
    ui.find(selector::id("probe")).expect("probe").bounds()
}

#[test]
fn a_combination_is_split_into_its_keys() {
    assert_eq!(keys("Ctrl+K"), ["Ctrl", "K"]);
    assert_eq!(keys("Esc"), ["Esc"]);
    assert_eq!(keys("+"), ["+"]);
    assert_eq!(keys("Shift+Space"), ["Shift", "Space"]);
}

#[test]
fn glyphs_written_together_are_a_key_each() {
    assert_eq!(keys("⌃K"), ["⌃", "K"]);
    assert_eq!(keys("⌃⇧⌫"), ["⌃", "⇧", "⌫"]);
    assert_eq!(keys("↑↓"), ["↑", "↓"]);
    assert_eq!(keys("← ↑ ↓ →"), ["←", "↑", "↓", "→"]);
    assert_eq!(keys("A–Z"), ["A–Z"]);
}

#[test]
fn a_key_of_several_words_is_one_key() {
    assert_eq!(keys("Left Alt+E"), ["Left Alt", "E"]);
}

#[test]
fn a_keycap_is_as_tall_as_a_line_of_body_text_at_every_scale() {
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);

        let cap = bounds(keycap(&look, "Esc"));

        assert!((cap.height - 20.0).abs() < 1e-4, "{scale:?}: {cap:?}");
        assert!(scale.is_whole(cap.width), "{scale:?}: {cap:?}");
    }
}

#[test]
fn a_one_letter_keycap_is_square() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let cap = bounds(keycap(&look, "K"));

    assert!((cap.width - 20.0).abs() < 1e-4, "{cap:?}");
}

#[test]
fn only_the_signs_the_font_lacks_are_drawn_as_symbols() {
    assert_eq!(super::drawn("⌃"), Some(crate::icon::Icon::KeyboardControlKey));
    assert_eq!(super::drawn("⌥"), Some(crate::icon::Icon::KeyboardOptionKey));
    assert_eq!(super::drawn("⌘"), Some(crate::icon::Icon::KeyboardCommandKey));
    for written in ["⇧", "↵", "⌫", "⌦", "⇥", "↑", "↓", "←", "→", "K", "Ctrl"] {
        assert_eq!(super::drawn(written), None, "{written}");
    }
}

#[test]
fn a_key_drawn_as_its_symbol_is_square_at_every_scale() {
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);

        let cap = bounds(keycap(&look, "⌃"));

        assert!(
            (cap.width - 20.0).abs() < 1e-4 && (cap.height - 20.0).abs() < 1e-4,
            "{scale:?}: {cap:?}"
        );
    }
}

#[test]
fn a_longer_key_grows_the_keycap() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let short = bounds(keycap(&look, "K"));
    let long = bounds(keycap(&look, "Enter"));

    assert!(long.width > short.width, "{short:?} {long:?}");
}

#[test]
fn key_hints_are_as_tall_as_their_keycaps() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let line = bounds(key_hints(&look, &[("Enter", "continue"), ("Ctrl+K", "actions")]));

    assert!((line.height - 20.0).abs() < 1e-4, "{line:?}");
}

#[test]
fn hints_past_their_room_are_left_out_whole() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let hints = [("Enter", "continue"), ("Ctrl+K", "actions"), ("Esc", "close")];
    let all = bounds(key_hints(&look, &hints));

    let room = all.width - 1.0;
    let roomed = bounds(widget::container(key_hints(&look, &hints)).max_width(room).into());

    assert!(roomed.width < room, "{roomed:?} in {room}");
    assert!(roomed.width > 0.0, "{roomed:?}");
    assert!((roomed.height - 20.0).abs() < 1e-4, "{roomed:?}");
}

#[test]
fn no_hints_take_no_room() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let none = bounds(key_hints(&look, &[]));

    assert!(none.width.abs() < 1e-4 && none.height.abs() < 1e-4, "{none:?}");
}

#[test]
fn a_key_prompt_is_a_large_control_tall_at_every_scale() {
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);

        let prompt = bounds(key_prompt("Super+Space").view(&look));

        assert!((prompt.height - 48.0).abs() < 1e-4, "{scale:?}: {prompt:?}");
        assert!(scale.is_whole(prompt.width), "{scale:?}: {prompt:?}");
    }
}

#[test]
fn a_prompt_key_is_never_narrower_than_tall() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let prompt = bounds(key_prompt("I").view(&look));

    assert!(prompt.width >= 48.0 - 1e-4, "{prompt:?}");
}
