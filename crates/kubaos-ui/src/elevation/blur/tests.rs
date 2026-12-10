use iced::Rectangle;

use super::Pixels;
use super::kernel;
use super::mirrored;
use super::saturated;
use super::through;

#[test]
fn a_blur_s_weights_add_up_to_one() {
    let weights = kernel(2.9);

    let total = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();

    assert!((total - 1.0).abs() < 1e-5);
}

#[test]
fn a_line_mirrors_back_in_at_both_ends_repeating_the_edge() {
    let folded: Vec<usize> = (-3..8).map(|at| mirrored(at, 5)).collect();

    assert_eq!(folded, [2, 1, 0, 0, 1, 2, 3, 4, 4, 3, 2]);
}

#[test]
fn a_grey_stays_grey_however_colourful_it_is_made() {
    let [r, g, b] = saturated([128.0, 128.0, 128.0], 1.4);

    for channel in [r, g, b] {
        assert!((channel - 128.0).abs() < 1e-3);
    }
}

#[test]
fn a_colour_moves_away_from_its_grey() {
    let [r, g, _] = saturated([200.0, 100.0, 100.0], 1.4);

    assert!(r > 200.0);
    assert!(g < 100.0);
}

#[test]
fn a_picture_of_one_colour_blurs_to_that_colour() {
    let rgba: Vec<u8> = [40, 90, 160, 255].repeat(64 * 48);
    let picture = Pixels {
        width: 64,
        height: 48,
        rgba: &rgba,
    };
    let covers = Rectangle::new(iced::Point::ORIGIN, iced::Size::new(640.0, 480.0));
    let glass = Rectangle::new(iced::Point::new(100.0, 60.0), iced::Size::new(240.0, 120.0));

    let blurred = through(picture, covers, glass, None);

    assert_eq!((blurred.width, blurred.height), (24, 12));
    let grey = 0.213 * 40.0 + 0.715 * 90.0 + 0.072 * 160.0;
    let expected = [40.0, 90.0, 160.0].map(|channel: f32| (grey + (channel - grey) * 1.4).round());
    for pixel in blurred.rgba.chunks_exact(4) {
        assert_eq!(pixel, [expected[0] as u8, expected[1] as u8, expected[2] as u8, 255]);
    }
}

#[test]
fn a_cell_averages_every_pixel_under_it() {
    let rgba: Vec<u8> = (0..480 * 240)
        .flat_map(|at| {
            if at % 2 == 0 {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            }
        })
        .collect();
    let picture = Pixels {
        width: 480,
        height: 240,
        rgba: &rgba,
    };
    let covers = Rectangle::new(iced::Point::ORIGIN, iced::Size::new(480.0, 240.0));
    let glass = Rectangle::new(iced::Point::new(80.0, 40.0), iced::Size::new(240.0, 120.0));

    let blurred = through(picture, covers, glass, None);

    for pixel in blurred.rgba.chunks_exact(4) {
        assert!(pixel[..3].iter().all(|channel| channel.abs_diff(128) <= 1), "{pixel:?}");
    }
}

#[test]
fn a_picture_seen_under_a_scrim_is_dimmed_before_it_is_saturated() {
    let rgba: Vec<u8> = [200, 200, 200, 255].repeat(64 * 48);
    let picture = Pixels {
        width: 64,
        height: 48,
        rgba: &rgba,
    };
    let covers = Rectangle::new(iced::Point::ORIGIN, iced::Size::new(640.0, 480.0));
    let glass = Rectangle::new(iced::Point::new(100.0, 60.0), iced::Size::new(240.0, 120.0));
    let black_half = iced::Color::from_rgba(0.0, 0.0, 0.0, 0.5);

    let blurred = through(picture, covers, glass, Some(black_half));

    for pixel in blurred.rgba.chunks_exact(4) {
        assert_eq!(pixel, [100, 100, 100, 255]);
    }
}
