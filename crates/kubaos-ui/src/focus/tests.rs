use std::time::Duration;
use std::time::Instant;

use iced::Rectangle;

use super::CONTROL_BLURS;
use super::ContentGlow;
use super::Light;
use super::content_rings;
use super::glow;
use super::line_glow;
use super::rings;
use super::rings_at;
use crate::motion::Motion;
use crate::scale::Scale;
use crate::tokens;

const NEAR: f32 = tokens::FOCUS_NEAR as f32;
const FAR: f32 = tokens::FOCUS_FAR as f32;

#[test]
fn the_glow_starts_at_both_glows_opacities_together() {
    let at_tube = glow(0.0);

    let both = 1.0 - (1.0 - tokens::FOCUS_NEAR_OPACITY) * (1.0 - tokens::FOCUS_FAR_OPACITY);
    assert!((at_tube - both).abs() < 1e-6);
}

#[test]
fn the_glow_fades_out_to_nothing_at_its_reach() {
    let mut last = glow(0.0);
    for i in 1..=80 {
        let d = FAR * i as f32 / 80.0;
        let a = glow(d);
        assert!(a <= last, "the glow brightens at {d}");
        last = a;
    }

    assert!(glow(FAR).abs() < f32::EPSILON);
}

#[test]
fn past_the_near_reach_only_the_far_glow_shows() {
    let a = glow(NEAR);

    let far = tokens::FOCUS_FAR_OPACITY * (1.0 - NEAR / FAR).powi(2);
    assert!((a - far).abs() < 1e-6);
}

#[test]
fn the_glow_is_one_band_a_device_pixel_further_out_to_its_reach() {
    for scale in Scale::SUPPORTED {
        let drawn: Vec<(f32, f32)> = rings(scale).collect();

        let hairline = scale.hairline();
        assert_eq!(drawn.len(), (FAR * scale.factor()).round() as usize, "at {scale:?}");
        for (i, &(out, _)) in drawn.iter().enumerate() {
            assert!((out - hairline * (i + 1) as f32).abs() < 1e-4);
        }
    }
}

#[test]
fn the_bands_laid_over_one_another_make_the_glow() {
    for scale in Scale::SUPPORTED {
        let drawn: Vec<(f32, f32)> = rings(scale).collect();

        let hairline = scale.hairline();
        for i in 0..drawn.len() {
            let clear: f32 = drawn[i..].iter().map(|&(_, opacity)| 1.0 - opacity).product();
            let wanted = glow(hairline * (i as f32 + 0.5));
            assert!((1.0 - clear - wanted).abs() < 1e-5, "at {scale:?}, pixel {i}");
        }
    }
}

#[test]
fn a_control_shown_focused_is_lit_at_once() {
    let now = Instant::now();

    let light = Light::new(true, now);

    assert!((light.value(Motion::default(), now) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn focus_arriving_fades_in_and_never_strikes() {
    let now = Instant::now();
    let motion = Motion::default().stutter();
    let mut light = Light::new(false, now);

    light.to(true, motion, now);

    let mut last = 0.0;
    for ms in (10..200).step_by(10) {
        let at = light.value(motion, now + Duration::from_millis(ms));
        assert!(at >= last, "the light dims at {ms} ms");
        last = at;
    }
    assert!((light.value(motion, now + Duration::from_millis(200)) - 1.0).abs() < 1e-6);
    assert!(!light.moving(motion, now + Duration::from_millis(200)));
}

#[test]
fn with_the_stutter_off_focus_fades_in_the_same_way() {
    let now = Instant::now();
    let mut with = Light::new(false, now);
    let mut without = Light::new(false, now);

    with.to(true, Motion::default().stutter(), now);
    without.to(true, Motion::default().no_stutter(), now);

    for ms in [20, 60, 120] {
        let at = now + Duration::from_millis(ms);
        assert!((with.value(Motion::default(), at) - without.value(Motion::default(), at)).abs() < 1e-6);
    }
}

#[test]
fn reduced_motion_fades_focus_in() {
    let now = Instant::now();
    let motion = Motion::default().reduced();
    let mut light = Light::new(false, now);

    light.to(true, motion, now);

    let first = light.value(motion, now + Duration::from_millis(45));
    let second = light.value(motion, now + Duration::from_millis(75));
    assert!(first < second, "a fade only brightens");
}

#[test]
fn focus_leaving_fades_the_tube_out_from_where_it_was() {
    let now = Instant::now();
    let motion = Motion::default();
    let mut light = Light::new(true, now);

    light.to(false, motion, now);

    let half = light.value(motion, now + Duration::from_millis(50));
    assert!(half > 0.0 && half < 1.0);
    assert!(light.value(motion, now + Duration::from_millis(200)).abs() < 1e-6);
    assert!(!light.moving(motion, now + Duration::from_millis(200)));
}

#[test]
fn the_same_focus_again_restarts_nothing() {
    let now = Instant::now();
    let motion = Motion::default();
    let mut light = Light::new(false, now);
    light.to(true, motion, now);
    let later = now + Duration::from_millis(45);
    let before = light.value(motion, later);

    light.to(true, motion, later);

    assert!((light.value(motion, later) - before).abs() < f32::EPSILON);
}

#[test]
fn a_key_s_press_swells_the_glow_by_its_gain() {
    for scale in Scale::SUPPORTED {
        let pressed: Vec<(f32, f32)> = rings_at(scale, tokens::FOCUS_PRESSED_GLOW).collect();

        let hairline = scale.hairline();
        for i in 0..pressed.len() {
            let clear: f32 = pressed[i..].iter().map(|&(_, opacity)| 1.0 - opacity).product();
            let wanted = (glow(hairline * (i as f32 + 0.5)) * tokens::FOCUS_PRESSED_GLOW).min(1.0);
            assert!((1.0 - clear - wanted).abs() < 1e-5, "at {scale:?}, pixel {i}");
        }
    }
}

#[test]
fn lit_content_glows_as_far_as_its_reach_one_device_pixel_a_copy() {
    for scale in Scale::SUPPORTED {
        for which in [
            ContentGlow::Content,
            ContentGlow::Label,
            ContentGlow::Control,
            ContentGlow::Near,
        ] {
            let copies = content_rings(scale, which);

            let reach = match which {
                ContentGlow::Content => tokens::FOCUS_CONTENT_NEAR,
                ContentGlow::Label => tokens::FOCUS_LABEL_NEAR,
                ContentGlow::Control => tokens::FOCUS_FAR,
                ContentGlow::Near => tokens::FOCUS_NEAR,
            };
            assert_eq!(copies.len(), (f32::from(reach) * scale.factor()).ceil() as usize);
            assert!(copies.iter().all(|&(_, opacity)| (0.0..1.0).contains(&opacity)));
        }
    }
}

#[test]
fn lit_content_s_copies_give_its_glow_beside_a_straight_stroke() {
    for scale in Scale::SUPPORTED {
        let copies = content_rings(scale, ContentGlow::Content);

        let hairline = scale.hairline();
        for pixel in 0..copies.len() {
            let middle = pixel as f32 + 0.5;
            let clear: f32 = copies
                .iter()
                .enumerate()
                .flat_map(|(k, &(_, opacity))| {
                    let k = (k + 1) as f32;
                    [1.0, 1.0, 1.0]
                        .into_iter()
                        .filter(move |along| k * along + 1e-4 >= middle)
                        .map(move |_| 1.0 - opacity)
                })
                .product();
            let wanted = ContentGlow::Content.at(hairline * middle);
            assert!((1.0 - clear - wanted).abs() < 1e-4, "at {scale:?}, pixel {pixel}");
        }
    }
}

#[test]
fn a_thicker_line_glows_brighter() {
    let scale = Scale::SUPPORTED[0];
    let brightest = |width: f32| line_glow(scale, width, CONTROL_BLURS)[0].opacity;

    assert!(brightest(2.0) > 0.0);
    assert!(brightest(4.0) > brightest(2.0));
    assert!(brightest(4.0) < glow(0.0));
}

#[test]
fn a_line_lying_flat_glows_as_one_on_end_does_turned() {
    let on_end = Rectangle {
        x: 40.0,
        y: 8.0,
        width: 2.0,
        height: 90.0,
    };
    let turned = |line: Rectangle| Rectangle {
        x: line.y,
        y: line.x,
        width: line.height,
        height: line.width,
    };

    for ring in line_glow(Scale::SUPPORTED[0], on_end.width, CONTROL_BLURS) {
        assert_eq!(ring.around(turned(on_end)), turned(ring.around(on_end)));
    }
}
