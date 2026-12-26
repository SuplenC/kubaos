use std::time;
use std::time::Instant;

use iced::Color;
use iced::Rectangle;
use iced::Renderer;
use iced::advanced::Renderer as _;
use iced::advanced::renderer;
use iced::advanced::renderer::Headless;

use super::Edge;
use super::Fade;
use super::Timing;
use super::group;
use super::mask;
use super::mask_sides;
use super::rounded;
use super::stops;
use crate::motion::Motion;
use crate::tokens::Duration;

const VIEW: Rectangle = Rectangle {
    x: 0.0,
    y: 0.0,
    width: 40.0,
    height: 100.0,
};

/// What each renderer there is draws on black, as RGBA rows 40 wide: the software one, and the
/// graphics card's where the machine has one.
fn drawn(draw: impl Fn(&mut Renderer)) -> Vec<Vec<u8>> {
    let drawn: Vec<_> = ["tiny-skia", "wgpu"]
        .into_iter()
        .filter_map(|backend| {
            let mut renderer = iced::futures::executor::block_on(<Renderer as Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(14.0),
                Some(backend),
            ))?;
            renderer.reset(VIEW);
            draw(&mut renderer);
            Some(renderer.screenshot(iced::Size::new(40, 100), 1.0, Color::BLACK))
        })
        .collect();
    assert!(!drawn.is_empty(), "no renderer");
    drawn
}

fn fill(renderer: &mut Renderer, bounds: Rectangle, colour: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            ..renderer::Quad::default()
        },
        colour,
    );
}

/// The middle pixel of row `y`.
fn row(rgba: &[u8], y: usize) -> [u8; 3] {
    let at = (y * 40 + 20) * 4;
    [rgba[at], rgba[at + 1], rgba[at + 2]]
}

fn near(drawn: [u8; 3], wanted: [u8; 3]) -> bool {
    drawn
        .iter()
        .zip(wanted)
        .all(|(drawn, wanted)| drawn.abs_diff(wanted) <= 2)
}

#[test]
fn a_group_fades_as_one_picture_so_nothing_shows_through_what_is_over_it() {
    let pictures = drawn(|renderer| {
        group(renderer, VIEW, 0.5, |renderer| {
            fill(renderer, VIEW, Color::from_rgb8(255, 0, 0));
            renderer.with_layer(VIEW, |renderer| fill(renderer, VIEW, Color::from_rgb8(0, 0, 255)));
        });
    });

    for rgba in pictures {
        assert!(near(row(&rgba, 50), [0, 0, 128]), "{:?}", row(&rgba, 50));
    }
}

#[test]
fn a_group_in_a_group_fades_by_both() {
    let pictures = drawn(|renderer| {
        group(renderer, VIEW, 0.5, |renderer| {
            group(renderer, VIEW, 0.5, |renderer| fill(renderer, VIEW, Color::WHITE));
        });
    });

    for rgba in pictures {
        assert!(near(row(&rgba, 50), [64, 64, 64]), "{:?}", row(&rgba, 50));
    }
}

#[test]
fn what_comes_after_a_group_is_drawn_whole_over_it() {
    let pictures = drawn(|renderer| {
        group(renderer, VIEW, 0.5, |renderer| fill(renderer, VIEW, Color::WHITE));
        let foot = Rectangle {
            y: 50.0,
            height: 50.0,
            ..VIEW
        };
        renderer.with_layer(foot, |renderer| fill(renderer, foot, Color::from_rgb8(0, 255, 0)));
    });

    for rgba in pictures {
        assert!(near(row(&rgba, 20), [128, 128, 128]), "{:?}", row(&rgba, 20));
        assert!(near(row(&rgba, 80), [0, 255, 0]), "{:?}", row(&rgba, 80));
    }
}

#[test]
fn a_mask_leaves_what_is_behind_it_and_fades_what_is_in_it() {
    let edge = |strength| Edge {
        clear: 20.0,
        over: 16.0,
        strength,
    };
    let pictures = drawn(|renderer| {
        fill(renderer, VIEW, Color::from_rgb8(0, 0, 200));
        mask(renderer, VIEW, &VIEW, edge(1.0), edge(0.0), |renderer| {
            fill(renderer, VIEW, Color::from_rgb8(200, 0, 0));
        });
    });

    for rgba in pictures {
        assert!(near(row(&rgba, 10), [0, 0, 200]), "{:?}", row(&rgba, 10));
        assert!(near(row(&rgba, 27), [94, 0, 106]), "{:?}", row(&rgba, 27));
        assert!(near(row(&rgba, 50), [200, 0, 0]), "{:?}", row(&rgba, 50));
        assert!(near(row(&rgba, 95), [200, 0, 0]), "{:?}", row(&rgba, 95));
    }
}

#[test]
fn a_side_mask_fades_the_start_and_the_end_and_leaves_the_rows_alike() {
    let edge = |strength| Edge {
        clear: 0.0,
        over: 16.0,
        strength,
    };
    let pictures = drawn(|renderer| {
        fill(renderer, VIEW, Color::from_rgb8(0, 0, 200));
        mask_sides(renderer, VIEW, &VIEW, edge(0.0), edge(1.0), |renderer| {
            fill(renderer, VIEW, Color::from_rgb8(200, 0, 0));
        });
    });

    for rgba in pictures {
        let pixel = |x: usize, y: usize| [0, 1, 2].map(|part| rgba[(y * 40 + x) * 4 + part]);
        assert!(near(pixel(0, 50), [200, 0, 0]), "{:?}", pixel(0, 50));
        assert!(near(pixel(31, 50), [106, 0, 94]), "{:?}", pixel(31, 50));
        assert!(near(pixel(39, 50), [6, 0, 194]), "{:?}", pixel(39, 50));
        assert_eq!(pixel(31, 0), pixel(31, 99));
    }
}

#[test]
fn a_rounded_cut_leaves_out_the_corners_and_keeps_the_rest_whole() {
    let pictures = drawn(|renderer| {
        rounded(renderer, VIEW, 12.0, |renderer| fill(renderer, VIEW, Color::WHITE));
    });

    for rgba in pictures {
        let pixel = |x: usize, y: usize| rgba[(y * 40 + x) * 4];
        for (x, y) in [(1, 1), (38, 1), (1, 98), (38, 98), (4, 99)] {
            assert_eq!(pixel(x, y), 0, "{x}, {y}");
        }
        for (x, y) in [(20, 0), (0, 50), (4, 96), (20, 50), (39, 50)] {
            assert_eq!(pixel(x, y), 255, "{x}, {y}");
        }
    }
}

#[test]
#[expect(clippy::float_cmp, reason = "The stops are sums of whole numbers.")]
fn a_view_too_short_for_both_fades_keeps_its_stops_in_order() {
    let edge = Edge {
        clear: 20.0,
        over: 16.0,
        strength: 1.0,
    };
    let short = Rectangle { height: 50.0, ..VIEW };

    let stops = stops(short.y, short.height, edge, edge);

    assert_eq!(stops.map(|(y, _)| y), [20.0, 36.0, 36.0, 36.0]);
}

#[test]
fn a_popover_comes_over_short_and_goes_over_micro() {
    let motion = Motion::default();
    let mut fade = Fade::new(Timing::POPOVER, false);
    let start = Instant::now();
    let after = |duration: Duration| start + time::Duration::from_millis(u64::from(duration.ms()));

    fade.to(true, motion, start);

    assert!(fade.value(motion, start) <= 0.0);
    assert!(fade.moving(motion, after(Duration::Micro)));
    assert!(fade.value(motion, after(Duration::Short)) >= 1.0);

    fade.to(false, motion, after(Duration::Short));

    let gone = after(Duration::Short) + time::Duration::from_millis(u64::from(Duration::Micro.ms()));
    assert!(!fade.moving(motion, gone));
    assert!(fade.value(motion, gone) <= 0.0);
}

#[test]
fn under_reduced_motion_it_comes_and_goes_at_once() {
    let motion = Motion::default().reduced();
    let mut fade = Fade::new(Timing::POPOVER, false);
    let start = Instant::now();

    fade.to(true, motion, start);

    assert!(fade.value(motion, start) >= 1.0);
    assert!(!fade.moving(motion, start));
}
