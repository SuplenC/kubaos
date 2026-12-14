use iced::Element;
use iced::Length;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::ButtonSize;
use super::Extent;
use super::Gap;
use super::Inset;
use super::row;
use super::stack;
use super::text_padding;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;
use crate::tokens::Type;

fn settings() -> iced::Settings {
    iced::Settings {
        fonts: crate::text::FONTS.iter().map(|f| (*f).into()).collect(),
        default_font: crate::text::default_font(),
        ..iced::Settings::default()
    }
}

fn block(id: &'static str) -> Element<'static, ()> {
    widget::container(widget::Space::new())
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(20.0))
        .id(id)
        .into()
}

#[test]
fn an_inset_is_padding_from_the_spacing_scale() {
    let padding = Inset::x(Space::S40).top(Space::S32).bottom(Space::S24).padding();

    assert_eq!(
        (padding.top, padding.right, padding.bottom, padding.left),
        (32.0, 40.0, 24.0, 40.0)
    );
}

#[test]
fn no_gap_is_no_space() {
    assert!(Gap::NONE.px().abs() < f32::EPSILON);
    assert!((Gap::from(Space::S12).px() - 12.0).abs() < f32::EPSILON);
}

#[test]
fn a_fixed_extent_is_a_component_size() {
    assert_eq!(Extent::Fixed(SizeToken::ControlMd).length(), Length::Fixed(40.0));
}

#[test]
fn a_row_puts_its_gap_between_children() {
    let look = &Look::new(Mode::Dark, Scale::X1);
    let view = row(look, Space::S8).push(block("a")).push(block("b"));
    let mut ui = Simulator::with_size(settings(), Size::new(400.0, 100.0), view);

    let b = ui.find(selector::id("b")).expect("b").bounds();

    assert!((b.x - 48.0).abs() < 1e-4, "{b:?}");
}

#[test]
fn a_stack_puts_its_gap_between_children_and_its_inset_around_them() {
    let look = &Look::new(Mode::Dark, Scale::X1);
    let view = stack(look, Space::S12)
        .padding(Inset::all(Space::S16))
        .push(block("a"))
        .push(block("b"));
    let mut ui = Simulator::with_size(settings(), Size::new(400.0, 200.0), view);

    let a = ui.find(selector::id("a")).expect("a").bounds();
    let b = ui.find(selector::id("b")).expect("b").bounds();

    assert!((a.x - 16.0).abs() < 1e-4 && (a.y - 16.0).abs() < 1e-4, "{a:?}");
    assert!((b.y - 48.0).abs() < 1e-4, "{b:?}");
}

#[test]
fn a_centred_row_puts_each_child_on_a_whole_device_pixel() {
    let look = &Look::new(Mode::Dark, Scale::X1_25);
    let tall = widget::container::<(), _, _>(widget::Space::new())
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(40.0));
    let short = widget::container(widget::Space::new())
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(18.0))
        .id("short");
    let view = row(look, Space::S8).center().push(tall).push(short);
    let mut ui = Simulator::with_size(settings(), Size::new(400.0, 100.0), view);

    let short = ui.find(selector::id("short")).expect("short").bounds();

    assert!(Scale::X1_25.is_whole(short.y), "{short:?}");
    // The spare 21.6 is 27 device pixels: 13.5 each side, the tie toward the start.
    assert!((short.y - 10.4).abs() < 1e-4, "{short:?}");
}

/// A header's box in a room 400 wide, its buttons `block("button")` where it has them.
fn header_box(subtitle: Option<&str>, actions: bool) -> (f32, Option<iced::Rectangle>) {
    let look = &Look::new(Mode::Dark, Scale::X1);
    let mut header = super::header(look, "外観", "Appearance");
    if let Some(words) = subtitle {
        header = header.subtitle(words);
    }
    if actions {
        header = header.actions([block("button")]);
    }
    let view = row(look, Gap::NONE).push(widget::container(Element::from(header)).id("header"));
    let mut ui = Simulator::with_size(settings(), Size::new(400.0, 300.0), view);
    let button = ui.find(selector::id("button")).ok().map(|found| found.bounds());
    (ui.find(selector::id("header")).expect("header").bounds().height, button)
}

#[test]
fn a_header_keeps_an_empty_subtitles_line_and_has_no_room_for_none() {
    let line = f32::from(Type::Body.line()) + f32::from(Space::S8.px());

    let (none, _) = header_box(None, false);
    let (empty, _) = header_box(Some(""), false);
    let (said, _) = header_box(Some("Make it yours."), false);

    assert!((said - none - line).abs() < 1e-3, "{none} {said}");
    assert!((said - empty).abs() < 1e-3, "{empty} {said}");
}

#[test]
fn a_headers_buttons_sit_at_its_end_centred_under_the_accent() {
    let (height, button) = header_box(Some("Make it yours."), true);
    let button = button.expect("the button");
    let accent = f32::from(Type::Accent.line());

    assert!((button.x - 360.0).abs() < 1e-3, "{button:?}");
    assert!(
        (button.center_y() - f32::midpoint(accent, height)).abs() <= 0.5,
        "{button:?}"
    );
}

#[test]
fn a_hanging_rows_text_button_starts_its_label_on_the_rows_edge() {
    let look = &Look::new(Mode::Dark, Scale::X1);
    let by = f32::from(text_padding(ButtonSize::Md).px());
    let view = row(look, Space::S8).hangs().push(block("a"));
    let mut ui = Simulator::with_size(settings(), Size::new(400.0, 100.0), widget::container(view).padding(50));

    let a = ui.find(selector::id("a")).expect("a").bounds();

    assert!((a.x + by - 50.0).abs() < 1e-4, "{a:?}");
}
