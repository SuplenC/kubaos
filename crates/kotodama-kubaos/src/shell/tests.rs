use std::fs;

use super::*;

const SEED: &str = include_str!("../../../../user-layer/desktop/quickshell/settings.json");

fn parsed(text: &str) -> serde_json::Value {
    serde_json::from_str(&uncommented(text)).expect("the settings read as JSON")
}

#[test]
fn the_seed_leaves_the_flicker_on() {
    assert_eq!(flicker(SEED), None);
}

#[test]
fn setting_a_key_in_the_seed_keeps_its_comments_and_examples() {
    let set = with(SEED, FLICKER_KEY, false).unwrap();

    assert_eq!(flicker(&set), Some(false));
    assert_eq!(parsed(&set), serde_json::json!({ "neonFlicker": false }));
    for line in SEED.lines().filter(|line| line.trim_start().starts_with("//")) {
        assert!(set.contains(line), "lost {line:?}");
    }
}

#[test]
fn setting_a_key_that_is_set_changes_its_value_in_place() {
    let text = "{\n  \"neonFlicker\": false,\n  \"menuMotion\": \"fades\"\n}\n";

    let set = with(text, FLICKER_KEY, true).unwrap();

    assert_eq!(set, "{\n  \"neonFlicker\": true,\n  \"menuMotion\": \"fades\"\n}\n");
}

#[test]
fn a_key_added_beside_others_takes_its_comma() {
    let text = "// mine\n{ \"menuMotion\": \"fades\" }\n";

    let set = with(text, FLICKER_KEY, false).unwrap();

    assert_eq!(
        parsed(&set),
        serde_json::json!({ "menuMotion": "fades", "neonFlicker": false })
    );
    assert!(set.starts_with("// mine\n"));
}

#[test]
fn a_key_added_after_an_uncommented_example_takes_its_comma() {
    let text = SEED.replace("  // \"menuMotion\": \"full\"", "  \"menuMotion\": \"full\"");

    let set = with(&text, FLICKER_KEY, false).unwrap();

    assert_eq!(
        parsed(&set),
        serde_json::json!({ "menuMotion": "full", "neonFlicker": false })
    );
}

#[test]
fn a_key_on_one_line_with_others_is_left_alone() {
    let one_line = "{\"menuMotion\": \"fades\", \"neonFlicker\": true}\n";
    let leading = "{\n  \"neonFlicker\": true, \"menuMotion\": \"full\"\n}\n";

    assert!(matches!(
        with(one_line, FLICKER_KEY, false),
        Err(SettingsError::Crowded)
    ));
    assert!(matches!(with(leading, FLICKER_KEY, false), Err(SettingsError::Crowded)));
}

#[test]
fn an_empty_file_gets_an_object_of_its_own() {
    let set = with("", FLICKER_KEY, false).unwrap();

    assert_eq!(parsed(&set), serde_json::json!({ "neonFlicker": false }));
}

#[test]
fn a_file_that_doesnt_read_is_left_alone() {
    let broken = "{ \"menuMotion\": }\n";

    assert!(with(broken, FLICKER_KEY, false).is_err());
}

#[test]
fn the_item_turns_the_flicker_off_and_on_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("desktop/quickshell/settings.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, SEED).unwrap();

    run(FLICKER, OFF, &file).unwrap();
    assert_eq!(flicker(&fs::read_to_string(&file).unwrap()), Some(false));
    run(FLICKER, TOGGLE, &file).unwrap();
    assert_eq!(flicker(&fs::read_to_string(&file).unwrap()), Some(true));
    run(FLICKER, ON, &file).unwrap();
    assert_eq!(flicker(&fs::read_to_string(&file).unwrap()), Some(true));
}

#[test]
fn the_item_makes_the_file_when_there_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("desktop/quickshell/settings.json");

    run(FLICKER, OFF, &file).unwrap();

    assert_eq!(flicker(&fs::read_to_string(&file).unwrap()), Some(false));
}

#[test]
fn the_seed_leaves_the_bell_to_show_only_with_notifications() {
    assert_eq!(value(SEED, BELL_KEY), None);
}

#[test]
fn the_bell_item_turns_always_show_the_bell_on_and_off_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let read = || value(&fs::read_to_string(&file).unwrap(), BELL_KEY);

    run(BELL, TOGGLE, &file).unwrap();
    assert_eq!(read(), Some(true));
    run(BELL, TOGGLE, &file).unwrap();
    assert_eq!(read(), Some(false));
    run(BELL, ON, &file).unwrap();
    assert_eq!(read(), Some(true));
}

#[test]
fn the_bell_item_leaves_the_stutter_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    run(FLICKER, OFF, &file).unwrap();

    run(BELL, ON, &file).unwrap();

    assert_eq!(flicker(&fs::read_to_string(&file).unwrap()), Some(false));
}

#[test]
fn the_bell_item_is_found_by_what_people_type() {
    let item = items()
        .into_iter()
        .find(|item| item.id == BELL)
        .expect("the bell's Item");

    assert!(item.title.contains("Always show the bell"));
    assert!(item.keywords.iter().any(|word| word == "notifications"));
    assert_eq!(ids().len(), items().len());
}

#[test]
fn an_item_that_isnt_a_shell_setting_is_refused() {
    let dir = tempfile::tempdir().unwrap();

    assert!(run("wallpaper", TOGGLE, &dir.path().join("settings.json")).is_err());
}

#[test]
fn the_flicker_item_is_found_by_what_people_type() {
    let item = items().remove(0);

    assert_eq!(item.id, FLICKER);
    assert!(item.title.contains("Neon flicker"));
    assert!(item.keywords.iter().any(|word| word == "stutter"));
    assert_eq!(
        item.actions.iter().map(|action| action.id.as_str()).collect::<Vec<_>>(),
        [TOGGLE, ON, OFF]
    );
}

#[test]
fn the_seed_leaves_the_bar_in_its_default_layout() {
    assert_eq!(word(SEED, BAR_KEY), None);
}

#[test]
fn the_bar_item_goes_through_the_layouts_and_picks_one_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, SEED).unwrap();
    let read = || word(&fs::read_to_string(&file).unwrap(), BAR_KEY);

    for layout in ["floating", "islands", "bar"] {
        run(BAR, NEXT, &file).unwrap();
        assert_eq!(read().as_deref(), Some(layout));
    }
    run(BAR, "islands", &file).unwrap();
    assert_eq!(read().as_deref(), Some("islands"));
}

#[test]
fn a_bar_layout_the_shell_doesnt_have_goes_to_the_one_after_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, "{\n  \"barLayout\": \"dock\"\n}\n").unwrap();

    run(BAR, NEXT, &file).unwrap();

    assert_eq!(
        word(&fs::read_to_string(&file).unwrap(), BAR_KEY).as_deref(),
        Some("floating")
    );
}

#[test]
fn the_bar_item_has_an_action_for_every_layout_and_no_switch() {
    let dir = tempfile::tempdir().unwrap();
    let item = items().into_iter().find(|item| item.id == BAR).expect("the bar's Item");

    assert_eq!(
        item.actions.iter().map(|action| action.id.as_str()).collect::<Vec<_>>(),
        [NEXT, "bar", "floating", "islands"]
    );
    assert!(run(BAR, TOGGLE, &dir.path().join("settings.json")).is_err());
}

#[test]
fn the_seed_leaves_the_workspaces_their_default_marks() {
    assert_eq!(word(SEED, MARKS_KEY), None);
    assert_eq!(value(SEED, ONLY_CURRENT_KEY), None);
}

#[test]
fn the_marks_item_goes_through_the_marks_and_picks_one_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, SEED).unwrap();
    let read = || word(&fs::read_to_string(&file).unwrap(), MARKS_KEY);

    for marks in ["numbers", "kanji", "dots", "dashes", "dotdash"] {
        run(MARKS, NEXT, &file).unwrap();
        assert_eq!(read().as_deref(), Some(marks));
    }
    run(MARKS, "kanji", &file).unwrap();
    assert_eq!(read().as_deref(), Some("kanji"));
}

#[test]
fn the_only_current_item_turns_on_and_off_and_leaves_the_marks() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    run(MARKS, "numbers", &file).unwrap();

    run(ONLY_CURRENT, TOGGLE, &file).unwrap();

    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(value(&text, ONLY_CURRENT_KEY), Some(true));
    assert_eq!(word(&text, MARKS_KEY).as_deref(), Some("numbers"));
}
