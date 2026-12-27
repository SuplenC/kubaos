use super::Axis;
use super::Field;
use super::Layer;
use super::normal;
use super::shade;

/// A layer of black at `opacity`, `y` down, with a blur of `blur`, in device pixels.
fn layer(opacity: f32, y: f32, blur: f32) -> Layer {
    Layer {
        colour: [0.0, 0.0, 0.0, opacity],
        x: 0.0,
        y,
        sigma: blur / 2.0,
    }
}

/// The shadow at `at` of a box `size` large with corners `corner`, summed over the box a quarter
/// of a pixel at a time: slow, and plainly a Gaussian blur.
fn summed(at: (f32, f32), size: (f32, f32), corner: f32, sigma: f32) -> f32 {
    let step = 0.25;
    let mut total = 0.0;
    for column in 0..(size.0 / step) as usize {
        let u = (column as f32 + 0.5) * step;
        for row in 0..(size.1 / step) as usize {
            let v = (row as f32 + 0.5) * step;
            let nearest = (u.clamp(corner, size.0 - corner), v.clamp(corner, size.1 - corner));
            if (u - nearest.0).hypot(v - nearest.1) > corner {
                continue;
            }
            let squared = (at.0 - u).powi(2) + (at.1 - v).powi(2);
            total += (-squared / (2.0 * sigma * sigma)).exp();
        }
    }
    total * step * step / (std::f32::consts::TAU * sigma * sigma)
}

#[test]
fn the_normal_distribution_is_a_half_at_its_middle_and_falls_away_symmetrically() {
    assert!((normal(0.0) - 0.5).abs() < 1e-6);
    assert!((normal(1.0) - 0.841_344_7).abs() < 1e-6);
    assert!((normal(-1.0) + normal(1.0) - 1.0).abs() < 1e-6);
}

#[test]
fn a_shadow_is_the_box_blurred_by_a_gaussian_round_its_corners_too() {
    let corner = 12.0;
    let layer = layer(1.0, 16.0, 64.0);
    let offsets = [(layer.x, layer.sigma), (0.0, layer.sigma)];
    let width = Axis::new(48, corner, &offsets);
    let height = Axis::new(48, corner, &[(layer.y, layer.sigma), (0.0, layer.sigma)]);
    let field = Field::new(&layer, width, height, corner);

    for (column, row) in [(10, 10), (40, 120), (width.before - 4, height.before + 60), (150, 150)] {
        let at = (
            column as f32 - width.before as f32 + 0.5,
            row as f32 - height.before as f32 + 0.5 - layer.y,
        );
        let expected = summed(at, (48.0, 48.0), corner, layer.sigma);

        let got = field.at(column, row);

        assert!(
            (got - expected).abs() < 2e-3,
            "at {column}, {row}: {got} against {expected}"
        );
    }
}

#[test]
fn a_small_part_casts_a_lighter_shadow_than_a_large_one_under_the_same_blur() {
    let tooltip = summed((24.0, 52.0), (48.0, 48.0), 12.0, 32.0);
    let dialog = summed((240.0, 324.0), (480.0, 320.0), 12.0, 32.0);

    assert!(tooltip < dialog * 0.6, "{tooltip} against {dialog}");
}

#[test]
fn a_long_part_stretches_the_middle_of_its_picture() {
    let layers = [layer(0.24, 0.0, 4.0), layer(0.28, 8.0, 32.0)];
    let offsets = |along_y: bool| layers.map(|l| (if along_y { l.y } else { l.x }, l.sigma));
    let long = Axis::new(400, 12.0, &offsets(false));
    let height = Axis::new(48, 12.0, &offsets(true));
    let whole = Axis {
        length: 400,
        flat: None,
        ..long
    };

    let stretched = shade(long, height, 12.0, &layers);
    let drawn_whole = shade(whole, height, 12.0, &layers);

    let flat = long.flat.expect("a 400 px part has a middle to stretch");
    let at = (long.before + flat) as usize;
    for row in 0..height.total() as usize {
        let template = &stretched[(row * long.total() as usize + at) * 4..][..4];
        for column in [at, at + 100, at + 300 - flat as usize] {
            let real = &drawn_whole[(row * whole.total() as usize + column) * 4..][..4];
            assert_eq!(template, real, "row {row}, column {column}");
        }
    }
}

#[test]
fn nothing_is_cast_under_the_part() {
    let layers = [layer(0.7, 0.0, 4.0), layer(0.8, 16.0, 64.0)];
    let width = Axis::new(48, 12.0, &layers.map(|l| (l.x, l.sigma)));
    let height = Axis::new(48, 12.0, &layers.map(|l| (l.y, l.sigma)));

    let picture = shade(width, height, 12.0, &layers);

    let middle = ((height.before + 24) * width.total() + width.before + 24) as usize * 4;
    assert_eq!(picture[middle + 3], 0);
}
