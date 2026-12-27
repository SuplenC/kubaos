use std::fs;
use std::sync::Mutex;

use kubaos_weather::fetch::FetchError;
use kubaos_weather::fetch::Limits;
use tempfile::TempDir;

use super::*;

/// The service's answer for `ber`: Berlin in Germany, then two in the United States.
const BER: &str = r#"{"results":[
  {"name":"Berlin","latitude":52.52437,"longitude":13.41053,"timezone":"Europe/Berlin","country":"Germany","admin1":"State of Berlin"},
  {"name":"Berlin","latitude":44.46867,"longitude":-71.18508,"timezone":"America/New_York","country":"United States","admin1":"New Hampshire"},
  {"name":"Berlin","latitude":39.79123,"longitude":-74.92905,"timezone":"America/New_York","country":"United States","admin1":"New Jersey"}
]}"#;

/// A city search that answers every question with `answer`, keeping each URL asked.
#[derive(Debug)]
struct FakeSearch {
    answer: &'static str,
    asked: Mutex<Vec<String>>,
}

impl Fetch for FakeSearch {
    fn get_within(&self, url: &str, _limits: Limits) -> Result<Vec<u8>, FetchError> {
        self.asked.lock().expect("asked").push(url.to_owned());
        Ok(self.answer.as_bytes().to_vec())
    }
}

/// Home cities written to a clock settings file in a temporary folder, in Warsaw's zone.
fn cities(settings: &str) -> (TempDir, HomeCities) {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join(settings::FILE);
    fs::write(&path, settings).expect("write the settings");
    let cities = HomeCities::new(Some(path), Some("Europe/Warsaw".to_owned()), None);
    (dir, cities)
}

fn found() -> Vec<Found> {
    search::read(BER.as_bytes()).expect("the answer reads")
}

fn rows(view: &View) -> Vec<(String, String, Option<String>)> {
    let ViewContent::List { items, filters_itself } = &view.content else {
        panic!("not a list");
    };
    assert!(filters_itself);
    items
        .iter()
        .map(|item| (item.id.clone(), item.title.clone(), item.subtitle.clone()))
        .collect()
}

fn opened(cities: &mut HomeCities) -> View {
    match cities.open() {
        Ran::Push(view) => view,
        other => panic!("expected a View, got {other:?}"),
    }
}

fn settings_of(dir: &TempDir) -> Settings {
    Settings::load(&dir.path().join(settings::FILE)).expect("the settings read")
}

#[test]
fn the_item_says_the_city_now_and_is_found_by_date_and_time() {
    let (_dir, auto) = cities("");
    let (_other, picked) = cities(
        "[home_city]\nname = \"Berlin\"\nregion = \"State of Berlin\"\ncountry = \"Germany\"\n\
         latitude = 52.52437\nlongitude = 13.41053\nzone = \"Europe/Berlin\"\n",
    );

    let item = auto.item();

    assert_eq!(item.id, ID);
    assert_eq!(item.title, "Home city…");
    assert!(item.keywords.contains(&"date & time".to_owned()));
    assert_eq!(
        item.subtitle.as_deref(),
        Some("Time zone's (Warsaw) · Whose weather the clock and the bar show")
    );
    assert_eq!(
        picked.item().subtitle.as_deref(),
        Some("Berlin, State of Berlin, Germany · Whose weather the clock and the bar show")
    );
}

#[test]
fn the_list_opens_on_the_time_zones_city_and_the_one_picked_now() {
    let (_dir, mut auto) = cities("");
    let (_other, mut picked) = cities(
        "[home_city]\nname = \"Kyoto\"\ncountry = \"Japan\"\nlatitude = 35.02107\nlongitude = 135.75385\n\
         zone = \"Asia/Tokyo\"\n",
    );

    let auto = rows(&opened(&mut auto));
    let picked = rows(&opened(&mut picked));

    assert_eq!(
        auto,
        [(
            "clock-home-city:auto".to_owned(),
            "Time zone's (Warsaw)".to_owned(),
            Some("Now · Follows the time zone".to_owned())
        )]
    );
    assert_eq!(picked[0].2.as_deref(), Some("Follows the time zone"));
    assert_eq!(
        picked[1],
        (
            "clock-home-city:35.02107,135.75385".to_owned(),
            "Kyoto".to_owned(),
            Some("Now · Japan".to_owned())
        )
    );
}

#[test]
fn a_letter_is_not_searched_for_and_the_list_waits_on_more() {
    let (_dir, mut cities) = cities("");
    opened(&mut cities);

    let one = cities.filter(VIEW, "b").expect("the list");
    let more = cities.filter(VIEW, "ber").expect("the list");

    assert_eq!(rows(&one).len(), 1);
    assert!(rows(&more).is_empty());
    assert!(more.title.contains("can't search now"), "{}", more.title);
    assert!(cities.filter("another-view", "ber").is_none());
}

#[test]
fn the_places_found_are_told_apart_by_region_and_country() {
    let (_dir, mut cities) = cities("");
    opened(&mut cities);
    cities.typed = "ber".to_owned();
    cities.search = Some(Search::Waiting);

    let view = cities.found("ber", Ok(found())).expect("the list");

    assert_eq!(view.title, "Home city");
    assert_eq!(
        rows(&view)
            .into_iter()
            .map(|(_, title, subtitle)| format!("{title} · {}", subtitle.unwrap_or_default()))
            .collect::<Vec<_>>(),
        [
            "Berlin · State of Berlin, Germany",
            "Berlin · New Hampshire, United States",
            "Berlin · New Jersey, United States",
        ]
    );
}

#[test]
fn an_answer_for_words_no_longer_typed_is_dropped() {
    let (_dir, mut cities) = cities("");
    opened(&mut cities);
    cities.typed = "berl".to_owned();
    cities.search = Some(Search::Waiting);

    assert!(cities.found("ber", Ok(found())).is_none());
    assert_eq!(cities.search, Some(Search::Waiting));
}

#[test]
fn nothing_found_and_no_network_say_so_in_the_title() {
    let (_dir, mut cities) = cities("");
    opened(&mut cities);
    cities.typed = "qqq".to_owned();
    cities.search = Some(Search::Waiting);

    let none = cities.found("qqq", Ok(Vec::new())).expect("the list");
    let offline = cities
        .found("qqq", Err("curl: Could not resolve host".to_owned()))
        .expect("the list");

    assert_eq!(none.title, "Home city: no place called “qqq”");
    assert_eq!(
        offline.title,
        "Home city: can't search now (curl: Could not resolve host)"
    );
}

#[test]
fn a_place_chosen_is_written_whole_and_the_time_zones_takes_it_out() {
    let (dir, mut cities) = cities("weather = true\n");
    opened(&mut cities);
    cities.typed = "ber".to_owned();
    cities.search = Some(Search::Waiting);
    let view = cities.found("ber", Ok(found())).expect("the list");
    let new_jersey = rows(&view)[2].0.clone();

    let ran = cities.choose(&new_jersey, CHOOSE).expect("chosen");
    let home = settings_of(&dir).home_city.expect("a home city");
    cities.choose("clock-home-city:auto", CHOOSE).expect("chosen");

    assert!(matches!(ran, Ran::Pop(ref view) if view == VIEW));
    assert_eq!(home.name, "Berlin");
    assert_eq!(home.region, "New Jersey");
    assert_eq!(home.country, "United States");
    assert_eq!(home.zone, "America/New_York");
    assert!((home.latitude - 39.79123).abs() < 1e-9);
    assert!(settings_of(&dir).home_city.is_none());
    assert!(settings_of(&dir).weather);
}

#[test]
fn a_choice_the_list_does_not_show_is_refused() {
    let (dir, mut cities) = cities("");
    opened(&mut cities);

    assert!(cities.choose("clock-home-city:1.00000,2.00000", CHOOSE).is_err());
    assert!(cities.choose("clock-home-city:auto", "remove").is_err());
    assert!(cities.choose("counter-reset:1", CHOOSE).is_err());
    assert!(settings_of(&dir).home_city.is_none());
}

#[test]
fn the_searcher_asks_for_the_last_words_once_the_typing_settles() {
    let fetch = Arc::new(FakeSearch {
        answer: BER,
        asked: Mutex::new(Vec::new()),
    });
    let (answers, answered) = mpsc::channel();
    let searcher = Searcher::start(Arc::clone(&fetch) as Arc<dyn Fetch>, move |words, answer| {
        let _ = answers.send((words, answer));
    });

    for words in ["be", "ber", "berl"] {
        searcher.search(words);
    }
    let (words, answer) = answered.recv_timeout(Duration::from_secs(5)).expect("an answer");

    assert_eq!(words, "berl");
    assert_eq!(answer.expect("places").len(), 3);
    let asked = fetch.asked.lock().expect("asked").clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(asked[0].contains("name=berl&"), "{asked:?}");
}
