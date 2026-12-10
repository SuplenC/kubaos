use iced::Color;

use super::Fill;
use super::Ink;
use super::centre_offset;
use super::rise;
use crate::scale::Scale;
use crate::tokens::Opacity;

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
