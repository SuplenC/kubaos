use std::time;
use std::time::Instant;

use iced::Element;
use iced::Length;
use iced::Size;
use iced::widget;
use iced::widget::Id;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::Caret;
use super::ControlSize;
use super::Pointer;
use super::State;
use super::Struck;
use super::Typing;
use super::field;
use crate::Look;
use crate::Mode;
use crate::Scale;
use crate::icon::Icon;
use crate::motion::Motion;
use crate::tokens::Duration;
use crate::tokens::Size as SizeToken;

#[test]
fn a_caret_held_to_a_shorter_value_ends_at_its_end() {
    let caret = Caret { pos: 9, anchor: 2 };

    let held = caret.clamp("Kuba");

    assert_eq!(held, Caret { pos: 4, anchor: 2 });
}

#[test]
fn a_selection_runs_from_its_lower_end_to_its_higher() {
    assert_eq!(Caret { pos: 1, anchor: 5 }.range(), (1, 5));
    assert!(Caret::all("Kuba").has_selection());
    assert!(!Caret::at(3).has_selection());
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_field_is_as_tall_as_a_regular_control_whatever_its_room() {
    let look = Look::new(Mode::Dark, Scale::X1);
    for room in [Size::new(400.0, 100.0), Size::new(1600.0, 900.0)] {
        let view: Element<'_, ()> = widget::column![
            widget::container(
                field("Kuba Example", "Your name")
                    .icon(Icon::Search)
                    .caret(Caret::all("Kuba Example"))
                    .view(&look)
            )
            .id(Id::new("field"))
        ]
        .height(Length::Fill)
        .into();
        let mut ui = Simulator::with_size(iced::Settings::default(), room, view);

        let bounds = ui.find(selector::id("field")).expect("the field").bounds();

        assert_eq!(bounds.width, room.width);
        assert_eq!(bounds.height, f32::from(SizeToken::ControlMd.px()));
    }
}

#[test]
fn a_field_scrolled_up_a_page_takes_a_press_where_it_is_drawn() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let above = widget::Space::new().height(400.0);
    let input = field::<Pointer>("Kuba", "Your name")
        .on_pointer(|pointer| pointer)
        .view(&look);
    let page: Element<'_, Pointer> = widget::scrollable(widget::column![above, input])
        .anchor_bottom()
        .height(Length::Fill)
        .into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 200.0), page);
    // Scrolled to its end, the field is drawn on the window's last 40 px, 400 below where it is
    // laid out.
    let drawn = iced::Point::new(300.0, 180.0);

    ui.point_at(drawn);
    let _ = ui.simulate([
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: drawn }),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
    ]);

    let pressed: Vec<Pointer> = ui.into_messages().collect();
    assert_eq!(pressed, [Pointer::Press { pos: 4, extend: false }]);
}

#[test]
fn a_disabled_field_is_still_selected_with_the_pointer() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let input = field::<Pointer>("Kuba", "Your name")
        .state(State::Disabled)
        .on_pointer(|pointer| pointer)
        .view(&look);
    let page: Element<'_, Pointer> = widget::column![input].height(Length::Fill).into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 200.0), page);
    let past_the_value = iced::Point::new(300.0, 20.0);

    ui.point_at(past_the_value);
    let _ = ui.simulate([
        iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position: past_the_value,
        }),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
    ]);

    let pressed: Vec<Pointer> = ui.into_messages().collect();
    assert_eq!(pressed, [Pointer::Press { pos: 4, extend: false }]);
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_small_field_is_as_tall_as_a_small_control() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view: Element<'_, ()> =
        widget::column![widget::container(field("tuxedo", "").size(ControlSize::Sm).view(&look)).id(Id::new("field"))]
            .into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 100.0), view);

    let bounds = ui.find(selector::id("field")).expect("the field").bounds();

    assert_eq!(bounds.height, f32::from(SizeToken::ControlSm.px()));
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "The caret is fully lit, or not at all, by arithmetic with no rounding."
)]
fn a_caret_with_reduced_motion_is_lit_at_once() {
    let motion = Motion::default().reduced();
    let now = Instant::now();
    let mut caret = Struck::default();

    caret.on(now);

    assert_eq!(caret.value(motion, now), 1.0);
    assert!(!caret.moving(motion, now));
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "The glow is fully lit, or not at all, by arithmetic with no rounding."
)]
fn typing_lights_the_caret_holds_it_then_lets_it_fade() {
    let motion = Motion::default();
    let now = Instant::now();
    let rise = motion.duration(Duration::CaretGlow);
    let hold = motion.duration(Duration::CaretHold);
    let fade = motion.duration(Duration::CaretFade);
    let mut glow = Typing::default();

    glow.on(motion, time::Duration::ZERO, now);

    assert_eq!(glow.value(motion, now), 0.0);
    assert_eq!(glow.value(motion, now + rise), 1.0);
    assert_eq!(glow.value(motion, now + rise + hold), 1.0);
    assert!(glow.value(motion, now + rise + hold + fade / 2) < 1.0);
    assert_eq!(glow.value(motion, now + rise + hold + fade), 0.0);
    assert_eq!(glow.next(motion, now + rise + hold / 2), Some(now + rise + hold));
    assert_eq!(glow.next(motion, now + rise + hold + fade), None);
}

#[test]
fn a_key_mid_fade_brings_the_glow_back_without_a_jump() {
    let motion = Motion::default();
    let start = Instant::now();
    let mut glow = Typing::default();
    glow.on(motion, time::Duration::ZERO, start);
    let mid_fade = start
        + motion.duration(Duration::CaretGlow)
        + motion.duration(Duration::CaretHold)
        + motion.duration(Duration::CaretFade) / 3;
    let before = glow.value(motion, mid_fade);

    glow.on(motion, time::Duration::ZERO, mid_fade);

    let jump = (glow.value(motion, mid_fade) - before).abs();
    assert!(before > 0.0 && jump <= f32::EPSILON, "from {before}, {jump} apart");
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "The glow is fully lit, or not at all, by arithmetic with no rounding."
)]
fn a_glow_with_reduced_motion_shows_for_its_hold_and_goes() {
    let motion = Motion::default().reduced();
    let now = Instant::now();
    let hold = motion.no_reduced().duration(Duration::CaretHold);
    let mut glow = Typing::default();

    glow.on(motion, time::Duration::ZERO, now);

    assert_eq!(glow.value(motion, now), 1.0);
    assert_eq!(glow.value(motion, now + hold), 0.0);
}
