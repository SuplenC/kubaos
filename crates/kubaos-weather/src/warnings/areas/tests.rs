use super::*;
use crate::testing;

const KOSZALIN: Point = Point {
    latitude: 54.1944,
    longitude: 16.1722,
};
const WARSAW: Point = Point {
    latitude: 52.2297,
    longitude: 21.0122,
};

fn codes(kept: &[u8], point: Point) -> Vec<String> {
    containing(kept, point)
        .expect("the kept areas read")
        .into_iter()
        .map(|area| area.code)
        .collect()
}

#[test]
fn a_point_is_in_its_own_area_and_not_the_county_round_it() {
    let kept = compact(testing::AREAS).expect("areas");

    assert_eq!(codes(&kept, KOSZALIN), ["PL3261"]);
    assert_eq!(codes(&kept, WARSAW), ["PL1465"]);
    assert_eq!(
        codes(
            &kept,
            Point {
                latitude: 54.1,
                longitude: 16.0
            }
        ),
        ["PL3209"]
    );
}

#[test]
fn a_point_in_no_area_has_none() {
    let kept = compact(testing::AREAS).expect("areas");

    let cairo = Point {
        latitude: 30.0444,
        longitude: 31.2357,
    };

    assert!(codes(&kept, cairo).is_empty());
}

#[test]
fn an_area_keeps_its_country() {
    let kept = compact(testing::AREAS).expect("areas");

    let berlin = containing(
        &kept,
        Point {
            latitude: 52.52437,
            longitude: 13.41053,
        },
    )
    .expect("read");

    assert_eq!(
        berlin,
        [Area {
            code: "DE202".into(),
            country: "DE".into()
        }]
    );
}

#[test]
fn the_small_form_is_smaller_than_the_geojson() {
    let kept = compact(testing::AREAS).expect("areas");

    assert!(
        kept.len() * 3 < testing::AREAS.len(),
        "{} of {}",
        kept.len(),
        testing::AREAS.len()
    );
}

#[test]
fn kept_areas_cut_short_are_refused() {
    let kept = compact(testing::AREAS).expect("areas");

    assert!(containing(&kept[..kept.len() - 3], KOSZALIN).is_err());
    assert!(containing(b"something else", KOSZALIN).is_err());
}

#[test]
fn what_is_not_geojson_is_refused() {
    assert!(compact(b"<html></html>").is_err());
}

#[test]
fn the_hub_names_its_newest_file_of_areas_and_not_the_aliases() {
    let (url, name) = newest(testing::HUB).expect("a file");

    assert_eq!(
        url,
        "https://gitlab.com/meteoalarm-pm-group/documents/-/raw/master/MeteoAlarm_Geocodes_2026_11_13.json"
    );
    assert_eq!(name, "MeteoAlarm_Geocodes_2026_11_13.json");
}

#[test]
fn a_file_elsewhere_is_never_taken_from_the_hub() {
    let page = br#"<a href="https://example.com/MeteoAlarm_Geocodes_2030_01_01.json">Geocodes</a>"#;

    assert_eq!(newest(page), None);
}

#[test]
fn a_cap_polygon_holds_the_points_inside_it() {
    let square = [(50.0, 0.0), (50.0, 1.0), (51.0, 1.0), (51.0, 0.0)];

    assert!(ring_holds(
        &square,
        Point {
            latitude: 50.5,
            longitude: 0.5
        }
    ));
    assert!(!ring_holds(
        &square,
        Point {
            latitude: 52.0,
            longitude: 0.5
        }
    ));
}

#[test]
fn a_feature_that_is_no_polygon_is_left_out_and_the_rest_read() {
    let with_point = String::from_utf8(testing::AREAS.to_vec()).expect("text").replacen(
        "\"features\":[",
        "\"features\":[{\"type\":\"Feature\",\"properties\":{\"code\":\"XX001\",\"country\":\"XX\"},\
         \"geometry\":{\"type\":\"Point\",\"coordinates\":[16.0,54.0]}},\
         {\"type\":\"Feature\",\"properties\":{\"code\":\"XX002\",\"country\":\"XX\"},\
         \"geometry\":{\"type\":\"LineString\",\"coordinates\":[[16.0,54.0],[17.0,55.0]]}},",
        1,
    );

    let kept = compact(with_point.as_bytes()).expect("the areas read");

    let held = super::codes(&kept).expect("the kept areas read");
    assert!(!held.contains("XX001") && !held.contains("XX002"));
    assert!(held.contains("PL3261"));
    assert_eq!(codes(&kept, KOSZALIN), ["PL3261"]);
}

#[test]
fn the_codes_of_kept_areas_cut_short_are_refused() {
    let kept = compact(testing::AREAS).expect("areas");

    assert!(super::codes(&kept[..kept.len() / 2]).is_err());
    assert!(super::codes(b"something else").is_err());
}

#[test]
fn a_polygon_in_a_shape_that_does_not_read_fails_the_whole_file() {
    let with_altitude = String::from_utf8(testing::AREAS.to_vec()).expect("text").replacen(
        "\"features\":[",
        "\"features\":[{\"type\":\"Feature\",\"properties\":{\"code\":\"XX001\",\"country\":\"XX\"},\
         \"geometry\":{\"type\":\"Polygon\",\"coordinates\":[[[16.0,54.0,0.0],[17.0,54.0,0.0],\
         [17.0,55.0,0.0],[16.0,54.0,0.0]]]}},",
        1,
    );

    assert!(matches!(
        compact(with_altitude.as_bytes()),
        Err(AreasError::Shape(code)) if code == "XX001"
    ));
}

#[test]
fn a_file_with_no_area_left_fails() {
    let points = br#"{"type":"FeatureCollection","features":[{"type":"Feature",
        "properties":{"code":"XX001","country":"XX"},
        "geometry":{"type":"Point","coordinates":[16.0,54.0]}}]}"#;

    assert!(matches!(compact(points), Err(AreasError::Empty)));
}
