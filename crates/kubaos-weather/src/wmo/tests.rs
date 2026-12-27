use super::*;

/// Every code Open-Meteo's documentation lists, with the weather and hail it is drawn as.
const DOCUMENTED: [(u8, Sky, Hail); 28] = [
    (0, Sky::Clear, Hail::None),
    (1, Sky::Fair, Hail::None),
    (2, Sky::Partly, Hail::None),
    (3, Sky::Overcast, Hail::None),
    (45, Sky::Fog, Hail::None),
    (48, Sky::Fog, Hail::None),
    (51, Sky::Rain, Hail::None),
    (53, Sky::Rain, Hail::None),
    (55, Sky::Rain, Hail::None),
    (56, Sky::Rain, Hail::None),
    (57, Sky::Rain, Hail::None),
    (61, Sky::Rain, Hail::None),
    (63, Sky::Rain, Hail::None),
    (65, Sky::Rain, Hail::None),
    (66, Sky::Rain, Hail::None),
    (67, Sky::Rain, Hail::None),
    (71, Sky::Snow, Hail::None),
    (73, Sky::Snow, Hail::None),
    (75, Sky::Snow, Hail::None),
    (77, Sky::Snow, Hail::None),
    (80, Sky::Rain, Hail::None),
    (81, Sky::Rain, Hail::None),
    (82, Sky::Rain, Hail::None),
    (85, Sky::Snow, Hail::None),
    (86, Sky::Snow, Hail::None),
    (95, Sky::Thunderstorm, Hail::None),
    (96, Sky::Hail, Hail::Slight),
    (99, Sky::Hail, Hail::Heavy),
];

#[test]
fn every_code_the_service_documents_has_its_weather() {
    for (code, sky, hail) in DOCUMENTED {
        assert_eq!(weather(code), (sky, hail), "code {code}");
    }
}

#[test]
fn hail_comes_only_with_the_hail_weather() {
    for code in 0..=99 {
        let (sky, hail) = weather(code);

        assert_eq!(hail != Hail::None, sky == Sky::Hail, "code {code}");
    }
}

#[test]
fn a_code_past_the_table_is_a_clear_sky() {
    assert_eq!(weather(100), (Sky::Clear, Hail::None));
}
