use iced::Element;
use iced::Rectangle;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::ButtonSize;
use super::Kind;
use super::Preview;
use super::button;
use super::icon_button;
use crate::component::field::field;
use crate::icon::Icon;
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

fn look() -> Look {
    Look::new(Mode::Dark, Scale::X1)
}

#[test]
fn a_regular_button_is_forty_tall_and_a_small_one_thirty_two() {
    for kind in Kind::ALL {
        let md = bounds(button("Continue").kind(kind).on_press(()).view(&look()));
        let sm = bounds(
            button("Show")
                .kind(kind)
                .size(ButtonSize::Sm)
                .on_press(())
                .view(&look()),
        );

        assert!((md.height - 40.0).abs() < 1e-4, "{kind:?} md {md:?}");
        assert!((sm.height - 32.0).abs() < 1e-4, "{kind:?} sm {sm:?}");
    }
}

#[test]
fn an_icon_doesnt_change_a_buttons_height() {
    let plain = bounds(button("Save log").kind(Kind::Tonal).on_press(()).view(&look()));
    let with_icon = bounds(
        button("Save log")
            .kind(Kind::Tonal)
            .icon(Icon::Save)
            .on_press(())
            .view(&look()),
    );

    assert!((plain.height - with_icon.height).abs() < 1e-4);
}

#[test]
fn focus_never_moves_or_resizes_a_button() {
    let resting = bounds(button("Try again").on_press(()).view(&look()));
    let focused = bounds(button("Try again").on_press(()).focused(true).view(&look()));

    assert_eq!(resting, focused);
}

#[test]
fn a_field_is_as_tall_as_a_regular_button() {
    let field = bounds(field::<()>("Kuba", "Your name").icon(Icon::Person).view(&look()));

    assert!((field.height - 40.0).abs() < 1e-4, "{field:?}");
}

#[test]
fn a_large_button_is_forty_eight_tall() {
    for kind in Kind::ALL {
        let lg = bounds(
            button("Install")
                .kind(kind)
                .size(ButtonSize::Lg)
                .trailing_icon(Icon::ArrowForward)
                .on_press(())
                .view(&look()),
        );

        assert!((lg.height - 48.0).abs() < 1e-4, "{kind:?} lg {lg:?}");
    }
}

#[test]
fn an_icon_button_is_a_circle_as_tall_as_a_label_button_of_its_size() {
    for size in ButtonSize::ALL {
        for kind in Kind::ALL {
            let labelled = bounds(button("Save").kind(kind).size(size).on_press(()).view(&look()));
            let alone = bounds(
                icon_button(Icon::Save, "Save")
                    .kind(kind)
                    .size(size)
                    .on_press(())
                    .view(&look()),
            );

            assert!((alone.height - labelled.height).abs() < 1e-4, "{kind:?} {size:?}");
            assert!((alone.width - alone.height).abs() < 1e-4, "{kind:?} {size:?} {alone:?}");
        }
    }
}

#[test]
fn a_preview_never_moves_or_resizes_a_button() {
    let resting = bounds(button("Continue").on_press(()).view(&look()));
    let hovered = bounds(button("Continue").on_press(()).preview(Preview::Hovered).view(&look()));

    assert_eq!(resting, hovered);
}

#[test]
fn a_short_label_holds_a_boxed_button_at_its_sizes_least_width() {
    let least = [(ButtonSize::Sm, 48.0), (ButtonSize::Md, 64.0), (ButtonSize::Lg, 80.0)];
    for (size, width) in least {
        for kind in Kind::ALL.into_iter().filter(|&kind| kind != Kind::Text) {
            let ok = bounds(button("OK").kind(kind).size(size).on_press(()).view(&look()));

            assert!((ok.width - width).abs() < 1e-4, "{kind:?} {size:?} {ok:?}");
        }
    }
}

#[test]
fn a_text_button_keeps_no_least_width() {
    let ok = bounds(
        button("OK")
            .kind(Kind::Text)
            .size(ButtonSize::Lg)
            .on_press(())
            .view(&look()),
    );

    assert!(ok.width < 80.0, "{ok:?}");
}

#[test]
fn a_boxed_button_pads_its_sides_more_than_a_text_one_from_md_up() {
    for (size, more) in [(ButtonSize::Sm, 0.0), (ButtonSize::Md, 8.0), (ButtonSize::Lg, 8.0)] {
        let label = "Continue to the disks";
        let filled = bounds(button(label).size(size).on_press(()).view(&look()));
        let text = bounds(button(label).kind(Kind::Text).size(size).on_press(()).view(&look()));

        assert!(
            (filled.width - text.width - more).abs() < 1e-4,
            "{size:?} {filled:?} {text:?}"
        );
    }
}

#[test]
fn a_button_with_alternatives_keeps_its_width_whichever_it_says() {
    let words = ["Show", "Hide"];
    let widths = words.map(|label| {
        bounds(
            button(label)
                .kind(Kind::Text)
                .size(ButtonSize::Sm)
                .alternatives(&words)
                .disclosure(label == "Hide")
                .on_press(())
                .view(&look()),
        )
        .width
    });

    assert!((widths[0] - widths[1]).abs() < 1e-4, "{widths:?}");
}
