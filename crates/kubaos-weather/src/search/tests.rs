use super::*;
use crate::testing;
use crate::testing::FakeFetch;

#[test]
fn the_search_names_each_place_with_its_region_and_country() {
    let found = read(testing::GEOCODE_BER).expect("reads");

    assert_eq!(found.len(), 3);
    assert_eq!(
        (
            found[0].name.as_str(),
            found[0].region.as_str(),
            found[0].country.as_str()
        ),
        ("Berlin", "State of Berlin", "Germany")
    );
    assert_eq!(found[1].region, "New Hampshire");
    assert_eq!(found[1].zone, "America/New_York");
}

#[test]
fn an_answer_with_no_results_finds_nothing() {
    assert_eq!(read(testing::GEOCODE_NONE).expect("reads"), []);
}

#[test]
fn a_zones_city_is_the_one_in_that_zone_before_a_bigger_one_elsewhere() {
    let found = read(testing::GEOCODE_BER).expect("reads");

    let picked = pick_in_zone(found.clone(), "America/New_York").expect("one");
    let elsewhere = pick_in_zone(found, "Asia/Tokyo").expect("one");

    assert_eq!(picked.region, "New Hampshire");
    assert_eq!(elsewhere.region, "State of Berlin");
}

#[test]
fn a_search_with_no_network_says_so() {
    let fetch = FakeFetch::default();

    let err = search(&fetch, "ber", MENU_COUNT).expect_err("no network");

    assert!(matches!(err, SearchError::Fetch(_)));
}

#[test]
fn the_search_asks_for_the_words_escaped() {
    let fetch = FakeFetch::default();
    fetch.answer(crate::fetch::SEARCH, testing::GEOCODE_NONE);

    let found = in_zone(&fetch, "São Paulo", "America/Sao_Paulo").expect("asked");

    assert_eq!(found, None);
    let asked = fetch.asked();
    assert!(
        asked[0].contains("name=S%C3%A3o%20Paulo&count=10&language="),
        "{asked:?}"
    );
}
