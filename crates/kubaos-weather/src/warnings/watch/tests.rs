use std::fs;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicI64;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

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

/// Watches `place`, with no time passing while a read runs.
fn watching(place: &Place) -> Watcher {
    let mut watcher = Watcher::default();
    watcher.set_on(true);
    watcher.set_ticks(Ticks::new(|| 0));
    watcher.watch(Target::of(place));
    watcher
}

/// Runs the read due at `now` as the service does: the areas it found due are refreshed after it
/// has answered.
fn read(watcher: &mut Watcher, fetch: &FakeFetch, cache: &std::path::Path, now: i64) {
    let job = watcher.job(now, Some(cache.to_owned()), "en").expect("a read is due");
    let mut outcome = job.run(fetch);
    let areas_due = outcome.areas_due.take();
    watcher.finished(outcome, now);
    if let Some(areas) = areas_due {
        areas.refresh(fetch);
    }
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

/// The fog over Koszalin ends at 11:00 UTC.
fn fog_ends() -> i64 {
    at("2026-12-26T11:00:00Z")
}

#[test]
fn a_warning_past_its_end_leaves_the_card_and_a_read_is_due_then() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    let just_before = fog_ends() - 2 * MINUTE;
    read(&mut watcher, &fetch, dir.path(), just_before);

    assert!(matches!(watcher.told(&koszalin(), just_before), Told::Read(Some(_))));
    assert_eq!(
        watcher.due(just_before),
        Some(fog_ends()),
        "due at the end, before five minutes"
    );
    assert_eq!(watcher.next_change(just_before), Some(fog_ends()));
    assert_eq!(
        watcher.told(&koszalin(), fog_ends()),
        Told::Checking,
        "what is in force now waits for the read due at the end"
    );
}

#[test]
fn a_warning_that_ended_with_the_read_due_then_failed_is_out_of_reach() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    let just_before = fog_ends() - 2 * MINUTE;
    read(&mut watcher, &fetch, dir.path(), just_before);
    fetch.offline(FEED);

    read(&mut watcher, &fetch, dir.path(), fog_ends());

    assert_eq!(watcher.told(&koszalin(), fog_ends()), Told::Unreachable);
    assert_eq!(watcher.told(&koszalin(), fog_ends() + 5 * MINUTE), Told::Unreachable);
}

#[test]
fn a_read_counts_its_age_from_when_its_feed_was_asked() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    let job = watcher.job(night(), Some(dir.path().to_owned()), "en").expect("due");
    let outcome = job.run(&fetch);

    watcher.finished(outcome, night() + 4 * MINUTE);

    assert_eq!(watcher.due(night() + 4 * MINUTE), Some(night() + EVERY));
    assert!(matches!(
        watcher.told(&koszalin(), night() + STALE),
        Told::Read(Some(_))
    ));
    assert_eq!(watcher.told(&koszalin(), night() + STALE + 1), Told::Checking);
}

#[test]
fn a_read_stamped_after_now_is_not_told_and_a_read_is_due_at_once() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    let stepped_back = night() - 60 * MINUTE;

    assert_eq!(watcher.told(&koszalin(), stepped_back), Told::Checking);
    assert_eq!(watcher.due(stepped_back), Some(stepped_back));
}

#[test]
fn a_failure_stamped_after_now_does_not_hold_the_next_read_back() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    fetch.offline(FEED);
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    let stepped_back = night() - 60 * MINUTE;

    assert_eq!(watcher.due(stepped_back), Some(stepped_back));
}

/// Gdańsk on the morning of the 25th, when the snow is in force over an area the cut file lacks.
fn morning() -> i64 {
    at("2026-12-25T10:00:00Z")
}

#[test]
fn a_kept_answer_that_the_warnings_cannot_be_placed_goes_stale_too() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&gdansk());
    read(&mut watcher, &fetch, dir.path(), morning());
    assert_eq!(watcher.told(&gdansk(), morning() + STALE), Told::NoSource);

    assert_eq!(watcher.told(&gdansk(), morning() + STALE + 1), Told::Checking);
    fetch.offline(FEED);
    read(&mut watcher, &fetch, dir.path(), morning() + STALE + 1);
    assert_eq!(watcher.told(&gdansk(), morning() + STALE + 1), Told::Unreachable);
}

/// The Polish feed with a second warning over Koszalin: the snow, moved there and lasting the
/// night.
fn two_over_koszalin() -> FakeFetch {
    let fetch = meteoalarm();
    let feed = String::from_utf8(testing::FEED_POLAND.to_vec())
        .expect("text")
        .replace("<value>PL2461</value>", "<value>PL3261</value>")
        .replace("EMMA_ID:PL2461", "EMMA_ID:PL3261")
        .replace(
            "<cap:expires>2026-12-25T13:00:00+00:00",
            "<cap:expires>2026-12-26T20:00:00+00:00",
        );
    fetch.answer(FEED, feed.into_bytes());
    fetch
}

const FOG_DOCUMENT: &str = "https://feeds.meteoalarm.org/api/v1/warnings/feeds-poland/e0d74568";

#[test]
fn a_document_that_cannot_be_read_leaves_the_other_warnings_shown_and_is_asked_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = two_over_koszalin();
    fetch.offline(FOG_DOCUMENT);
    let mut watcher = watching(&koszalin());

    read(&mut watcher, &fetch, dir.path(), night());
    read(&mut watcher, &fetch, dir.path(), night() + EVERY);

    assert!(matches!(
        watcher.told(&koszalin(), night() + EVERY),
        Told::Read(Some(_))
    ));
    let asked = fetch.asked();
    assert_eq!(asked.iter().filter(|url| url.starts_with(FOG_DOCUMENT)).count(), 2);
    assert_eq!(
        asked
            .iter()
            .filter(|url| url.starts_with(DOCUMENT) && !url.starts_with(FOG_DOCUMENT))
            .count(),
        1,
        "the one that read is kept"
    );
}

#[test]
fn a_document_that_cannot_be_read_with_nothing_else_to_show_is_a_failed_read() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    fetch.offline(FOG_DOCUMENT);
    let mut watcher = watching(&koszalin());

    read(&mut watcher, &fetch, dir.path(), night());

    assert_eq!(watcher.told(&koszalin(), night()), Told::Unreachable);
}

/// The Polish feed with the fog over Koszalin given by a polygon round the town instead of its
/// area, and in force from midnight, beside the snow given by an area.
fn fog_by_polygon() -> FakeFetch {
    let fetch = meteoalarm();
    let feed = String::from_utf8(testing::FEED_POLAND.to_vec())
        .expect("text")
        .replacen(
            "<cap:geocode>\n      <valueName>EMMA_ID</valueName>\n      <value>PL3261</value>\n    </cap:geocode>",
            "<cap:polygon>54.0,16.0 54.4,16.0 54.4,16.4 54.0,16.4 54.0,16.0</cap:polygon>",
            1,
        )
        .replacen(
            "https://meteoalarm.org?geocode=EMMA_ID:PL3261",
            "https://meteoalarm.org",
            1,
        )
        .replacen(
            "<cap:onset>2026-12-25T23:00:00+00:00",
            "<cap:onset>2026-12-25T00:00:00+00:00",
            1,
        );
    fetch.answer(FEED, feed.into_bytes());
    fetch
}

#[test]
fn without_the_areas_a_warning_with_its_own_polygon_still_shows() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = fog_by_polygon();
    fetch.offline(sources::HUB);
    let mut koszalin_watched = watching(&koszalin());
    let mut gdansk_watched = watching(&gdansk());

    read(&mut koszalin_watched, &fetch, dir.path(), morning());
    read(&mut gdansk_watched, &fetch, dir.path(), morning());

    assert!(matches!(
        koszalin_watched.told(&koszalin(), morning()),
        Told::Read(Some(_))
    ));
    assert_eq!(
        gdansk_watched.told(&gdansk(), morning()),
        Told::Unreachable,
        "the snow needs the areas, which couldn't be had"
    );
}

#[test]
fn damaged_areas_are_dropped_and_fetched_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    let path = dir.path().join(cache::AREAS_FILE);
    let kept = fs::read(&path).expect("kept");
    fs::write(&path, &kept[..kept.len() / 2]).expect("damage them");

    read(&mut watcher, &fetch, dir.path(), night() + EVERY);

    assert!(matches!(
        watcher.told(&koszalin(), night() + EVERY),
        Told::Read(Some(_))
    ));
    assert_eq!(fetch.asked().iter().filter(|url| url.starts_with(FILE)).count(), 2);
    assert_eq!(fs::read(&path).expect("kept again"), kept);
}

#[test]
fn with_no_areas_kept_a_failed_fetch_waits_longer_each_time_up_to_an_hour() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    fetch.offline(FILE);
    let mut watcher = watching(&koszalin());

    let mut downloads = Vec::new();
    for minute in 0..=240 {
        let now = night() + minute * MINUTE;
        let before = fetch.asked().iter().filter(|url| url.starts_with(FILE)).count();
        read(&mut watcher, &fetch, dir.path(), now);
        if fetch.asked().iter().filter(|url| url.starts_with(FILE)).count() > before {
            downloads.push(minute);
        }
    }

    assert_eq!(downloads, [0, 1, 3, 7, 15, 31, 63, 123, 183]);
    assert_eq!(
        fetch.asked().iter().filter(|url| url.starts_with(FEED)).count(),
        241,
        "the feed keeps its minute"
    );
}

#[test]
fn a_cache_that_cannot_be_written_holds_the_areas_so_they_are_fetched_once() {
    let dir = tempfile::tempdir().expect("a folder");
    let blocked = dir.path().join("a file");
    fs::write(&blocked, b"").expect("a file in the way");
    let cache = blocked.join("weather");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());

    for read_number in 0..12 {
        read(&mut watcher, &fetch, &cache, night() + read_number * EVERY);
    }

    let asked = fetch.asked();
    assert_eq!(asked.iter().filter(|url| url.starts_with(FILE)).count(), 1);
    assert_eq!(asked.iter().filter(|url| url.starts_with(sources::HUB)).count(), 1);
    assert!(matches!(
        watcher.told(&koszalin(), night() + 11 * EVERY),
        Told::Read(Some(_))
    ));
}

#[test]
fn a_city_just_watched_is_read_while_another_citys_read_runs() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    let koszalins = watcher.job(night(), Some(dir.path().to_owned()), "en").expect("due");

    watcher.watch(Target::of(&gdansk()));
    let gdansks = watcher.job(night(), Some(dir.path().to_owned()), "en");

    assert!(gdansks.is_some(), "not held behind Koszalin's");
    watcher.finished(koszalins.run(&fetch), night());
    watcher.finished(gdansks.expect("due").run(&fetch), night());
    assert_eq!(watcher.told(&gdansk(), night()), Told::Read(None));
    assert!(matches!(watcher.told(&koszalin(), night()), Told::Read(Some(_))));
}

#[test]
fn two_reads_at_once_never_fetch_the_areas_twice() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = Arc::new(meteoalarm());
    let mut watcher = watching(&koszalin());
    let first = watcher.job(night(), Some(dir.path().to_owned()), "en").expect("due");
    watcher.watch(Target::of(&gdansk()));
    let second = watcher.job(night(), Some(dir.path().to_owned()), "en").expect("due");

    let runs: Vec<_> = [first, second]
        .into_iter()
        .map(|job| {
            let fetch = Arc::clone(&fetch);
            thread::spawn(move || job.run(fetch.as_ref()))
        })
        .collect();
    for run in runs {
        watcher.finished(run.join().expect("a read"), night());
    }

    assert_eq!(fetch.asked().iter().filter(|url| url.starts_with(FILE)).count(), 1);
    assert_eq!(
        fetch.asked().iter().filter(|url| url.starts_with(sources::HUB)).count(),
        1
    );
}

/// Steps the time `watcher`'s reads count as they run: [`Ticks`] reading what is stored in the
/// counter returned.
fn stepped(watcher: &mut Watcher) -> Arc<AtomicI64> {
    let ticks = Arc::new(AtomicI64::new(0));
    let read = Arc::clone(&ticks);
    watcher.set_ticks(Ticks::new(move || read.load(Ordering::SeqCst)));
    ticks
}

fn downloads(fetch: &FakeFetch) -> usize {
    fetch.asked().iter().filter(|url| url.starts_with(FILE)).count()
}

/// Holds the answer of a service back: the hook to give it, the sign it was asked, and the
/// release, which lets every ask after it through too once dropped.
fn held_back() -> (impl Fn() + Send + Sync + 'static, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (asked, was_asked) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let asked = Mutex::new(asked);
    let released = Mutex::new(released);
    let hook = move || {
        let _ = asked.lock().expect("asked").send(());
        let _ = released.lock().expect("released").recv_timeout(Duration::from_secs(10));
    };
    (hook, was_asked, release)
}

#[test]
fn a_slow_failed_fetch_of_the_areas_waits_from_when_it_failed() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    fetch.offline(FILE);
    let mut watcher = watching(&koszalin());
    let ticks = stepped(&mut watcher);
    let passing = Arc::clone(&ticks);
    fetch.on_ask(FILE, move || {
        passing.fetch_add(5 * MINUTE, Ordering::SeqCst);
    });

    let mut counted = Vec::new();
    let half = MINUTE / 2;
    for after in [
        0,
        5 * MINUTE + half,
        6 * MINUTE + half,
        12 * MINUTE + half,
        13 * MINUTE + half,
    ] {
        ticks.store(after, Ordering::SeqCst);
        read(&mut watcher, &fetch, dir.path(), night() + after);
        counted.push(downloads(&fetch));
    }

    assert_eq!(
        counted,
        [1, 1, 2, 2, 3],
        "a minute from the failure five minutes in, then two from the next, eleven and a half in"
    );
}

#[test]
fn a_read_waiting_behind_a_failed_fetch_of_the_areas_does_not_fetch_them_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = Arc::new(meteoalarm());
    fetch.offline(FILE);
    let mut watcher = watching(&koszalin());
    let ticks = stepped(&mut watcher);
    let (hold, was_asked, release) = held_back();
    let passing = Arc::clone(&ticks);
    fetch.on_ask(FILE, move || {
        hold();
        passing.store(5 * MINUTE, Ordering::SeqCst);
    });
    let koszalins = watcher.job(night(), Some(dir.path().to_owned()), "en").expect("due");
    ticks.store(2 * MINUTE, Ordering::SeqCst);
    watcher.watch(Target::of(&gdansk()));
    let gdansks = watcher
        .job(night() + 2 * MINUTE, Some(dir.path().to_owned()), "en")
        .expect("due");

    let runs: Vec<_> = [koszalins, gdansks]
        .into_iter()
        .map(|job| {
            let running = Arc::clone(&fetch);
            let run = thread::spawn(move || job.run(running.as_ref()));
            if downloads(&fetch) == 0 {
                was_asked
                    .recv_timeout(Duration::from_secs(10))
                    .expect("the first fetches the file");
            }
            run
        })
        .collect();
    // Time for the second to come to the fetch and wait for it; reaching it later, it finds the
    // failure all the same.
    thread::sleep(Duration::from_millis(200));
    release.send(()).expect("released");
    drop(release);
    for run in runs {
        run.join().expect("a read");
    }

    assert_eq!(downloads(&fetch), 1);
}

#[test]
fn with_areas_kept_every_city_is_placed_at_once_and_the_hub_asked_after() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = Arc::new(lasting());
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    let (hold, was_asked, release) = held_back();
    fetch.on_ask(sources::HUB, hold);
    let later = night() + HUB_EVERY;
    let koszalins = watcher.job(later, Some(dir.path().to_owned()), "en").expect("due");
    watcher.watch(Target::of(&gdansk()));
    let gdansks = watcher.job(later, Some(dir.path().to_owned()), "en").expect("due");

    // Each read answers on its own, then refreshes the areas, as the service runs them.
    let (done, answered) = mpsc::channel();
    let runs: Vec<_> = [koszalins, gdansks]
        .into_iter()
        .map(|job| {
            let fetch = Arc::clone(&fetch);
            let done = done.clone();
            thread::spawn(move || {
                let mut outcome = job.run(fetch.as_ref());
                let areas_due = outcome.areas_due.take();
                let _ = done.send(outcome);
                if let Some(areas) = areas_due {
                    areas.refresh(fetch.as_ref());
                }
            })
        })
        .collect();
    let first = answered.recv_timeout(Duration::from_secs(5));
    let second = answered.recv_timeout(Duration::from_secs(5));
    let hub_asked = was_asked.recv_timeout(Duration::from_secs(5));
    release.send(()).expect("released");
    drop(release);
    for run in runs {
        run.join().expect("a read");
    }

    watcher.finished(first.expect("one read answers before the hub does"), later);
    watcher.finished(second.expect("the other too"), later);
    hub_asked.expect("the hub is asked after the reads");
    assert!(matches!(watcher.told(&koszalin(), later), Told::Read(Some(_))));
    assert_eq!(watcher.told(&gdansk(), later), Told::Read(None));
    assert_eq!(
        fetch.asked().iter().filter(|url| url.starts_with(sources::HUB)).count(),
        2,
        "once a week, and once by one of the two"
    );
}

#[test]
fn a_newer_file_of_areas_that_does_not_read_is_not_fetched_again_and_the_hub_asked_in_a_week() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = lasting();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    let newer = String::from_utf8(testing::HUB.to_vec())
        .expect("text")
        .replace("2026_11_13.json", "2027_02_01.json");
    fetch.answer(sources::HUB, newer.into_bytes());
    fetch.answer(FILE, br#"{"type":"FeatureCollection","features":[]}"#.to_vec());

    let later = night() + HUB_EVERY;
    read(&mut watcher, &fetch, dir.path(), later);
    read(&mut watcher, &fetch, dir.path(), later + HUB_RETRY);

    assert_eq!(downloads(&fetch), 2, "the first file, then the newer one once");
    assert!(matches!(
        watcher.told(&koszalin(), later + HUB_RETRY),
        Told::Read(Some(_))
    ));
    let (_, kept) = cache::areas(dir.path()).expect("kept");
    assert_eq!(kept.name, "MeteoAlarm_Geocodes_2026_11_13.json", "the kept areas stand");
    assert_eq!(kept.checked_at, later, "the hub is asked again in a week");
}

#[test]
fn with_no_areas_kept_a_file_that_does_not_read_is_fetched_once() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    fetch.answer(FILE, br#"{"type":"FeatureCollection","features":[]}"#.to_vec());
    let mut watcher = watching(&koszalin());

    read(&mut watcher, &fetch, dir.path(), night());
    read(&mut watcher, &fetch, dir.path(), night() + RETRY);

    assert_eq!(watcher.told(&koszalin(), night() + RETRY), Told::Unreachable);
    assert_eq!(
        fetch.asked().iter().filter(|url| url.starts_with(sources::HUB)).count(),
        2
    );
    assert_eq!(downloads(&fetch), 1, "the hub still names the file refused");
}

#[test]
fn with_no_areas_kept_a_file_refused_once_is_fetched_again_a_day_later() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = lasting();
    fetch.answer(FILE, b"<!DOCTYPE html><html><body>Not here</body></html>".to_vec());
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    fetch.answer(FILE, testing::AREAS);

    read(&mut watcher, &fetch, dir.path(), night() + REFUSED_FOR - HUB_RETRY);
    let barred = downloads(&fetch);
    read(&mut watcher, &fetch, dir.path(), night() + REFUSED_FOR);

    assert_eq!(barred, 1, "barred for the day");
    assert_eq!(downloads(&fetch), 2);
    assert!(matches!(
        watcher.told(&koszalin(), night() + REFUSED_FOR),
        Told::Read(Some(_))
    ));
}

#[test]
fn a_refusal_stamped_after_now_does_not_bar_the_file() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = lasting();
    fetch.answer(FILE, b"<!DOCTYPE html>".to_vec());
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    fetch.answer(FILE, testing::AREAS);

    read(&mut watcher, &fetch, dir.path(), night() - DAY);

    assert_eq!(downloads(&fetch), 2, "the clock stepped back");
}

#[test]
fn areas_damaged_at_their_full_length_are_dropped_and_fetched_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let mut watcher = watching(&koszalin());
    read(&mut watcher, &fetch, dir.path(), night());
    let path = dir.path().join(cache::AREAS_FILE);
    let kept = fs::read(&path).expect("kept");
    let mut damaged = kept.clone();
    let last = damaged.len() - 1;
    damaged[last] ^= 0xff;
    fs::write(&path, &damaged).expect("damage them");

    read(&mut watcher, &fetch, dir.path(), night() + EVERY);

    assert_eq!(downloads(&fetch), 2);
    assert_eq!(fs::read(&path).expect("kept again"), kept);
}

#[test]
fn a_document_that_cannot_be_read_is_asked_once_a_read_however_many_blocks_name_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let fetch = meteoalarm();
    let feed = String::from_utf8(testing::FEED_POLAND.to_vec()).expect("text");
    let named = feed.find("feeds-poland/e0d74568").expect("the fog's entry");
    let start = feed[..named].rfind("<entry>").expect("its start");
    let end = named + feed[named..].find("</entry>").expect("its end") + "</entry>".len();
    let other_block = feed[start..end].replace("index_info=1", "index_info=0");
    fetch.answer(
        FEED,
        format!("{}{other_block}{}", &feed[..end], &feed[end..]).into_bytes(),
    );
    fetch.offline(FOG_DOCUMENT);
    let mut watcher = watching(&koszalin());

    read(&mut watcher, &fetch, dir.path(), night());

    assert_eq!(
        fetch.asked().iter().filter(|url| url.starts_with(FOG_DOCUMENT)).count(),
        1
    );
}
