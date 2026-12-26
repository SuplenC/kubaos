use std::cell::Cell;
use std::rc::Rc;

use iced::Color;
use iced::widget;
use iced_test::simulator::Simulator;

use super::Face;
use super::Fill;
use super::Ink;
use super::Moment;
use super::centre_offset;
use super::control;
use super::rise;
use crate::Look;
use crate::Mode;
use crate::component::Pin;
use crate::scale::Scale;
use crate::tokens::Opacity;
use crate::tokens::Radius;

const REST: Color = Color::from_rgb(0.2, 0.2, 0.2);
const LIT: Color = Color::from_rgb(0.6, 0.6, 0.6);
const LIT_OFF: Color = Color::from_rgb(0.4, 0.4, 0.4);
const PRESSED: Color = Color::from_rgb(1.0, 1.0, 1.0);

fn close(a: Color, b: Color) -> bool {
    (a.r - b.r).abs() < 1e-5 && (a.g - b.g).abs() < 1e-5 && (a.b - b.b).abs() < 1e-5
}

#[test]
fn hovered_rises_the_hover_share_of_a_press() {
    let hovered = rise(1.0, 0.0);

    assert!((hovered - Opacity::Hover.value() / Opacity::Press.value()).abs() < 1e-6);
    assert!((rise(1.0, 1.0) - 1.0).abs() < 1e-6);
    assert!(rise(0.0, 0.0).abs() < 1e-6);
}

#[test]
fn a_fill_rests_lights_by_the_signs_and_presses() {
    let fill = Fill {
        rest: REST,
        lit: LIT,
        lit_off: LIT_OFF,
        pressed: PRESSED,
    };

    assert!(close(fill.shown(0.0, 1.0, 0.0), REST));
    assert!(close(fill.shown(1.0, 1.0, 0.0), LIT));
    assert!(close(fill.shown(1.0, 0.0, 0.0), LIT_OFF));
    assert!(close(fill.shown(0.0, 1.0, 1.0), PRESSED));
}

#[test]
fn a_label_lights_with_the_signs_and_rests_with_them_off() {
    let ink = Ink {
        rest: REST,
        lit: LIT,
        lit_off: REST,
    };

    assert!(close(ink.shown(1.0, 1.0), LIT));
    assert!(close(ink.shown(1.0, 0.0), REST));
    assert!(close(ink.shown(0.0, 1.0), REST));
}

#[test]
fn content_narrower_than_the_least_width_is_centred_on_a_device_pixel() {
    let scale = Scale::new(1.5);

    let offset = centre_offset(scale, 64.0, 31.0);

    assert!(scale.is_whole(offset));
    assert!((offset - 16.666_666).abs() < 0.01);
    assert!(centre_offset(scale, 64.0, 80.0).abs() < f32::EPSILON);
}

/// What a face was last drawn with: its rise and press.
struct Seen(Rc<Cell<Option<(f32, f32)>>>);

impl Face for Seen {
    fn draw(&self, _renderer: &mut iced::Renderer, _bounds: iced::Rectangle, moment: Moment) {
        self.0.set(Some((moment.rise, moment.press)));
    }
}

/// The rise and press a part inside a control pinned pressed is drawn with, following that control
/// or not.
fn part_drawn_in_a_pressed_control(follows: bool) -> Option<(f32, f32)> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let look = look.with_motion(look.motion.reduced());
    let seen = Rc::new(Cell::new(None));
    let part = control(
        &look,
        widget::Space::new().width(10).height(10),
        Radius::Small,
        Ink::steady(REST),
    )
    .face(Seen(Rc::clone(&seen)))
    .enabled(true);
    let part = if follows { part.follows() } else { part.part() };
    let round = control(&look, part, Radius::Small, Ink::steady(REST))
        .on_press_maybe(Some("press"))
        .pin(Some(Pin::Pressed));
    let page: iced::Element<'_, &'static str> = round.into();
    let mut ui = Simulator::with_size(iced::Settings::default(), iced::Size::new(100.0, 100.0), page);
    let _ = ui.snapshot(&iced::Theme::Dark);
    seen.get()
}

#[test]
fn a_part_that_follows_is_drawn_pressed_with_the_control_round_it() {
    let (rise, press) = part_drawn_in_a_pressed_control(true).expect("the part was drawn");

    assert!((press - 1.0).abs() < 1e-6, "press {press}");
    assert!((rise - 1.0).abs() < 1e-6, "rise {rise}");
}

#[test]
fn a_part_that_does_not_follow_keeps_its_own_rest() {
    let (rise, press) = part_drawn_in_a_pressed_control(false).expect("the part was drawn");

    assert!(press.abs() < 1e-6 && rise.abs() < 1e-6, "rise {rise}, press {press}");
}
