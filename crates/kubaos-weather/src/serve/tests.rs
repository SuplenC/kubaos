use std::fs;
use std::io::Cursor;

use super::*;
use crate::fetch::AIR;
use crate::fetch::FORECAST;
use crate::fetch::SEARCH;
use crate::schedule;
use crate::testing;
use crate::testing::FakeFetch;
use crate::testing::at;

/// Berlin, as the settings pick it.
const HOME: &str = "[home_city]\nname = \"Berlin\"\ncountry = \"Germany\"\nlatitude = 52.52\n\
                    longitude = 13.41\nzone = \"Europe/Berlin\"\n";

/// 10:47 in Berlin, an hour after the fixtures were read.
fn now() -> i64 {
    at("2026-12-15T09:47:00Z")
}

struct Setup {
    dir: tempfile::TempDir,
    fetch: FakeFetch,
}

impl Setup {
    fn new(settings: &str) -> Self {
        let dir = tempfile::tempdir().expect("a folder");
        fs::create_dir_all(dir.path().join("clock")).expect("a settings folder");
        fs::write(dir.path().join("clock").join(settings::FILE), settings).expect("write the settings");
        let fetch = FakeFetch::default();
        fetch.answer(FORECAST, testing::BERLIN).answer(AIR, testing::AIR_BERLIN);
        Setup { dir, fetch }
    }

    fn cache(&self) -> PathBuf {
        self.dir.path().join("cache")
    }

    fn server(&self) -> Server {
        let mut server = Server::new(
            Some(self.dir.path().join("clock")),
            Some(self.cache()),
            Some("Europe/Berlin".into()),
        );
        server.handle(r#"{"op":"pace","pace":"watched"}"#, now());
        server
    }

    fn settings(&self, text: &str) {
        let path = self.dir.path().join("clock").join(settings::FILE);
        fs::write(&path, text).expect("write the settings");
        // A test's writes can share the file's time; the server reads it again on `reload`.
    }
}

fn state(line: &str) -> Value {
    serde_json::from_str(line).expect("a state")
}

#[test]
fn the_first_reading_is_fetched_kept_and_told() {
    let setup = Setup::new(HOME);
    let mut server = setup.server();

    let job = server.job(now()).expect("a fetch is due");
    let told = server
        .finished(job.run(&setup.fetch), now())
        .expect("the state changed");

    let told = state(&told);
    assert_eq!(told["home"]["name"], "Berlin");
    assert_eq!(told["reading"], "current");
    assert_eq!(told["readAt"], now());
    assert!(told["home"]["temperature"].is_number());
    assert!(cache::reading(&setup.cache()).is_some());
    assert_eq!(setup.fetch.asked().len(), 2);
    assert!(server.job(now()).is_none());
}

#[test]
fn a_fresh_cache_shows_at_once_and_waits_its_turn() {
    let setup = Setup::new(HOME);
    let mut first = setup.server();
    let job = first.job(now()).expect("due");
    first.finished(job.run(&setup.fetch), now());

    let mut again = setup.server();
    let told = state(&again.handle(r#"{"op":"state"}"#, now() + 60_000));

    assert_eq!(told["home"]["name"], "Berlin");
    assert!(again.job(now() + 60_000).is_none());
    assert!(again.job(now() + schedule::WATCHED_EVERY).is_some());
}

#[test]
fn with_the_weather_off_nothing_is_asked() {
    let setup = Setup::new(&format!("weather = false\nzones = [\"Asia/Tokyo\"]\n{HOME}"));
    let mut server = setup.server();

    let told = state(&server.handle(r#"{"op":"state"}"#, now()));

    assert!(server.job(now()).is_none());
    assert_eq!(told["on"], false);
    assert_eq!(told["home"], Value::Null);
    assert_eq!(setup.fetch.asked(), [] as [String; 0]);
}

#[test]
fn an_extra_clocks_city_is_looked_up_once_and_read_with_home() {
    let setup = Setup::new(&format!("zones = [\"Asia/Tokyo\"]\n{HOME}"));
    let mut berlin: Value = serde_json::from_slice(testing::BERLIN).expect("JSON");
    let tokyo: Value = serde_json::from_slice::<Value>(testing::TWO_CITIES).expect("JSON")[0].clone();
    berlin = json!([berlin, tokyo]);
    setup.fetch.answer(FORECAST, berlin.to_string()).offline(AIR).answer(
        SEARCH,
        r#"{"results":[{"name":"Tokyo","latitude":35.6895,"longitude":139.69171,"timezone":"Asia/Tokyo","country":"Japan","admin1":"Tokyo"}]}"#,
    );
    let mut server = setup.server();

    let job = server.job(now()).expect("due");
    let told = state(&server.finished(job.run(&setup.fetch), now()).expect("changed"));

    let asked = setup.fetch.asked();
    assert!(
        asked[0].starts_with(SEARCH) && asked[0].contains("name=Tokyo"),
        "{asked:?}"
    );
    assert!(asked[1].contains("latitude=52.52000,35.68950"), "{asked:?}");
    assert_eq!(told["cities"][0]["name"], "Tokyo");
    assert_eq!(told["cities"][0]["zone"], "Asia/Tokyo");
    assert_eq!(told["cities"][0]["country"], "Japan");
    assert_eq!(told["cities"][0]["readings"]["air"], Value::Null);
    assert_eq!(cache::lookups(&setup.cache()).len(), 1);
}

#[test]
fn a_settings_change_while_a_fetch_runs_drops_its_answer_and_reads_the_new_places() {
    let setup = Setup::new(HOME);
    let mut server = setup.server();
    let job = server.job(now()).expect("due");

    setup.settings(&HOME.replace("13.41", "13.40"));
    server.handle(r#"{"op":"reload"}"#, now());
    let told = server.finished(job.run(&setup.fetch), now());

    assert!(told.is_none_or(|told| state(&told)["home"].is_null()));
    assert!(cache::reading(&setup.cache()).is_none());
    let again = server.job(now()).expect("the new places are due at once");
    assert!(again.points[0].same(Point {
        latitude: 52.52,
        longitude: 13.40
    }));
}

#[test]
fn an_api_error_or_no_network_stays_quiet_and_tries_again_later() {
    let setup = Setup::new(HOME);
    setup.fetch.answer(FORECAST, testing::ERROR);
    let mut server = setup.server();

    let job = server.job(now()).expect("due");
    let outcome = job.run(&setup.fetch);
    let problem = outcome.problem().expect("a problem");
    let told = state(&server.finished(outcome, now()).expect("changed"));

    assert!(problem.contains("Latitude must be in range"), "{problem}");
    assert_eq!(told["reading"], "lost");
    assert_eq!(told["home"]["name"], "Berlin");
    assert!(server.job(now() + 59_000).is_none());

    setup.fetch.offline(FORECAST);
    let job = server.job(now() + 60_000).expect("tried again after a minute");
    server.finished(job.run(&setup.fetch), now() + 60_000);
    assert!(server.job(now() + 170_000).is_none());
    assert!(server.job(now() + 180_000).is_some());
}

#[test]
fn an_old_reading_ages_while_offline_and_is_lost_past_a_day() {
    let setup = Setup::new(HOME);
    let mut server = setup.server();
    let job = server.job(now()).expect("due");
    server.finished(job.run(&setup.fetch), now());
    setup.fetch.offline(FORECAST);

    let aged = state(&server.tick(now() + 2 * 3_600_000).expect("aged"));
    let lost = state(&server.tick(now() + 25 * 3_600_000).expect("lost"));

    assert_eq!(aged["reading"], "aged");
    assert_eq!(lost["reading"], "lost");
    assert_eq!(server.wake(now()), now() + LONGEST_WAIT);
}

#[test]
fn a_damaged_cache_is_dropped_and_read_again() {
    let setup = Setup::new(HOME);
    fs::create_dir_all(setup.cache()).expect("a cache folder");
    fs::write(setup.cache().join(cache::FORECAST_FILE), "not json").expect("damage it");

    let mut server = setup.server();

    assert!(!setup.cache().join(cache::FORECAST_FILE).exists());
    assert!(server.job(now()).is_some());
}

#[test]
fn nothing_is_read_until_the_shell_sets_a_pace() {
    let setup = Setup::new(HOME);
    let mut server = Server::new(
        Some(setup.dir.path().join("clock")),
        Some(setup.cache()),
        Some("Europe/Berlin".into()),
    );

    assert!(server.job(now()).is_none());
    server.handle(r#"{"op":"pace","pace":"paused"}"#, now());
    assert!(server.job(now()).is_none());
}

#[test]
fn a_line_that_does_not_read_is_answered_with_an_error() {
    let setup = Setup::new(HOME);
    let mut server = setup.server();

    assert!(state(&server.handle("nope", now()))["error"].is_string());
    assert!(state(&server.handle(r#"{"op":"dance"}"#, now()))["error"].is_string());
    assert!(state(&server.handle(r#"{"op":"pace","pace":"fast"}"#, now()))["error"].is_string());
}

#[test]
fn serve_tells_the_state_at_once_and_ends_with_its_input() {
    let setup = Setup::new("weather = false\n");
    let mut server = setup.server();
    let fetch: Arc<dyn Fetch> = Arc::new(FakeFetch::default());
    let mut output = Vec::new();

    run(&mut server, &fetch, Cursor::new("{\"op\":\"state\"}\n"), &mut output).expect("served");

    let lines: Vec<Value> = String::from_utf8(output).expect("utf-8").lines().map(state).collect();
    assert!(!lines.is_empty());
    assert_eq!(lines[0]["on"], false);
}

#[test]
fn a_first_start_with_no_network_says_no_connection_for_the_zones_city_and_tries_again_soon() {
    let setup = Setup::new("");
    setup.fetch.offline(SEARCH).offline(FORECAST).offline(AIR);
    let mut server = setup.server();

    let job = server.job(now()).expect("the zone's city is due");
    let outcome = job.run(&setup.fetch);
    let problem = outcome.problem();
    let told = state(&server.finished(outcome, now()).expect("changed"));

    assert!(problem.is_some_and(|problem| problem.contains("Could not resolve host")));
    assert_eq!(told["reading"], "lost");
    assert_eq!(told["home"]["name"], "Berlin");
    assert_eq!(told["home"]["zone"], "Europe/Berlin");
    assert_eq!(told["readAt"], 0);
    assert!(cache::reading(&setup.cache()).is_none());
    assert!(server.job(now() + 59_000).is_none());
    assert!(server.job(now() + 60_000).is_some());
}

#[test]
fn a_lookup_that_fails_keeps_the_cached_reading() {
    let setup = Setup::new(HOME);
    let mut server = setup.server();
    let job = server.job(now()).expect("due");
    server.finished(job.run(&setup.fetch), now());

    setup.settings("");
    setup.fetch.offline(SEARCH).offline(FORECAST);
    server.handle(r#"{"op":"reload"}"#, now() + 60_000);
    let job = server.job(now() + 60_000).expect("the new home is due at once");
    let outcome = job.run(&setup.fetch);
    assert!(outcome.problem().is_some());
    server.finished(outcome, now() + 60_000);

    assert_eq!(cache::reading(&setup.cache()).expect("still cached").read_at, now());
}

#[test]
fn a_lookup_that_fails_while_home_reads_keeps_homes_reading_and_tries_it_on_the_retries_schedule() {
    let setup = Setup::new(&format!("zones = [\"Asia/Tokyo\"]\n{HOME}"));
    setup.fetch.offline(SEARCH);
    let mut server = setup.server();

    let job = server.job(now()).expect("due");
    let outcome = job.run(&setup.fetch);
    assert!(outcome.problem().is_some());
    let told = state(&server.finished(outcome, now()).expect("changed"));

    assert_eq!(told["home"]["name"], "Berlin");
    assert_eq!(told["reading"], "current");
    assert_eq!(told["cities"], json!([]));
    assert_eq!(cache::reading(&setup.cache()).expect("kept").read_at, now());
    assert!(server.job(now() + 59_000).is_none());
    let again = server.job(now() + 60_000).expect("the lookup again after a minute");
    assert_eq!(again.lookups[0].zone, "Asia/Tokyo");
}

#[test]
fn a_reading_from_the_future_is_read_again_at_once() {
    let setup = Setup::new(HOME);
    let mut first = setup.server();
    let job = first.job(now() + 86_400_000).expect("due");
    first.finished(job.run(&setup.fetch), now() + 86_400_000);

    let mut server = setup.server();

    assert!(server.job(now()).is_some());
}

/// Koszalin, as the settings pick it: MeteoAlarm's fixtures warn of fog there.
const KOSZALIN: &str = "[home_city]\nname = \"Koszalin\"\ncountry = \"Poland\"\nlatitude = 54.1944\n\
                        longitude = 16.1722\nzone = \"Europe/Warsaw\"\n";

#[test]
fn the_warnings_are_read_only_while_a_card_shows_the_citys_weather() {
    let setup = Setup::new(KOSZALIN);
    setup
        .fetch
        .answer(crate::warnings::sources::HUB, testing::HUB)
        .answer("https://gitlab.com/", testing::AREAS)
        .answer("https://feeds.meteoalarm.org/feeds/", testing::FEED_POLAND)
        .answer("https://feeds.meteoalarm.org/api/", testing::CAP_POLAND);
    let mut server = setup.server();
    let job = server.job(now()).expect("a fetch is due");
    server.finished(job.run(&setup.fetch), now());
    let night = at("2026-12-26T02:00:00Z");

    let unwatched = server.warnings_job(night);
    server.handle(r#"{"op":"watch","whose":"home"}"#, night);
    let job = server.warnings_job(night).expect("a read of the warnings is due");
    let told = state(&server.warned(job.run(&setup.fetch), night).expect("the state changed"));
    server.handle(r#"{"op":"watch","whose":""}"#, night);
    let after = server.warnings_job(night + watch::EVERY);

    assert!(unwatched.is_none());
    assert_eq!(told["home"]["warnings"], "read");
    assert_eq!(told["home"]["warningsFrom"], "meteoalarm");
    assert_eq!(told["home"]["warning"]["event"], "Yellow Fog warning");
    assert_eq!(told["home"]["warning"]["service"], "IMGW");
    assert_eq!(told["home"]["warning"]["level"], 2);
    assert_eq!(told["home"]["warning"]["sent"], at("2026-12-25T11:10:00Z"));
    assert!(after.is_none());
}

#[test]
fn the_warnings_off_read_nothing_and_say_nothing() {
    let setup = Setup::new(&format!("warnings = false\n{KOSZALIN}"));
    let mut server = setup.server();
    let job = server.job(now()).expect("a fetch is due");
    let told = state(&server.finished(job.run(&setup.fetch), now()).expect("the state"));

    server.handle(r#"{"op":"watch","whose":"home"}"#, now());

    assert!(server.warnings_job(now()).is_none());
    assert_eq!(told["home"]["warnings"], "off");
    assert_eq!(told["home"]["warningsFrom"], "");
}

#[test]
fn a_locked_session_reads_no_warnings() {
    let setup = Setup::new(KOSZALIN);
    let mut server = setup.server();
    server.handle(r#"{"op":"watch","whose":"home"}"#, now());

    server.handle(r#"{"op":"pace","pace":"paused"}"#, now());

    assert!(server.warnings_job(now()).is_none());
}
