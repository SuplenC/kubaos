use std::fs;

use jiff::civil::Weekday;

use super::*;

const SEED: &str = "\
# Extra clocks.
zones = [\"Asia/Tokyo\"]
# Holidays.
holidays = \"pl\"
";

fn file(text: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("clock").join(FILE);
    if !text.is_empty() {
        fs::create_dir_all(path.parent().expect("a parent")).expect("mkdir");
        fs::write(&path, text).expect("write the settings");
    }
    (dir, path)
}

fn load(path: &Path) -> Settings {
    Settings::load(path).expect("the settings load")
}

#[test]
fn a_missing_file_is_the_defaults_with_monday_first() {
    let (_dir, path) = file("");

    let settings = load(&path);

    assert_eq!(settings, Settings::default());
    assert_eq!(settings.first_weekday, Weekday::Monday);
}

#[test]
fn every_key_is_read() {
    let text = "zones = [\"Asia/Tokyo\"]\nholidays = \"\"\nfirst_weekday = \"Sunday\"\n\
                bar_countdown = \"Trip\"\nweather = false\nbar_weather = false\nwarnings = false\n\
                temperature = \"f\"\n\
                wind_speed = \"mph\"\n[home_city]\nname = \"Berlin\"\nregion = \"State of Berlin\"\n\
                country = \"Germany\"\nlatitude = 52.52437\nlongitude = 13.41053\nzone = \"Europe/Berlin\"\n\
                [[countdowns]]\nname = \"Trip\"\nat = \"2026-12-19\"\n";

    let settings = Settings::parse(text).expect("parses");

    assert_eq!(settings.zones, ["Asia/Tokyo"]);
    assert_eq!(settings.holidays.as_deref(), Some(""));
    assert_eq!(settings.first_weekday, Weekday::Sunday);
    assert_eq!(settings.bar_countdown, "Trip");
    assert!(!settings.weather);
    assert!(!settings.bar_weather);
    assert!(!settings.warnings);
    assert_eq!(settings.temperature, Some(Temperature::Fahrenheit));
    assert_eq!(settings.wind_speed, Some(WindSpeed::MilesPerHour));
    let home = settings.home_city.as_ref().expect("a home city");
    assert_eq!((home.name.as_str(), home.zone.as_str()), ("Berlin", "Europe/Berlin"));
    assert!((home.latitude - 52.52437).abs() < 1e-9);
    assert_eq!(
        settings.countdowns,
        [Countdown {
            name: "Trip".into(),
            at: "2026-12-19".into()
        }]
    );
}

#[test]
fn a_file_that_still_names_the_analog_face_reads_without_an_error() {
    let settings = Settings::parse("analog = true\nfirst_weekday = \"sunday\"\n").expect("parses");

    assert_eq!(settings.first_weekday, Weekday::Sunday);
}

#[test]
fn the_weather_is_on_with_auto_units_and_the_zones_city_by_default() {
    let settings = Settings::default();

    assert!(settings.weather && settings.bar_weather && settings.warnings);
    assert_eq!(settings.home_city, None);
    assert_eq!((settings.temperature, settings.wind_speed), (None, None));
}

#[test]
fn an_unknown_key_or_weekday_is_an_error() {
    assert!(matches!(Settings::parse("colour = 1"), Err(SettingsError::Parse(_))));
    assert!(matches!(
        Settings::parse("first_weekday = \"someday\""),
        Err(SettingsError::Weekday(_))
    ));
}

#[test]
fn an_empty_holiday_setting_means_none_and_a_code_is_kept() {
    let countries = Countries::bundled();
    let none = Settings {
        holidays: Some(String::new()),
        ..Settings::default()
    };
    let us = Settings {
        holidays: Some("US".into()),
        ..Settings::default()
    };

    assert_eq!(none.holiday_country(&countries), None);
    assert_eq!(us.holiday_country(&countries).as_deref(), Some("us"));
}

#[test]
fn adding_a_zone_keeps_the_comments_and_skips_one_already_there() {
    let (_dir, path) = file(SEED);

    add_zone(&path, "America/New_York").expect("added");
    add_zone(&path, "Asia/Tokyo").expect("already there");

    let text = fs::read_to_string(&path).expect("read back");
    assert!(
        text.contains("# Extra clocks.") && text.contains("# Holidays."),
        "{text}"
    );
    assert_eq!(load(&path).zones, ["Asia/Tokyo", "America/New_York"]);
}

#[test]
fn removing_a_zone_takes_it_out_and_an_unknown_one_is_an_error() {
    let (_dir, path) = file(SEED);

    remove_zone(&path, "Asia/Tokyo").expect("removed");

    assert_eq!(load(&path).zones, [] as [std::string::String; 0]);
    assert!(matches!(
        remove_zone(&path, "Asia/Tokyo"),
        Err(SettingsError::NoZone(_))
    ));
}

#[test]
fn a_countdown_is_added_replaced_and_removed_with_the_bar() {
    let (_dir, path) = file("");

    add_countdown(&path, "Trip", "2026-12-19").expect("added");
    add_countdown(&path, "Trip", "2026-12-20").expect("replaced");
    set(&path, "bar-countdown", "Trip", &Countries::bundled()).expect("in the bar");

    let settings = load(&path);
    assert_eq!(
        settings.countdowns,
        [Countdown {
            name: "Trip".into(),
            at: "2026-12-20".into()
        }]
    );
    assert_eq!(settings.bar_countdown, "Trip");

    remove_countdown(&path, "Trip").expect("removed");

    let settings = load(&path);
    assert_eq!(settings.countdowns, [] as [super::Countdown; 0]);
    assert_eq!(settings.bar_countdown, "");
}

#[test]
fn the_plain_settings_take_their_values_and_refuse_others() {
    let (_dir, path) = file(SEED);
    let countries = Countries::bundled();

    set(&path, "holidays", "DE", &countries).expect("a country");
    set(&path, "first-weekday", "sun", &countries).expect("a weekday");
    set(&path, "weather", "toggle", &countries).expect("toggled");
    set(&path, "bar-weather", "off", &countries).expect("off");
    set(&path, "warnings", "toggle", &countries).expect("toggled");
    set(&path, "temperature", "°F", &countries).expect("a unit");
    set(&path, "wind-speed", "m/s", &countries).expect("a unit");

    let settings = load(&path);
    assert_eq!(settings.holidays.as_deref(), Some("de"));
    assert_eq!(settings.first_weekday, Weekday::Sunday);
    assert!(!settings.weather);
    assert!(!settings.bar_weather);
    assert!(!settings.warnings);
    assert_eq!(settings.temperature, Some(Temperature::Fahrenheit));
    assert_eq!(settings.wind_speed, Some(WindSpeed::MetresPerSecond));

    set(&path, "temperature", "auto", &countries).expect("auto");
    set(&path, "wind-speed", "auto", &countries).expect("auto");
    assert_eq!((load(&path).temperature, load(&path).wind_speed), (None, None));

    set(&path, "holidays", "none", &countries).expect("none");
    assert_eq!(load(&path).holidays.as_deref(), Some(""));
    assert!(matches!(
        set(&path, "holidays", "xx", &countries),
        Err(SettingsError::NoCountry(..))
    ));
    assert!(matches!(
        set(&path, "weather", "maybe", &countries),
        Err(SettingsError::Value { .. })
    ));
    assert!(matches!(
        set(&path, "bar-countdown", "Nope", &countries),
        Err(SettingsError::NoCountdown(_))
    ));
    assert!(matches!(
        set(&path, "colour", "red", &countries),
        Err(SettingsError::NoSetting(_))
    ));
}

#[test]
fn a_users_holiday_file_beside_the_settings_is_read_and_a_broken_one_reported() {
    let dir = tempfile::tempdir().expect("a temp dir");
    fs::write(
        dir.path().join(HOLIDAYS_FILE),
        "[xx]\nname = \"Mine\"\ndays = [{ name = \"Day\", date = \"10-24\" }]\n",
    )
    .expect("write");

    let (countries, problem) = countries(Some(dir.path()));

    assert!(problem.is_none());
    assert!(countries.holidays("xx").is_some());

    fs::write(dir.path().join(HOLIDAYS_FILE), "not toml [").expect("write");
    let (countries, problem) = super::countries(Some(dir.path()));
    assert!(problem.is_some());
    assert!(countries.holidays("pl").is_some());
}

#[test]
fn the_time_format_and_date_order_follow_the_locale_until_set() {
    let settings = Settings::parse("").expect("parses");

    assert_eq!(settings.time_format, None);
    assert_eq!(settings.date_order, None);

    let settings = Settings::parse("time_format = \"24h\"\ndate_order = \"day-month\"\n").expect("parses");

    assert_eq!(settings.time_format, Some(TimeFormat::TwentyFourHour));
    assert_eq!(settings.date_order, Some(DateOrder::DayMonth));
}

#[test]
fn a_time_format_or_date_order_it_does_not_know_is_an_error() {
    assert!(matches!(
        Settings::parse("time_format = \"HH:mm\""),
        Err(SettingsError::Value { key: "time_format", .. })
    ));
    assert!(matches!(
        Settings::parse("date_order = \"year-first\""),
        Err(SettingsError::Value { key: "date_order", .. })
    ));
}

#[test]
fn the_time_format_and_date_order_are_set_and_given_back_to_the_locale() {
    let (_dir, path) = file(SEED);
    let countries = Countries::bundled();

    set(&path, "time-format", "12h", &countries).expect("12-hour");
    set(&path, "date-order", "month-day", &countries).expect("month first");

    let settings = load(&path);
    assert_eq!(settings.time_format, Some(TimeFormat::TwelveHour));
    assert_eq!(settings.date_order, Some(DateOrder::MonthDay));

    set(&path, "time-format", "locale", &countries).expect("the locale's");
    set(&path, "date-order", "locale", &countries).expect("the locale's");

    let text = fs::read_to_string(&path).expect("read back");
    assert!(!text.contains("time_format") && !text.contains("date_order"), "{text}");
    assert!(text.contains("# Holidays."), "{text}");
    assert!(matches!(
        set(&path, "time-format", "25h", &countries),
        Err(SettingsError::Value { .. })
    ));
    assert!(matches!(
        set(&path, "date-order", "sideways", &countries),
        Err(SettingsError::Value { .. })
    ));
}

#[test]
fn a_home_city_is_written_whole_and_auto_takes_it_out() {
    let (_dir, path) = file(SEED);
    let countries = Countries::bundled();
    let berlin = HomeCity {
        name: "Berlin".into(),
        region: "New Hampshire".into(),
        country: "United States".into(),
        latitude: 44.46867,
        longitude: -71.18508,
        zone: "America/New_York".into(),
    };

    set_home_city(&path, &berlin).expect("set");
    add_zone(&path, "Asia/Seoul").expect("a zone after the table");

    let settings = load(&path);
    assert_eq!(settings.home_city, Some(berlin));
    assert_eq!(settings.zones, ["Asia/Tokyo", "Asia/Seoul"]);
    assert!(fs::read_to_string(&path).expect("read").starts_with("# Extra clocks."));

    set(&path, "home-city", "auto", &countries).expect("auto");
    assert_eq!(load(&path).home_city, None);
}

#[test]
fn eight_zones_fit_and_a_ninth_is_refused() {
    let (_dir, path) = file("");
    let names = [
        "Asia/Tokyo",
        "Asia/Seoul",
        "Europe/London",
        "Europe/Paris",
        "America/New_York",
        "America/Chicago",
        "America/Denver",
        "Australia/Sydney",
    ];

    for name in names {
        add_zone(&path, name).expect("fits");
    }

    assert_eq!(load(&path).zones.len(), MAX_ZONES);
    assert!(matches!(
        add_zone(&path, "Africa/Cairo"),
        Err(SettingsError::TooManyZones)
    ));
}

#[test]
fn the_snooze_is_ten_minutes_until_set_and_takes_one_to_sixty() {
    let (_dir, path) = file("");
    let countries = Countries::bundled();

    let before = load(&path).snooze;
    set(&path, "snooze", "15 min", &countries).expect("set");
    let after = load(&path).snooze;

    assert_eq!(before, DEFAULT_SNOOZE);
    assert_eq!(after, 15);
    assert!(set(&path, "snooze", "0", &countries).is_err());
    assert!(set(&path, "snooze", "soon", &countries).is_err());
    assert!(Settings::parse("snooze = 90\n").is_err());
}

#[test]
fn a_countdown_renamed_keeps_its_pin() {
    let (_dir, path) = file("bar_countdown = \"Trip\"\n[[countdowns]]\nname = \"Trip\"\nat = \"2026-12-19\"\n");

    rename_countdown(&path, "Trip", "Vacation").expect("renamed");
    let settings = load(&path);

    assert_eq!(settings.bar_countdown, "Vacation");
    assert_eq!(settings.countdowns[0].name, "Vacation");
    assert!(rename_countdown(&path, "Trip", "Again").is_err());
    assert!(rename_countdown(&path, "Vacation", " ").is_err());
}
