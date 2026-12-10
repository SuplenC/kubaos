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
fn a_chain_of_two_links_stays_and_the_last_target_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join(FILE);
    std::os::unix::fs::symlink("middle.toml", &link).unwrap();
    std::os::unix::fs::symlink("dotfiles/menu.toml", dir.path().join("middle.toml")).unwrap();

    set_enabled(&link, false).unwrap();

    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert!(
        fs::symlink_metadata(dir.path().join("middle.toml"))
            .unwrap()
            .is_symlink()
    );
    assert_eq!(
        read(&dir.path().join("dotfiles/menu.toml")),
        "[selected_text]\nenabled = false\n"
    );
}

#[test]
fn a_loop_of_links_is_refused_and_left_as_it_is() {
    // Reading the file through the loop fails before anything is written.
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join(FILE);
    let other = dir.path().join("other.toml");
    std::os::unix::fs::symlink("other.toml", &link).unwrap();
    std::os::unix::fs::symlink(FILE, &other).unwrap();

    let err = set_enabled(&link, false).unwrap_err();

    assert!(matches!(err, SettingError::Read(_)), "{err:?}");
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert!(fs::symlink_metadata(&other).unwrap().is_symlink());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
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

/// The two config folders the Daemon reads in a session, least important first, in `root`.
fn config_dirs(root: &Path) -> Vec<PathBuf> {
    vec![root.join("etc/xdg/kotodama"), root.join("config/kotodama")]
}

/// Writes `files`, each a path under `root` and its text.
fn write_all(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("make the folder");
        fs::write(path, text).expect("write the file");
    }
}

/// Whether the Daemon's own loader leaves the Selected text on for `dirs`.
fn daemon_enabled(dirs: &[PathBuf]) -> bool {
    let config = kotodamad::config::load(dirs).expect("the config loads");
    let mut report = kotodamad::problem::Report::new();
    kotodamad::selected_text::Settings::from_config(&config, &mut report).enabled
}

#[test]
fn the_merged_reading_is_what_the_daemon_loads() {
    let cases: [&[(&str, &str)]; 9] = [
        &[],
        &[("config/kotodama/user.toml", "[selected_text]\nenabled = false\n")],
        // A home-manager setting sorts before KubaOS's own file, whose `true` wins over it.
        &[
            (
                "config/kotodama/home-manager.toml",
                "[selected_text]\nenabled = false\n",
            ),
            ("config/kotodama/kubaos.toml", "[selected_text]\nenabled = true\n"),
            ("config/kotodama/user.toml", "[selected_text]\nfresh_seconds = 20\n"),
        ],
        &[
            ("config/kotodama/kubaos.toml", "[selected_text]\nenabled = true\n"),
            (
                "config/kotodama/home-manager.toml",
                "[selected_text]\nenabled = false\n",
            ),
        ],
        // Without the key at home, the system's file stands.
        &[
            ("etc/xdg/kotodama/site.toml", "[selected_text]\nenabled = false\n"),
            ("config/kotodama/user.toml", "[selected_text]\nfresh_seconds = 20\n"),
        ],
        &[
            ("etc/xdg/kotodama/site.toml", "[selected_text]\nenabled = false\n"),
            ("config/kotodama/user.toml", "selected_text = { enabled = true }\n"),
        ],
        // Anything but a table replaces an earlier table whole.
        &[
            ("config/kotodama/a.toml", "[selected_text]\nenabled = false\n"),
            ("config/kotodama/b.toml", "selected_text = 1\n"),
        ],
        // A value that isn't true or false leaves the default, whatever came before it.
        &[
            ("config/kotodama/a.toml", "[selected_text]\nenabled = false\n"),
            ("config/kotodama/b.toml", "[selected_text]\nenabled = \"no\"\n"),
        ],
        // Only `*.toml` files count.
        &[("config/kotodama/user.toml.new", "[selected_text]\nenabled = false\n")],
    ];
    for files in cases {
        let root = tempfile::tempdir().expect("a folder");
        write_all(root.path(), files);
        let dirs = config_dirs(root.path());

        assert_eq!(read_merged(&dirs), Some(daemon_enabled(&dirs)), "{files:?}");
    }
}

#[test]
fn the_user_layer_file_is_read_through_its_link_in_the_daemons_folder() {
    let root = tempfile::tempdir().expect("a folder");
    write_all(
        root.path(),
        &[(
            "config/kubaos/menu/kotodama/user.toml",
            "[selected_text]\nenabled = false\n",
        )],
    );
    fs::create_dir_all(root.path().join("config/kotodama")).expect("make the folder");
    std::os::unix::fs::symlink(
        "../kubaos/menu/kotodama/user.toml",
        root.path().join("config/kotodama/user.toml"),
    )
    .expect("link the file");

    assert_eq!(read_merged(&config_dirs(root.path())), Some(false));
}

#[test]
fn a_file_the_daemon_cannot_load_gives_no_reading() {
    let root = tempfile::tempdir().expect("a folder");
    write_all(
        root.path(),
        &[
            ("config/kotodama/kubaos.toml", "[selected_text]\nenabled = true\n"),
            ("config/kotodama/user.toml", "[selected_text\n"),
        ],
    );

    assert_eq!(read_merged(&config_dirs(root.path())), None);
}

#[test]
fn the_daemons_folders_are_found_as_the_daemon_finds_them() {
    let home = Some(PathBuf::from("/home/me/.config"));

    assert_eq!(
        daemon_dirs_from(None, None, home.clone()),
        [Path::new("/etc/xdg/kotodama"), Path::new("/home/me/.config/kotodama")]
    );
    assert_eq!(
        daemon_dirs_from(None, Some("/first:/second:".into()), home.clone()),
        [
            Path::new("/second/kotodama"),
            Path::new("/first/kotodama"),
            Path::new("/home/me/.config/kotodama")
        ]
    );
    assert_eq!(
        daemon_dirs_from(Some("/only".into()), None, home.clone()),
        [Path::new("/only")]
    );
    assert_eq!(
        daemon_dirs_from(Some("".into()), Some("".into()), home),
        [Path::new("/etc/xdg/kotodama"), Path::new("/home/me/.config/kotodama")]
    );
    assert_eq!(daemon_dirs_from(None, None, None), [] as [PathBuf; 0]);
    // The Daemon falls back to the default for a value that isn't UTF-8, not reading a part.
    let not_utf8 = std::os::unix::ffi::OsStringExt::from_vec(b"/first:/se\xffcond".to_vec());
    assert_eq!(
        daemon_dirs_from(None, Some(not_utf8), Some(PathBuf::from("/home/me/.config"))),
        [Path::new("/etc/xdg/kotodama"), Path::new("/home/me/.config/kotodama")]
    );
    assert_eq!(read_merged(&[]), None);
}

#[test]
fn this_environment_gives_the_daemons_own_folders() {
    if let Ok(dirs) = kotodamad::paths::config_dirs(None) {
        assert_eq!(daemon_dirs(), dirs);
    }
}

#[test]
fn removing_the_limit_takes_out_only_its_key_and_keeps_the_comments() {
    let text = "\
# Mine.
[selected_text]
# Quieter.
enabled = false  # for now
fresh_seconds = 10

[extensions.kubaos]
hide = [\"bluetooth\"]  # never used
";
    let (_dir, path) = file(text);

    unset_fresh_seconds(&path).unwrap();

    assert_eq!(read(&path), text.replace("fresh_seconds = 10\n", ""));
}

#[test]
fn removing_the_limit_set_in_the_seeded_file_gives_back_the_seeded_file() {
    let (_dir, path) = file(SEEDED);
    set_fresh_seconds(&path, 45).unwrap();

    unset_fresh_seconds(&path).unwrap();

    assert_eq!(read(&path), SEEDED);
}

#[test]
fn a_table_left_empty_below_others_goes_with_its_key() {
    let (_dir, path) = file("[extensions.kubaos]\nhide = []\n\n[selected_text]\nfresh_seconds = 10\n");

    unset_fresh_seconds(&path).unwrap();

    assert_eq!(read(&path), "[extensions.kubaos]\nhide = []\n");
}

#[test]
fn a_table_left_empty_above_others_goes_unless_comments_head_it() {
    let (_bare_dir, bare) = file("[selected_text]\nfresh_seconds = 10\n\n[extensions.kubaos]\nhide = []\n");
    let commented = "# Mine.\n[selected_text]\nfresh_seconds = 10\n\n[extensions.kubaos]\nhide = []\n";
    let (_commented_dir, kept) = file(commented);

    unset_fresh_seconds(&bare).unwrap();
    unset_fresh_seconds(&kept).unwrap();

    assert_eq!(read(&bare), "[extensions.kubaos]\nhide = []\n");
    assert_eq!(read(&kept), commented.replace("fresh_seconds = 10\n", ""));
}

#[test]
fn removing_the_limit_from_an_inline_or_dotted_table_leaves_no_empty_one() {
    let (_inline_dir, inline) = file("selected_text = { enabled = true, fresh_seconds = 20 }\n");
    let (_alone_dir, alone) = file("selected_text = { fresh_seconds = 20 }\nother = 1\n");
    let (_dotted_dir, dotted) = file("selected_text.fresh_seconds = 20\nother = 1\n");

    for path in [&inline, &alone, &dotted] {
        unset_fresh_seconds(path).unwrap();
    }

    assert_eq!(read(&inline), "selected_text = { enabled = true }\n");
    assert_eq!(read(&alone), "other = 1\n");
    assert_eq!(read(&dotted), "other = 1\n");
}

#[test]
fn with_no_limit_in_the_file_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join(FILE);
    let (_seeded_dir, seeded) = file(SEEDED);

    unset_fresh_seconds(&missing).unwrap();
    unset_fresh_seconds(&seeded).unwrap();

    assert!(!missing.exists());
    assert_eq!(read(&seeded), SEEDED);
}

#[test]
fn a_limit_in_a_selected_text_that_is_no_table_is_left_as_it_is() {
    let (_dir, path) = file("selected_text = 3\n");

    let err = unset_fresh_seconds(&path).unwrap_err();

    assert!(matches!(err, SettingError::NotATable), "{err:?}");
    assert_eq!(read(&path), "selected_text = 3\n");
}
