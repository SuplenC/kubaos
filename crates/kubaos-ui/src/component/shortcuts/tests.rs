use iced::Element;
use iced::Rectangle;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::ShortcutGroup;
use super::shortcuts;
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
    let mut ui = Simulator::with_size(settings(), Size::new(800.0, 800.0), probe);
    ui.find(selector::id("probe")).expect("probe").bounds()
}

const ONE: [ShortcutGroup<'static>; 1] = [ShortcutGroup {
    name: "Browse",
    keys: &[("← →", "The picture before or after")],
}];

const LONG: [ShortcutGroup<'static>; 1] = [ShortcutGroup {
    name: "Apply and leave",
    keys: &[
        (
            "Ctrl+Shift+Enter",
            "Apply to every screen, and keep the old one for the lock",
        ),
        ("Esc", "Cancel"),
    ],
}];

#[test]
fn the_popover_is_a_panel_wide_at_every_scale() {
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);

        let card = bounds(shortcuts(&ONE).view(&look));

        assert!((card.width - 392.0).abs() < 1e-4, "{scale:?}: {card:?}");
    }
}

#[test]
fn one_row_is_a_compact_row_tall_under_its_group_name() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let card = bounds(shortcuts(&ONE).view(&look));

    // 12 inside, the name's 16 line, 4, a 28 row, 12 inside.
    assert!((card.height - 72.0).abs() < 1e-4, "{card:?}");
}

#[test]
fn a_long_row_wraps_its_words_and_grows() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let card = bounds(shortcuts(&LONG).view(&look));

    // Its first row is two lines of body, 40, the second a compact row.
    assert!((card.height - 116.0).abs() < 1e-4, "{card:?}");
}
