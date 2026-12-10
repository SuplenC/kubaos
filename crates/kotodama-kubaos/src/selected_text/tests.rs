use std::fs;
use std::time::Duration;

use kotodamad::problem::Report;
use kotodamad::selected_text::Settings;

use super::*;

const SEED: &str = include_str!("../../../../user-layer/menu/kotodama/user.toml");

fn ids_of(items: &[Item]) -> Vec<&str> {
    items.iter().map(|item| item.id.as_str()).collect()
}

/// Runs `id` as the menu does, with Daemon config folders that hold no other file.
fn run(id: &str, action: &str, arguments: &BTreeMap<String, String>, file: &Path) -> Result<Ran, String> {
    super::run(id, action, arguments, file, &[])
}

fn typed(seconds: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(SECONDS.to_owned(), seconds.to_owned())])
}

#[test]
fn while_it_is_on_the_menu_offers_to_turn_it_off() {
    let items = items(Some(&StateReading::Bool(true)));

    assert_eq!(ids_of(&items), [OFF, FOR]);
}

#[test]
fn while_it_is_off_the_menu_offers_to_turn_it_on() {
    let items = items(Some(&StateReading::Bool(false)));

    assert_eq!(ids_of(&items), [ON, FOR]);
}

#[test]
fn while_the_file_does_not_read_both_halves_show() {
    let items = items(None);

    assert_eq!(ids_of(&items), [ON, OFF, FOR]);
}

#[test]
fn turning_it_off_writes_the_seeded_file_and_keeps_its_comments() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);
    fs::write(&file, SEED).unwrap();

    let ran = run(OFF, RUN, &BTreeMap::new(), &file).unwrap();

    let written = fs::read_to_string(&file).unwrap();
    assert_eq!(ran, Ran::Close);
    assert!(written.starts_with(SEED), "{written}");
    assert!(!setting::read_enabled(&file).unwrap());
}

#[test]
fn turning_it_on_again_reads_as_on() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);
    run(OFF, RUN, &BTreeMap::new(), &file).unwrap();

    run(ON, RUN, &BTreeMap::new(), &file).unwrap();

    assert!(setting::read_enabled(&file).unwrap());
}

#[test]
fn the_seconds_typed_set_how_long_a_highlight_is_offered() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);

    run(FOR, RUN, &typed(" 45s "), &file).unwrap();

    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "[selected_text]\nfresh_seconds = 45\n"
    );
}

#[test]
fn the_seconds_may_have_their_s_after_a_space() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);

    run(FOR, RUN, &typed("30 s"), &file).unwrap();

    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "[selected_text]\nfresh_seconds = 30\n"
    );
}

#[test]
fn any_whole_number_of_seconds_from_1_sets_a_limit() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);

    run(FOR, RUN, &typed("86400"), &file).unwrap();

    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "[selected_text]\nfresh_seconds = 86400\n"
    );
}

#[test]
fn always_removes_the_limit_and_keeps_the_rest_of_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);
    fs::write(&file, SEED).unwrap();
    run(OFF, RUN, &BTreeMap::new(), &file).unwrap();
    let off = fs::read_to_string(&file).unwrap();
    run(FOR, RUN, &typed("10"), &file).unwrap();

    run(FOR, RUN, &typed(" Always "), &file).unwrap();

    assert_eq!(fs::read_to_string(&file).unwrap(), off);
}

#[test]
fn seconds_the_daemon_would_refuse_write_nothing_and_say_what_it_takes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);

    let errors: Vec<String> = ["0", "9223372036854775808", "half a minute", "30ss", "+30", "3 0", ""]
        .into_iter()
        .map(|seconds| run(FOR, RUN, &typed(seconds), &file).unwrap_err())
        .collect();

    assert_eq!(errors[0], "Type the seconds, 1 or more, or always, not `0`");
    assert_eq!(
        errors[1],
        "Type the seconds, 1 or more, or always, not `9223372036854775808`"
    );
    assert_eq!(errors[2], "Type the seconds, 1 or more, or always, not `half a minute`");
    assert_eq!(errors[3], "Type the seconds, 1 or more, or always, not `30ss`");
    assert_eq!(errors[4], "Type the seconds, 1 or more, or always, not `+30`");
    assert_eq!(errors[5], "Type the seconds, 1 or more, or always, not `3 0`");
    assert_eq!(errors[6], "Type the seconds after it, 1 or more, or always");
    assert!(!file.exists());
}

#[test]
fn a_file_that_is_no_toml_is_named_in_the_error_and_left_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);
    fs::write(&file, "[selected_text\n").unwrap();

    let err = run(OFF, RUN, &BTreeMap::new(), &file).unwrap_err();

    assert!(
        err.starts_with("the menu's settings aren't TOML, so they were left as they are"),
        "{err}"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "[selected_text\n");
}

#[test]
fn another_action_or_item_is_refused() {
    let file = Path::new("/nonexistent/user.toml");

    assert_eq!(
        run(ON, "toggle", &BTreeMap::new(), file).unwrap_err(),
        "`selected-text-on` has no Action `toggle`"
    );
    assert_eq!(
        run("wifi", RUN, &BTreeMap::new(), file).unwrap_err(),
        "`wifi` isn't a setting of the Selected text"
    );
}

/// `[selected_text]` of the config `text`, as the Daemon reads it, and what it found wrong.
fn daemon_reads(text: &str) -> (Settings, usize) {
    let config = kotodamad::config::parse(text).expect("the config reads as TOML");
    let mut report = Report::new();
    let settings = Settings::from_config(&config, &mut report);
    (settings, report.into_problems().len())
}

#[test]
fn the_daemon_reads_what_the_items_write_as_meant() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(setting::FILE);
    fs::write(&file, SEED).unwrap();

    run(OFF, RUN, &BTreeMap::new(), &file).unwrap();
    run(FOR, RUN, &typed("9223372036854775807"), &file).unwrap();
    let (limited, limited_problems) = daemon_reads(&fs::read_to_string(&file).unwrap());
    run(FOR, RUN, &typed("always"), &file).unwrap();
    let (always, always_problems) = daemon_reads(&fs::read_to_string(&file).unwrap());

    assert_eq!((limited_problems, always_problems), (0, 0));
    assert!(!limited.enabled);
    assert_eq!(limited.fresh, Some(Duration::from_secs(i64::MAX.unsigned_abs())));
    assert!(!always.enabled);
    assert_eq!(always.fresh, None);
}

#[test]
fn kubaos_defaults_are_the_daemons_own() {
    let text = include_str!("../../../../config/kotodama/kubaos.toml");
    let (settings, problems) = daemon_reads(text);
    let stated: toml_edit::DocumentMut = text.parse().unwrap();

    assert_eq!(problems, 0);
    assert_eq!(stated["selected_text"]["enabled"].as_bool(), Some(true));
    assert!(stated["selected_text"].get("fresh_seconds").is_none());
    assert_eq!(settings, Settings::default());
    assert_eq!(settings.fresh, None);
    assert_eq!(setting::DEFAULT_ENABLED, Settings::default().enabled);
}

/// A menu file in the folder the Daemon reads last, with `others` beside it, and those folders.
fn layered(others: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf, Vec<PathBuf>) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("kotodama");
    fs::create_dir_all(&dir).unwrap();
    for (name, text) in others {
        fs::write(dir.join(name), text).unwrap();
    }
    let file = dir.join("user.toml");
    (root, file, vec![dir])
}

#[test]
fn always_says_which_file_still_sets_a_limit() {
    let (_root, file, dirs) = layered(&[("home-manager.toml", "[selected_text]\nfresh_seconds = 30\n")]);
    fs::write(&file, "[selected_text]\nfresh_seconds = 10\n").unwrap();

    let err = super::run(FOR, RUN, &typed("always"), &file, &dirs).unwrap_err();

    assert_eq!(
        err,
        format!(
            "Your menu settings set no limit now, but {} still sets fresh_seconds = 30",
            dirs[0].join("home-manager.toml").display()
        )
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "[selected_text]\n");
}

#[test]
fn seconds_a_later_file_overrides_say_which_file_wins() {
    let (_root, file, dirs) = layered(&[("zz-site.toml", "[selected_text]\nfresh_seconds = 30\n")]);

    let err = super::run(FOR, RUN, &typed("600"), &file, &dirs).unwrap_err();

    assert_eq!(
        err,
        format!(
            "Your menu settings say 600 seconds, but {} sets fresh_seconds = 30, which wins",
            dirs[0].join("zz-site.toml").display()
        )
    );
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "[selected_text]\nfresh_seconds = 600\n"
    );
}

#[test]
fn a_limit_an_earlier_file_sets_gives_way_to_the_users_seconds_quietly() {
    let (_root, file, dirs) = layered(&[("home-manager.toml", "[selected_text]\nfresh_seconds = 30\n")]);

    let ran = super::run(FOR, RUN, &typed("600"), &file, &dirs).unwrap();

    assert_eq!(ran, Ran::Close);
}
