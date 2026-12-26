use std::fs;

use super::*;
use crate::places::Role;
use crate::testing;
use crate::testing::FakeFetch;
use crate::testing::at;

const FEED: &str = "https://feeds.meteoalarm.org/feeds/meteoalarm-legacy-atom-poland";
const DOCUMENT: &str = "https://feeds.meteoalarm.org/api/v1/warnings/feeds-poland/";
const FILE: &str = "https://gitlab.com/meteoalarm-pm-group/documents/";

fn place(name: &str, zone: &str, latitude: f64, longitude: f64) -> Place {
    Place {
        role: Role::Home,
        name: name.into(),
        country: String::new(),
        zone: zone.into(),
        point: Point { latitude, longitude },
    }
}

fn koszalin() -> Place {
    place("Koszalin", "Europe/Warsaw", 54.1944, 16.1722)
}

/// 03:00 in Koszalin, in the fog.
fn night() -> i64 {
    at("2026-12-26T02:00:00Z")
}

fn meteoalarm() -> FakeFetch {
    let fetch = FakeFetch::default();
    fetch
        .answer(sources::HUB, testing::HUB)
        .answer(FILE, testing::AREAS)
        .answer(FEED, testing::FEED_POLAND)
        .answer(DOCUMENT, testing::CAP_POLAND);
    fetch
}

/// MeteoAlarm with the fog over Koszalin lasting the year, so a read weeks on still needs the
/// areas.
fn lasting() -> FakeFetch {
    let fetch = meteoalarm();
    let feed = String::from_utf8(testing::FEED_POLAND.to_vec()).expect("text").replace(
        "<cap:expires>2026-12-26T11:00:00+00:00",
        "<cap:expires>2027-12-26T11:00:00+00:00",
    );
    fetch.answer(FEED, feed.into_bytes());
    fetch
}

fn watching(place: &Place) -> Watcher {
    let mut watcher = Watcher::default();
    watcher.set_on(true);
    watcher.watch(Target::of(place));
    watcher
}

fn read(watcher: &mut Watcher, fetch: &FakeFetch, cache: &std::path::Path, now: i64) {
    let job = watcher.job(now, Some(cache.to_owned()), "en").expect("a read is due");
    watcher.finished(job.run(fetch), now);
}

#[test]
fn a_watched_city_is_read_at_once_and_its_warning_told() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());

    assert_eq!(watcher.told(&koszalin(), night()), Told::Checking);
    read(&mut watcher, &fetch, dir.path(), night());

    let Told::Read(Some(warning)) = watcher.told(&koszalin(), night()) else {
        panic!("a warning is told");
    };
    assert_eq!(warning.event, "Yellow Fog warning");
    assert_eq!(warning.service, "IMGW");
    assert_eq!(warning.level, Some(2));
}

#[test]
fn the_areas_are_read_once_and_kept_small() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());

    read(&mut watcher, &fetch, dir.path(), night());
    read(&mut watcher, &fetch, dir.path(), night() + EVERY);

    let asked = fetch.asked();
    assert_eq!(asked.iter().filter(|url| url.starts_with(sources::HUB)).count(), 1);
    assert_eq!(asked.iter().filter(|url| url.starts_with(FILE)).count(), 1);
    assert_eq!(asked.iter().filter(|url| url.starts_with(FEED)).count(), 2);
    assert_eq!(
        asked.iter().filter(|url| url.starts_with(DOCUMENT)).count(),
        1,
        "a document is read once"
    );
    let kept = fs::read(dir.path().join(cache::AREAS_FILE)).expect("the areas are kept");
    assert!(kept.len() < testing::AREAS.len());
}

#[test]
fn the_hub_is_asked_again_after_a_week_and_a_newer_file_read() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = lasting();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());

    read(&mut watcher, &fetch, dir.path(), night() + HUB_EVERY);
    let newer = String::from_utf8(testing::HUB.to_vec())
        .expect("text")
        .replace("2026_11_13.json", "2027_02_01.json");
    fetch.answer(sources::HUB, newer.into_bytes());
    read(&mut watcher, &fetch, dir.path(), night() + 2 * HUB_EVERY);

    let asked = fetch.asked();
    assert_eq!(asked.iter().filter(|url| url.starts_with(sources::HUB)).count(), 3);
    assert_eq!(asked.iter().filter(|url| url.starts_with(FILE)).count(), 2);
    let (_, kept) = cache::areas(dir.path()).expect("kept");
    assert_eq!(kept.name, "MeteoAlarm_Geocodes_2027_02_01.json");
}

fn gdansk() -> Place {
    place("Gdańsk", "Europe/Warsaw", 54.352, 18.6466)
}

#[test]
fn a_city_clear_of_every_warning_in_force_is_told_none() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&gdansk());

    read(&mut watcher, &fetch, dir.path(), night());

    assert_eq!(
        watcher.told(&gdansk(), night()),
        Told::Read(None),
        "the fog is over Koszalin"
    );
}

#[test]
fn a_warning_in_force_that_cannot_be_placed_says_its_warnings_cannot_be_read() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let morning = at("2026-12-25T10:00:00Z");
    let mut watcher = watching(&gdansk());

    read(&mut watcher, &fetch, dir.path(), morning);

    assert_eq!(
        watcher.told(&gdansk(), morning),
        Told::NoSource,
        "the snow's area isn't in the cut file, so it may be Gdańsk's"
    );
}

#[test]
fn warnings_given_by_polygons_need_no_areas() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = FakeFetch::default();
    fetch.answer(
        "https://feeds.meteoalarm.org/feeds/meteoalarm-legacy-atom-latvia",
        testing::FEED_LATVIA,
    );
    fetch.answer(
        "https://feeds.meteoalarm.org/api/v1/warnings/feeds-latvia/",
        testing::CAP_POLAND,
    );
    let riga = place("Riga", "Europe/Riga", 56.9754, 24.1285);
    let mut watcher = watching(&riga);

    read(&mut watcher, &fetch, dir.path(), night());

    let Told::Read(Some(warning)) = watcher.told(&riga, night()) else {
        panic!("Riga's fog is told");
    };
    assert_eq!(warning.service, "LVĢMC");
    assert!(
        !fetch
            .asked()
            .iter()
            .any(|url| url.starts_with(sources::HUB) || url.starts_with(FILE))
    );
}

#[test]
fn a_city_with_no_source_is_told_so_and_never_read() {
    let cairo = place("Cairo", "Africa/Cairo", 30.0444, 31.2357);
    let mut watcher = watching(&cairo);

    assert_eq!(watcher.told(&cairo, night()), Told::NoSource);
    assert!(watcher.job(night(), None, "en").is_none());
}

#[test]
fn nothing_is_read_while_nothing_is_watched_or_the_warnings_are_off() {
    let mut watcher = watching(&koszalin());
    watcher.watch(None);

    assert!(watcher.job(night(), None, "en").is_none());
    watcher.watch(Target::of(&koszalin()));
    watcher.set_on(false);
    assert!(watcher.job(night(), None, "en").is_none());
    assert_eq!(watcher.told(&koszalin(), night()), Told::Off);
}

#[test]
fn a_shown_warning_is_read_again_within_five_minutes() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());

    assert_eq!(watcher.due(night()), Some(night() + EVERY));
    assert!(watcher.job(night() + EVERY - 1, None, "en").is_none());
    assert!(watcher.job(night() + EVERY, None, "en").is_some());
}

#[test]
fn a_warning_not_read_again_for_ten_minutes_is_no_longer_shown_and_the_card_says_so() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    fetch.offline(FEED);

    read(&mut watcher, &fetch, dir.path(), night() + EVERY);
    let soon = watcher.told(&koszalin(), night() + EVERY);
    let later = watcher.told(&koszalin(), night() + STALE + 1);

    assert!(matches!(soon, Told::Read(Some(_))), "still within ten minutes");
    assert_eq!(later, Told::Unreachable);
    assert_eq!(watcher.due(night() + EVERY), Some(night() + EVERY + RETRY));
    assert_eq!(watcher.next_change(night() + EVERY), Some(night() + STALE + 1));
}

#[test]
fn a_city_watched_again_after_a_while_waits_for_its_read() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    fetch.offline(FEED);
    read(&mut watcher, &fetch, dir.path(), night());
    assert_eq!(watcher.told(&koszalin(), night()), Told::Unreachable);

    watcher.watch(None);
    watcher.watch(Target::of(&koszalin()));

    assert_eq!(watcher.told(&koszalin(), night()), Told::Checking);
}

#[test]
fn a_city_watched_again_within_ten_minutes_shows_its_warning_at_once() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    watcher.watch(None);

    watcher.watch(Target::of(&koszalin()));
    let later = night() + STALE - MINUTE;

    assert!(matches!(watcher.told(&koszalin(), later), Told::Read(Some(_))));
    assert_eq!(watcher.due(later), Some(night() + EVERY), "and is read again when due");
}

#[test]
fn offline_with_no_areas_kept_the_warnings_cannot_be_reached() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = FakeFetch::default();
    let mut watcher = watching(&koszalin());

    read(&mut watcher, &fetch, dir.path(), night());

    assert_eq!(watcher.told(&koszalin(), night()), Told::Unreachable);
}

#[test]
fn the_kept_areas_stand_when_the_hub_cannot_be_reached() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = lasting();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    fetch.offline(sources::HUB);

    read(&mut watcher, &fetch, dir.path(), night() + HUB_EVERY);

    assert!(
        matches!(watcher.told(&koszalin(), night() + HUB_EVERY), Told::Read(Some(_))),
        "read from the areas kept"
    );
    let (_, kept) = cache::areas(dir.path()).expect("kept");
    assert_eq!(kept.checked_at, night() + HUB_RETRY, "asked again in an hour");
}

#[test]
fn a_feed_that_does_not_read_is_a_failed_read() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    fetch.answer(FEED, b"<html>Maintenance</html>".to_vec());
    let mut watcher = watching(&koszalin());

    read(&mut watcher, &fetch, dir.path(), night());

    assert_eq!(watcher.told(&koszalin(), night()), Told::Unreachable);
}

#[test]
fn an_american_city_reads_the_nws_at_its_point() {
    let fetch = FakeFetch::default();
    fetch.answer(sources::NWS, testing::NWS_SEATTLE);
    let seattle = place("Seattle", "America/Los_Angeles", 47.6062, -122.3321);
    let mut watcher = watching(&seattle);
    let now = at("2026-12-26T13:00:00Z");

    let job = watcher.job(now, None, "en").expect("due");
    watcher.finished(job.run(&fetch), now);

    let Told::Read(Some(warning)) = watcher.told(&seattle, now) else {
        panic!("a warning is told");
    };
    assert_eq!(warning.event, "Coastal Flood Warning");
    assert_eq!(
        fetch.asked(),
        ["https://api.weather.gov/alerts/active?point=47.6062,-122.3321"]
    );
}
