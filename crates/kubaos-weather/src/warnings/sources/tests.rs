use super::*;

#[test]
fn a_zone_of_meteoalarms_countries_reads_its_feed_and_an_american_one_the_nws() {
    let Some(Source::MeteoAlarm(poland)) = of_zone("Europe/Warsaw") else {
        panic!("Poland reads MeteoAlarm");
    };

    assert_eq!(poland.code, "PL");
    assert_eq!(poland.service, "IMGW");
    assert_eq!(
        feed_url(&poland),
        "https://feeds.meteoalarm.org/feeds/meteoalarm-legacy-atom-poland"
    );
    assert_eq!(of_zone("America/New_York"), Some(Source::Nws));
    assert_eq!(of_zone("Pacific/Honolulu"), Some(Source::Nws));
    assert!(matches!(
        of_zone("Europe/London"),
        Some(Source::MeteoAlarm(Country {
            matched: Matched::Polygons,
            ..
        }))
    ));
}

#[test]
fn a_zone_with_no_source_reads_nothing() {
    assert_eq!(of_zone("Africa/Cairo"), None);
    assert_eq!(of_zone("Asia/Tokyo"), None);
    assert_eq!(of_zone("America/Toronto"), None);
    assert_eq!(of_zone("UTC"), None);
}

#[test]
fn every_zone_names_a_country_meteoalarm_serves() {
    for (zone, code) in ZONES {
        assert!(COUNTRIES.iter().any(|country| country.code == *code), "{zone}");
    }
}

#[test]
fn a_shared_countrys_second_service_is_named_by_its_sender() {
    let norway = COUNTRIES.iter().find(|country| country.code == "NO").expect("Norway");

    assert_eq!(service_of_sender(norway, "https://www.met.no"), "MET Norway");
    assert_eq!(service_of_sender(norway, "https://www.nve.no"), "NVE");
}

#[test]
fn the_nws_is_asked_for_a_point_to_four_places() {
    let url = nws_url(Point {
        latitude: 47.606_209,
        longitude: -122.332_071,
    });

    assert_eq!(url, "https://api.weather.gov/alerts/active?point=47.6062,-122.3321");
}
