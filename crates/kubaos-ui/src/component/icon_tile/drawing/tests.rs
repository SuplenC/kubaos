use iced::advanced::image;
use iced::advanced::svg;

use super::super::TileSize;
use super::Area;
use super::Drawing;
use super::Loaded;
use super::Source;
use super::laid;
use super::measure;
use super::place;
use crate::scale::Scale;

/// A drawing 100 a side holding `inside`.
fn drawing(inside: &str) -> Source {
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">{inside}</svg>"#);
    Source::Vector(svg::Handle::from_memory(svg.into_bytes()))
}

fn measured(source: &Source) -> Option<Drawing> {
    measure(&Loaded::load(source)?)
}

/// The box of the pixels `source` draws on a `size` tile at `scale`, half of one or more, as its
/// first column and row and the ones past its last; and the tile's side.
fn shown(source: &Source, size: TileSize, scale: Scale) -> ([usize; 4], usize) {
    let image::Handle::Rgba {
        width, height, pixels, ..
    } = laid(source, size, scale).expect("a tile")
    else {
        panic!("a laid icon is pixels");
    };
    assert_eq!(width, height);
    let across = width as usize;
    let mut found = [across, across, 0, 0];
    for (i, pixel) in pixels.chunks_exact(4).enumerate() {
        if pixel[3] >= 128 {
            let (x, y) = (i % across, i / across);
            found = [
                found[0].min(x),
                found[1].min(y),
                found[2].max(x + 1),
                found[3].max(y + 1),
            ];
        }
    }
    (found, across)
}

const PLATE: &str = r#"<rect x="10" y="10" width="80" height="80" rx="16"/>"#;
const SHADOWED: &str = r#"<rect x="10" y="14" width="80" height="84" rx="16" fill-opacity="0.3"/>
    <rect x="10" y="10" width="80" height="80" rx="16"/>"#;
const DISC: &str = r#"<circle cx="50" cy="50" r="20"/>"#;
const BAR: &str = r#"<rect x="5" y="40" width="90" height="30"/>"#;

#[test]
fn a_plate_is_a_square_its_solid_pixels_cover() {
    for (what, inside, plate) in [
        ("a plate", PLATE, true),
        ("a plate over its shadow", SHADOWED, true),
        ("a disc", DISC, false),
        ("a bar", BAR, false),
    ] {
        let found = measured(&drawing(inside)).expect(what);

        assert_eq!(found.plate, plate, "{what}: {found:?}");
    }
}

#[test]
fn a_plate_fills_the_tile_without_its_shadow() {
    for scale in Scale::SUPPORTED {
        for size in TileSize::ALL {
            for inside in [PLATE, SHADOWED] {
                let (found, side) = shown(&drawing(inside), size, scale);

                // The box is measured to a pixel of 256, which can soften a far edge's last pixel.
                assert_eq!(found[..2], [0, 0], "{scale:?} {size:?}");
                assert!(
                    found[2] + 1 >= side && found[3] + 1 >= side,
                    "{scale:?} {size:?}: {found:?} in {side}"
                );
            }
        }
    }
}

#[test]
fn a_shape_is_centred_four_inside_the_tile_whatever_its_margin() {
    for scale in Scale::SUPPORTED {
        for size in TileSize::ALL {
            let (found, side) = shown(&drawing(DISC), size, scale);

            let inset = [found[0], found[1], side - found[2], side - found[3]];
            let expected = scale.to_device(4.0);
            for edge in inset {
                assert!(
                    (f32::from(u16::try_from(edge).expect("small")) - expected).abs() <= 1.0,
                    "{scale:?} {size:?}: {found:?} in {side}"
                );
            }
        }
    }
}

#[test]
fn a_box_lands_on_whole_device_pixels_an_odd_one_before_it() {
    let drawing = Drawing {
        area: Area {
            x: 0.1,
            y: 0.3,
            width: 0.8,
            height: 0.39,
        },
        picture: (1.0, 1.0),
        plate: false,
    };

    let at = place(&drawing, 40.0, 4.0);

    // 32 across and 15.6, so 16, down: 4 before the one, 12 before the other.
    assert!((at.width - 40.0).abs() < 1e-3, "{at:?}");
    assert!((at.x + 0.1 * at.width - 4.0).abs() < 1e-3, "{at:?}");
    assert!((at.y + 0.3 * at.height - 12.0).abs() < 1e-3, "{at:?}");
    let odd = place(&drawing, 41.0, 4.0);
    assert!((odd.y + 0.3 * odd.height - 13.0).abs() < 1e-3, "{odd:?}");
}

#[test]
fn a_picture_is_placed_as_its_drawing_is() {
    // A 64 pixel square in the middle of 256: a quarter of the picture.
    let pixels: Vec<u8> = (0..256 * 256)
        .flat_map(|i| {
            let drawn = (96..160).contains(&(i % 256)) && (96..160).contains(&(i / 256));
            [255, 255, 255, if drawn { 255 } else { 0 }]
        })
        .collect();
    let source = Source::Raster(image::Handle::from_rgba(256, 256, pixels));

    assert!(measured(&source).expect("a drawing").plate);
    assert_eq!(shown(&source, TileSize::Md, Scale::X1), ([0, 0, 40, 40], 40));
}

#[test]
fn an_icon_that_cannot_be_read_or_draws_nothing_is_none() {
    for source in [
        Source::Vector(svg::Handle::from_memory(b"not a drawing".as_slice())),
        Source::Raster(image::Handle::from_bytes(b"not a picture".as_slice())),
        Source::Raster(image::Handle::from_path("/nonexistent/icon.png")),
        Source::Vector(svg::Handle::from_path("/nonexistent/icon.svg")),
        Source::Raster(image::Handle::from_rgba(8, 8, vec![0; 8 * 8 * 4])),
        drawing(""),
    ] {
        assert!(laid(&source, TileSize::Md, Scale::X1).is_none(), "{source:?}");
    }
}
