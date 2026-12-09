use std::fs;

use super::*;

const SEEDED: &str = "\
# Your Command menu (Kotodama) settings.
#
# [extensions.kubaos]
# hide = [\"bluetooth\"]
";

fn file(text: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join(FILE);
    fs::write(&path, text).expect("write the settings");
    (dir, path)
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).expect("read the settings")
}

#[test]
fn it_is_on_without_the_file_and_without_the_key() {
    let dir = tempfile::tempdir().unwrap();
    let (_seeded, seeded) = file(SEEDED);

    assert!(read_enabled(&dir.path().join(FILE)).unwrap());
    assert!(read_enabled(&seeded).unwrap());
}

#[test]
fn it_reads_as_the_file_sets_it() {
    let (_off, off) = file("[selected_text]\nenabled = false\n");
    let (_dotted, dotted) = file("selected_text.enabled = false\n");
    let (_inline, inline) = file("selected_text = { enabled = true }\n");

    assert!(!read_enabled(&off).unwrap());
    assert!(!read_enabled(&dotted).unwrap());
    assert!(read_enabled(&inline).unwrap());
}

#[test]
fn a_value_that_is_no_boolean_reads_as_the_default_as_the_daemon_takes_it() {
    let (_dir, path) = file("[selected_text]\nenabled = \"no\"\n");

    assert!(read_enabled(&path).unwrap());
}

#[test]
fn a_file_that_is_no_toml_has_no_reading() {
    let (_dir, path) = file("[selected_text\n");

    assert!(matches!(read_enabled(&path), Err(SettingError::Toml(_))));
}

#[test]
fn turning_it_off_in_the_seeded_file_adds_the_table_below_its_comments() {
    let (_dir, path) = file(SEEDED);

    set_enabled(&path, false).unwrap();

    assert_eq!(read(&path), format!("{SEEDED}\n[selected_text]\nenabled = false\n"));
    assert!(!read_enabled(&path).unwrap());
}

#[test]
fn turning_it_on_again_changes_the_value_in_place_and_keeps_its_comment() {
    let text = "\
# Mine.
[extensions.kubaos]
hide = [\"bluetooth\"]  # never used

[selected_text]
# Quieter.
enabled = false  # for now
fresh_seconds = 10
";
    let (_dir, path) = file(text);

    set_enabled(&path, true).unwrap();

    assert_eq!(read(&path), text.replace("enabled = false", "enabled = true"));
}

#[test]
fn a_new_key_goes_into_the_table_the_file_has() {
    let (_dir, path) = file("[selected_text]\nenabled = true\n\n[extensions.kubaos]\nhide = []\n");

    set_fresh_seconds(&path, 45).unwrap();

    assert_eq!(
        read(&path),
        "[selected_text]\nenabled = true\nfresh_seconds = 45\n\n[extensions.kubaos]\nhide = []\n"
    );
}

#[test]
fn a_dotted_key_is_set_as_a_dotted_key() {
    let (_dir, path) = file("selected_text.enabled = true\n");

    set_enabled(&path, false).unwrap();

    assert_eq!(read(&path), "selected_text.enabled = false\n");
}

#[test]
fn the_file_is_made_when_there_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("menu/kotodama").join(FILE);

    set_fresh_seconds(&path, 30).unwrap();

    assert_eq!(read(&path), "[selected_text]\nfresh_seconds = 30\n");
}

#[test]
fn a_file_that_is_no_toml_is_left_as_it_is() {
    let (_dir, path) = file("[selected_text\nenabled = true\n");

    let err = set_enabled(&path, false).unwrap_err();

    assert!(matches!(err, SettingError::Toml(_)), "{err:?}");
    assert_eq!(read(&path), "[selected_text\nenabled = true\n");
}

#[test]
fn a_selected_text_that_is_no_table_is_left_as_it_is() {
    let (_dir, path) = file("selected_text = 3\n");

    let err = set_enabled(&path, false).unwrap_err();

    assert!(matches!(err, SettingError::NotATable), "{err:?}");
    assert_eq!(read(&path), "selected_text = 3\n");
}

#[test]
fn a_linked_file_stays_a_link_and_its_target_changes() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("dotfiles.toml");
    fs::write(&target, "").unwrap();
    let link = dir.path().join(FILE);
    std::os::unix::fs::symlink(&target, &link).unwrap();

    set_enabled(&link, false).unwrap();

    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(read(&target), "[selected_text]\nenabled = false\n");
}

#[test]
fn the_file_is_under_the_menu_folder_of_the_user_layer() {
    assert_eq!(
        path_in(Path::new("/home/tester/.config")),
        Path::new("/home/tester/.config/kubaos/menu/kotodama/user.toml")
    );
}

#[test]
fn a_key_goes_into_an_inline_table_as_one_of_its_keys() {
    let (_dir, path) = file("selected_text = { enabled = true }\n");

    set_fresh_seconds(&path, 20).unwrap();

    assert_eq!(read(&path), "selected_text = { enabled = true, fresh_seconds = 20 }\n");
    assert!(read_enabled(&path).unwrap());
}

#[test]
fn a_dangling_link_stays_a_link_and_its_target_is_made() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join(FILE);
    std::os::unix::fs::symlink("dotfiles/menu.toml", &link).unwrap();

    set_enabled(&link, false).unwrap();

    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(
        read(&dir.path().join("dotfiles/menu.toml")),
        "[selected_text]\nenabled = false\n"
    );
}

#[test]
fn the_file_keeps_its_mode() {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, path) = file("");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

    set_enabled(&path, false).unwrap();

    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn a_write_that_fails_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join(FILE);
    fs::create_dir(&target).unwrap();
    fs::write(target.join("in-the-way"), "").unwrap();

    assert!(replace(&target, "[selected_text]\n").is_err());

    let left: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left, [FILE]);
}
