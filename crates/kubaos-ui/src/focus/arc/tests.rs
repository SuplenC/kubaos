use super::*;

fn arc(sweep: f32) -> Arc {
    Arc {
        centre: Point::ORIGIN,
        radius: 10.0,
        start: 0.0,
        sweep,
    }
}

#[test]
fn its_bands_laid_over_one_another_fall_as_a_blur_does() {
    for scale in Scale::SUPPORTED {
        let glow = ArcGlow::new(scale, 2.0);
        let spread = f32::from(tokens::FOCUS_CONTENT_NEAR);
        let step = glow.bands[0].0;

        for band in 0..glow.bands.len() {
            let clear: f32 = glow.bands[band..].iter().map(|(_, opacity)| 1.0 - opacity).product();
            let d = step * (band as f32 + 0.5) + 1.0;
            let wanted =
                tokens::FOCUS_CONTENT_GLOW * 2.0 / (spread * TAU.sqrt()) * (-d * d / (2.0 * spread * spread)).exp();
            assert!((1.0 - clear - wanted).abs() < 1e-4, "band {band} at {scale:?}");
        }
    }
}

#[test]
fn it_is_shorter_at_its_ends_but_closes_round_a_whole_circle() {
    let part = arc(TAU / 2.0).shorter(3.0).map(|arc| arc.sweep);
    let whole = arc(TAU).shorter(3.0).map(|arc| arc.sweep);

    assert!(part.is_some_and(|sweep| (sweep - (TAU / 2.0 - 0.6)).abs() < 1e-4));
    assert!(whole.is_some_and(|sweep| (sweep - TAU).abs() < 1e-4));
    assert_eq!(arc(0.1).shorter(3.0), None);
}
