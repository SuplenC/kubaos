use std::fs;
use std::path::Path;

use kubaos_power::settings::CpuScheduler;
use kubaos_power::settings::Settings as PowerSettings;
use tempfile::TempDir;

use super::*;

const MANIFEST: &str = r#"
[group.base]
summary = "Base"
packages = ["zsh"]

[group.docker]
summary = "Docker"
optional = "on"
packages = ["docker-ce"]

[group.chrome]
summary = "Chrome"
optional = "on"
packages = ["google-chrome-stable"]

[group.piv]
summary = "PIV"
optional = "off"
packages = ["pcscd"]
"#;

/// A machine in a temporary folder: every place a state is read from under it, none of it there
/// yet.
struct Machine {
    dir: TempDir,
}

impl Machine {
    fn new() -> Self {
        Machine {
            dir: tempfile::tempdir().expect("a temporary folder"),
        }
    }

    fn places(&self) -> Places {
        let root = self.dir.path();
        Places {
            apt_choices: root.join("etc/kubaos/apt-groups"),
            apt_manifest: root.join("usr/share/kubaos/system/packages.toml"),
            config_home: Some(root.join("config")),
            keep_awake: Some(root.join("run/kubaos-keep-awake.json")),
            proxy: Some(root.join("run/kubaos-proxy.json")),
            dnd: Some(root.join("run/kubaos-dnd.json")),
            preview: Some(root.join("state/kubaos/preview.json")),
            shell_state: Some(root.join("state/quickshell/kubaos.json")),
            wallpaper: Some(root.join("home/.local/state/theme/wallpaper")),
            home: Some(root.join("home")),
            wallpaper_sets: root.join("sets"),
            menu_config: vec![root.join("etc/xdg/kotodama"), root.join("config/kotodama")],
        }
    }

    fn write(&self, path: impl AsRef<Path>, text: &str) {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("make the folder");
        fs::write(path, text).expect("write the file");
    }

    fn read(&self) -> States {
        States::read(&self.places())
    }
}

fn on(value: bool) -> Reading {
    Reading::Bool(value)
}

fn word(value: &str) -> Reading {
    Reading::Word(value.to_owned())
}

#[test]
fn an_optional_package_group_follows_the_users_choice_else_its_default() {
    let machine = Machine::new();
    machine.write("usr/share/kubaos/system/packages.toml", MANIFEST);
    machine.write("etc/kubaos/apt-groups", "# Optional groups\nchrome=off\npiv=on\n");

    let states = machine.read();

    assert_eq!(states.get("packages.chrome"), Some(&on(false)));
    assert_eq!(states.get("packages.piv"), Some(&on(true)));
    assert_eq!(states.get("packages.docker"), Some(&on(true)));
    assert_eq!(states.get("packages.base"), None);
}

#[test]
fn without_a_choices_file_every_optional_group_is_at_its_default() {
    let machine = Machine::new();
    machine.write("usr/share/kubaos/system/packages.toml", MANIFEST);

    let states = machine.read();

    assert_eq!(states.get("packages.chrome"), Some(&on(true)));
    assert_eq!(states.get("packages.piv"), Some(&on(false)));
}

#[test]
fn without_the_manifest_only_the_groups_the_user_chose_are_known() {
    let machine = Machine::new();
    machine.write("etc/kubaos/apt-groups", "chrome=on\n");

    let states = machine.read();

    assert_eq!(states.get("packages.chrome"), Some(&on(true)));
    assert_eq!(states.get("packages.docker"), None);
}

#[test]
fn a_manifest_that_does_not_parse_leaves_only_the_choices() {
    let machine = Machine::new();
    machine.write("usr/share/kubaos/system/packages.toml", "[group.chrome\n");
    machine.write("etc/kubaos/apt-groups", "piv=on\n");

    let states = machine.read();

    assert_eq!(states.get("packages.piv"), Some(&on(true)));
    assert_eq!(states.get("packages.chrome"), None);
}

#[test]
fn the_files_settings_are_their_flag_files() {
    let machine = Machine::new();

    let before = machine.read();
    machine.write("config/kubaos/desktop/files/tidy-downloads", "");
    machine.write("config/kubaos/desktop/files/no-automount", "");
    machine.write("config/kubaos/desktop/files/no-folder-sizes", "");
    let after = machine.read();

    assert_eq!(before.get(TIDY_DAILY), Some(&on(false)));
    assert_eq!(before.get(AUTOMOUNT), Some(&on(true)));
    assert_eq!(after.get(TIDY_DAILY), Some(&on(true)));
    assert_eq!(after.get(AUTOMOUNT), Some(&on(false)));
    assert_eq!(before.get(FOLDER_SIZES), Some(&on(true)));
    assert_eq!(after.get(FOLDER_SIZES), Some(&on(false)));
}

#[test]
fn apps_open_where_launched_until_its_off_file_exists() {
    let machine = Machine::new();

    let before = machine.read();
    machine.write("config/kubaos/desktop/workspaces/no-open-where-launched", "");
    let after = machine.read();

    assert_eq!(before.get(OPEN_WHERE_LAUNCHED), Some(&on(true)));
    assert_eq!(after.get(OPEN_WHERE_LAUNCHED), Some(&on(false)));
}

#[test]
fn the_greeting_is_on_until_its_off_file_exists() {
    let machine = Machine::new();

    let before = machine.read();
    machine.write("config/kubaos/terminal/zsh/no-greeting", "");
    let after = machine.read();

    assert_eq!(before.get(GREETING), Some(&on(true)));
    assert_eq!(after.get(GREETING), Some(&on(false)));
}

#[test]
fn the_phone_link_is_on_while_its_file_exists() {
    let machine = Machine::new();

    let before = machine.read();
    machine.write("config/kubaos/desktop/phone/phone-link", "");
    let after = machine.read();

    assert_eq!(before.get(PHONE_LINK), Some(&on(false)));
    assert_eq!(after.get(PHONE_LINK), Some(&on(true)));
}

#[test]
fn each_part_of_the_update_is_on_until_its_off_file_exists() {
    let machine = Machine::new();

    let before = machine.read();
    machine.write("config/kubaos/desktop/update/no-nix", "");
    machine.write("config/kubaos/desktop/update/no-firmware", "");
    let after = machine.read();

    for state in [UPDATE_BITWARDEN, UPDATE_NIX, FIRMWARE] {
        assert_eq!(before.get(state), Some(&on(true)), "{state}");
    }
    assert_eq!(after.get(UPDATE_BITWARDEN), Some(&on(true)));
    assert_eq!(after.get(UPDATE_NIX), Some(&on(false)));
    assert_eq!(after.get(FIRMWARE), Some(&on(false)));
}

#[test]
fn the_audio_switches_are_on_while_their_flag_files_exist() {
    let machine = Machine::new();

    let before = machine.read();
    machine.write("config/kubaos/desktop/audio/noise-suppression", "");
    machine.write("config/kubaos/desktop/audio/takeover", "");
    let after = machine.read();

    for state in [NOISE_SUPPRESSION, ECHO_CANCELLATION, TAKEOVER] {
        assert_eq!(before.get(state), Some(&on(false)), "{state}");
    }
    assert_eq!(after.get(NOISE_SUPPRESSION), Some(&on(true)));
    assert_eq!(after.get(ECHO_CANCELLATION), Some(&on(false)));
    assert_eq!(after.get(TAKEOVER), Some(&on(true)));
}

#[test]
fn the_mac_accents_are_the_keyboard_settings_and_unknown_when_they_do_not_read() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write("config/kubaos/desktop/keyboard/keyboard.toml", "mac_accents = false\n");
    let off = machine.read();
    machine.write("config/kubaos/desktop/keyboard/keyboard.toml", "mac_accents = 3\n");
    let broken = machine.read();

    assert_eq!(missing.get(MAC_ACCENTS), Some(&on(true)));
    assert_eq!(off.get(MAC_ACCENTS), Some(&on(false)));
    assert_eq!(broken.get(MAC_ACCENTS), None);
}

#[test]
fn the_weather_and_the_bars_are_the_clock_settings_and_unknown_when_they_do_not_read() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write("config/kubaos/desktop/clock/clock.toml", "bar_weather = false\n");
    let bar_off = machine.read();
    machine.write("config/kubaos/desktop/clock/clock.toml", "warnings = false\n");
    let warnings_off = machine.read();
    machine.write("config/kubaos/desktop/clock/clock.toml", "weather = 3\n");
    let broken = machine.read();

    assert_eq!(missing.get(WEATHER), Some(&on(true)));
    assert_eq!(missing.get(BAR_WEATHER), Some(&on(true)));
    assert_eq!(bar_off.get(WEATHER), Some(&on(true)));
    assert_eq!(bar_off.get(BAR_WEATHER), Some(&on(false)));
    assert_eq!(broken.get(WEATHER), None);
    assert_eq!(broken.get(BAR_WEATHER), None);
    assert_eq!(values(WEATHER), Some(Values::Bool));
    assert_eq!(values(BAR_WEATHER), Some(Values::Bool));
    assert_eq!(missing.get(WARNINGS), Some(&on(true)));
    assert_eq!(warnings_off.get(WARNINGS), Some(&on(false)));
    assert_eq!(broken.get(WARNINGS), None);
    assert_eq!(values(WARNINGS), Some(Values::Bool));
}

#[test]
fn keep_awake_is_its_state_files_active_and_unknown_when_it_does_not_read() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write("run/kubaos-keep-awake.json", r#"{"active": true, "until": 0}"#);
    let held = machine.read();
    machine.write("run/kubaos-keep-awake.json", "{\"active\": tr");
    let broken = machine.read();

    assert_eq!(missing.get(KEEP_AWAKE), Some(&on(false)));
    assert_eq!(held.get(KEEP_AWAKE), Some(&on(true)));
    assert_eq!(broken.get(KEEP_AWAKE), None);
}

#[test]
fn the_proxy_is_on_while_the_user_wants_it_and_unknown_without_its_file() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write(
        "run/kubaos-proxy.json",
        r#"{"configured": true, "wanted": true, "on": false}"#,
    );
    let wanted = machine.read();
    machine.write(
        "run/kubaos-proxy.json",
        r#"{"configured": true, "wanted": false, "on": false}"#,
    );
    let unwanted = machine.read();

    assert_eq!(missing.get(PROXY), None);
    assert_eq!(wanted.get(PROXY), Some(&on(true)));
    assert_eq!(unwanted.get(PROXY), Some(&on(false)));
}

#[test]
fn the_local_network_is_let_through_the_kill_switch_until_the_profile_blocks_it() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write(
        "config/kubaos/desktop/network/proxy.toml",
        "[tunnel]\nkill_switch = true\n",
    );
    let unsaid = machine.read();
    machine.write(
        "config/kubaos/desktop/network/proxy.toml",
        "[tunnel]\nallow_local_network = false\n",
    );
    let blocked = machine.read();
    machine.write(
        "config/kubaos/desktop/network/proxy.toml",
        "[tunnel]\nallow_local_network = \"no\"\n",
    );
    let broken = machine.read();

    assert_eq!(missing.get(PROXY_LOCAL_NETWORK), Some(&on(true)));
    assert_eq!(unsaid.get(PROXY_LOCAL_NETWORK), Some(&on(true)));
    assert_eq!(blocked.get(PROXY_LOCAL_NETWORK), Some(&on(false)));
    assert_eq!(broken.get(PROXY_LOCAL_NETWORK), None);
}

#[test]
fn do_not_disturb_is_its_state_files_on_and_unknown_without_the_shell() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write(
        "run/kubaos-dnd.json",
        r#"{"on": true, "manual": false, "reason": "sharing"}"#,
    );
    let sharing = machine.read();
    machine.write("run/kubaos-dnd.json", r#"{"on": false, "manual": false, "reason": ""}"#);
    let off = machine.read();

    assert_eq!(missing.get(DND), None);
    assert_eq!(sharing.get(DND), Some(&on(true)));
    assert_eq!(off.get(DND), Some(&on(false)));
}

#[test]
fn held_is_on_while_the_user_flakes_hold_file_holds_a_package() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write(
        "config/kubaos/home/kubaos.d/held.toml",
        "[held.discord]\npath = \"/nix/store/84k7g556fj4ib11413jna62l3hgfzyna-discord-1.0.159\"\nfailed = \"/nix/store/b2q-discord.drv\"\n",
    );
    let holding = machine.read();
    machine.write("config/kubaos/home/kubaos.d/held.toml", "held = 1\n");
    let broken = machine.read();

    assert_eq!(missing.get(HELD), Some(&on(false)));
    assert_eq!(holding.get(HELD), Some(&on(true)));
    assert_eq!(broken.get(HELD), None);
}

#[test]
fn a_live_preview_is_on_while_its_record_names_one() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write(
        "state/kubaos/preview.json",
        r#"{"path": "/h/Projects/kubaos", "branch": "feature/x", "commit": "1a2b3c4d", "dirty": false, "since": 1}"#,
    );
    let previewing = machine.read();
    machine.write("state/kubaos/preview.json", "");
    let released = machine.read();
    machine.write("state/kubaos/preview.json", "{ not a record");
    let broken = machine.read();

    assert_eq!(missing.get(PREVIEW), Some(&on(false)));
    assert_eq!(previewing.get(PREVIEW), Some(&on(true)));
    assert_eq!(released.get(PREVIEW), Some(&on(false)));
    assert_eq!(broken.get(PREVIEW), None);
}

#[test]
fn unnamed_bluetooth_devices_are_hidden_until_the_shell_remembers_them_shown() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write("state/quickshell/kubaos.json", r#"{"animate": "ac"}"#);
    let unset = machine.read();
    machine.write(
        "state/quickshell/kubaos.json",
        r#"{"animate": "ac", "bluetoothUnnamed": true}"#,
    );
    let shown = machine.read();
    machine.write(
        "state/quickshell/kubaos.json",
        r#"{"animate": "ac", "bluetoothUnnamed": false}"#,
    );
    let hidden = machine.read();
    machine.write("state/quickshell/kubaos.json", "{ not json");
    let broken = machine.read();

    assert_eq!(missing.get(BLUETOOTH_UNNAMED), Some(&on(false)));
    assert_eq!(unset.get(BLUETOOTH_UNNAMED), Some(&on(false)));
    assert_eq!(shown.get(BLUETOOTH_UNNAMED), Some(&on(true)));
    assert_eq!(hidden.get(BLUETOOTH_UNNAMED), Some(&on(false)));
    assert_eq!(broken.get(BLUETOOTH_UNNAMED), None);
}

#[test]
fn the_power_settings_are_read_from_their_file_with_its_defaults() {
    let machine = Machine::new();

    let defaults = machine.read();
    machine.write(
        "config/kubaos/desktop/power/power.toml",
        "panel_power_saving = false\nbattery_notes = false\nscheduler = \"kernel\"\nbackground_yields = false\n\
         low_battery_stop = \"off\"\ncritical_warning = \"off\"\n",
    );
    let set = machine.read();
    machine.write("config/kubaos/desktop/power/power.toml", "scheduler = \"fifo\"\n");
    let broken = machine.read();

    assert_eq!(defaults.get(PANEL_POWER_SAVING), Some(&on(true)));
    assert_eq!(defaults.get(BATTERY_NOTES), Some(&on(true)));
    assert_eq!(defaults.get(SCHEDULER), Some(&word("lavd")));
    assert_eq!(defaults.get(BACKGROUND_YIELDS), Some(&on(true)));
    assert_eq!(defaults.get(LOW_BATTERY), Some(&word("power-saver")));
    assert_eq!(defaults.get(CRITICAL_WARNING), Some(&on(true)));
    assert_eq!(set.get(PANEL_POWER_SAVING), Some(&on(false)));
    assert_eq!(set.get(BATTERY_NOTES), Some(&on(false)));
    assert_eq!(set.get(SCHEDULER), Some(&word("kernel")));
    assert_eq!(set.get(BACKGROUND_YIELDS), Some(&on(false)));
    assert_eq!(set.get(LOW_BATTERY), Some(&word("off")));
    assert_eq!(set.get(CRITICAL_WARNING), Some(&on(false)));
    assert_eq!(broken.get(SCHEDULER), None);
}

#[test]
fn unfree_packages_are_on_until_the_user_flakes_setting_turns_them_off() {
    let machine = Machine::new();

    let missing = machine.read();
    machine.write("config/kubaos/home/kubaos.d/nixpkgs.toml", "allow_unfree = false\n");
    let off = machine.read();
    machine.write("config/kubaos/home/kubaos.d/nixpkgs.toml", "allow_unfree = 0\n");
    let broken = machine.read();

    assert_eq!(missing.get(UNFREE), Some(&on(true)));
    assert_eq!(off.get(UNFREE), Some(&on(false)));
    assert_eq!(broken.get(UNFREE), None);
}

#[test]
fn a_suite_is_on_while_its_file_is_in_the_state_directory_and_unknown_when_it_does_not_read() {
    let machine = Machine::new();
    let file = "config/kubaos/home/kubaos.d/suites/test.toml";

    let missing = machine.read();
    machine.write(file, "version = \"2\"\n");
    let installed = machine.read();
    machine.write(file, "version = [");
    let broken = machine.read();

    assert_eq!(missing.get("kubaos.suites.test"), Some(&on(false)));
    assert_eq!(installed.get("kubaos.suites.test"), Some(&on(true)));
    assert_eq!(installed.suites().is_installed("test"), Some(true));
    assert_eq!(broken.get("kubaos.suites.test"), None);
}

#[test]
fn wallpaper_depth_is_on_until_its_settings_turn_it_off_and_unknown_when_they_do_not_read() {
    let machine = Machine::new();
    let file = "config/kubaos/desktop/wallpapers/depth.toml";

    let missing = machine.read();
    machine.write(file, "enabled = false\n");
    let off = machine.read();
    machine.write(file, "enabled = maybe\n");
    let broken = machine.read();

    assert_eq!(missing.get(DEPTH), Some(&on(true)));
    assert_eq!(off.get(DEPTH), Some(&on(false)));
    assert_eq!(broken.get(DEPTH), None);
    assert_eq!(broken.get(DEPTH_SKIPPED), None);
}

#[test]
fn the_current_wallpaper_is_skipped_while_depths_skip_list_names_it() {
    let machine = Machine::new();
    let settings = "config/kubaos/desktop/wallpapers/depth.toml";
    let wallpaper = "home/.local/state/theme/wallpaper";

    let no_wallpaper = machine.read();
    machine.write(wallpaper, "/p/tower.jpg\n");
    let not_listed = machine.read();
    machine.write(settings, "skip = [\"/p/tower.jpg\"]\n");
    let listed = machine.read();
    machine.write(wallpaper, "/p/harbour.jpg\n");
    let another = machine.read();

    assert_eq!(no_wallpaper.get(DEPTH_SKIPPED), Some(&on(false)));
    assert_eq!(not_listed.get(DEPTH_SKIPPED), Some(&on(false)));
    assert_eq!(listed.get(DEPTH_SKIPPED), Some(&on(true)));
    assert_eq!(another.get(DEPTH_SKIPPED), Some(&on(false)));
}

#[test]
fn the_current_wallpaper_has_depth_from_its_sets_files_or_as_an_own_still_the_suite_cuts_out() {
    let machine = Machine::new();
    let wallpaper = "home/.local/state/theme/wallpaper";
    let settings = "config/kubaos/desktop/wallpapers/depth.toml";
    let picture = |name: &str| machine.dir.path().join(name);
    let own_sidecar = |name: &str| {
        let folder = wallpaper_depth::own_folder(&machine.dir.path().join("home"), &picture(name));
        folder
            .join("depth.toml")
            .strip_prefix(machine.dir.path())
            .expect("under the machine")
            .to_path_buf()
    };
    let current = |name: &str| machine.write(wallpaper, &format!("{}\n", picture(name).display()));

    current("sets/tower.jpg");
    let shipped_without = machine.read();
    machine.write("sets/tower.depth/depth.toml", "format = 1\nmethod = \"sky\"\n");
    let shipped = machine.read();
    machine.write("sets/tower.depth/depth.toml", "format = 1\nmethod = \"none\"\n");
    let shipped_none = machine.read();
    current("own/harbour.jpg");
    // The lock never looks beside one of the user's own pictures, so neither does the state.
    machine.write("own/harbour.depth/depth.toml", "format = 1\nmethod = \"sky\"\n");
    let own = machine.read();
    machine.write(
        "config/kubaos/home/kubaos.d/suites/wallpaper-depth.toml",
        "version = \"1\"\n",
    );
    let own_with_suite = machine.read();
    current("sets/bridge.jpg");
    let shipped_without_with_suite = machine.read();
    current("own/harbour.jpg");
    machine.write(own_sidecar("own/harbour.jpg"), "format = 1\nmethod = \"object\"\n");
    let own_cut = machine.read();
    machine.write(own_sidecar("own/harbour.jpg"), "format = 1\nmethod = \"none\"\n");
    let own_none = machine.read();
    current("own/bridge.jpg");
    machine.write(settings, "enabled = false\n");
    let own_depth_off = machine.read();
    current("own/harbour.mp4");
    machine.write(settings, "enabled = true\n");
    let video_with_suite = machine.read();

    assert_eq!(shipped_without.get(HAS_DEPTH), Some(&on(false)));
    assert_eq!(shipped.get(HAS_DEPTH), Some(&on(true)));
    assert_eq!(shipped_none.get(HAS_DEPTH), Some(&on(false)));
    assert_eq!(own.get(HAS_DEPTH), Some(&on(false)), "its files beside it are no set's");
    assert_eq!(own_with_suite.get(HAS_DEPTH), Some(&on(true)), "its run not ended yet");
    assert_eq!(
        shipped_without_with_suite.get(HAS_DEPTH),
        Some(&on(false)),
        "the Suite cuts out no set"
    );
    assert_eq!(own_cut.get(HAS_DEPTH), Some(&on(true)));
    assert_eq!(
        own_none.get(HAS_DEPTH),
        Some(&on(false)),
        "its folder, not the files beside it"
    );
    assert_eq!(own_depth_off.get(HAS_DEPTH), Some(&on(false)));
    assert_eq!(video_with_suite.get(HAS_DEPTH), Some(&on(false)));
}

#[test]
fn an_own_still_whose_run_ended_with_no_depth_file_has_no_depth() {
    let machine = Machine::new();
    let picture = machine.dir.path().join("own/harbour.jpg");
    let folder = wallpaper_depth::own_folder(&machine.dir.path().join("home"), &picture);
    let source = folder
        .join(wallpaper_depth::SOURCE_FILE)
        .strip_prefix(machine.dir.path())
        .expect("under the machine")
        .to_path_buf();
    machine.write("home/.local/state/theme/wallpaper", &format!("{}\n", picture.display()));
    machine.write(
        "config/kubaos/home/kubaos.d/suites/wallpaper-depth.toml",
        "version = \"1\"\n",
    );
    let waiting = machine.read();
    // The queue writes `source` as a run ends, one the tool failed on too, which leaves no
    // `depth.toml`.
    machine.write(source, "1024 1700000000 1\n");
    let failed = machine.read();

    assert_eq!(waiting.get(HAS_DEPTH), Some(&on(true)), "its run not ended yet");
    assert_eq!(failed.get(HAS_DEPTH), Some(&on(false)), "its run ended with nothing");
}

#[test]
fn the_selected_text_is_read_from_the_menus_config_files_as_the_daemon_merges_them() {
    let machine = Machine::new();
    let user = machine.dir.path().join("config/kubaos/menu/kotodama/user.toml");
    machine.write("config/kubaos/menu/kotodama/user.toml", "");
    machine.write("config/kotodama/kubaos.toml", "[selected_text]\nenabled = true\n");
    machine.write(
        "config/kotodama/home-manager.toml",
        "[selected_text]\nenabled = false\n",
    );
    std::os::unix::fs::symlink(&user, machine.dir.path().join("config/kotodama/user.toml")).expect("link");

    let kubaos_wins = machine.read();
    machine.write(
        "config/kubaos/menu/kotodama/user.toml",
        "[selected_text]\nenabled = false\n",
    );
    let off = machine.read();
    machine.write("config/kubaos/menu/kotodama/user.toml", "[selected_text\n");
    let broken = machine.read();

    assert_eq!(kubaos_wins.get(SELECTED_TEXT), Some(&on(true)));
    assert_eq!(off.get(SELECTED_TEXT), Some(&on(false)));
    assert_eq!(broken.get(SELECTED_TEXT), None);
    assert_eq!(Machine::new().read().get(SELECTED_TEXT), Some(&on(true)));
    assert_eq!(values(SELECTED_TEXT), Some(Values::Bool));
    assert!(machine.places().files().contains(&user));
    assert_eq!(machine.places().folders(), machine.places().menu_config);
}

#[test]
fn without_a_config_home_or_runtime_dir_their_states_are_unknown() {
    let machine = Machine::new();
    let places = Places {
        config_home: None,
        keep_awake: None,
        proxy: None,
        dnd: None,
        preview: None,
        shell_state: None,
        wallpaper: None,
        menu_config: Vec::new(),
        ..machine.places()
    };

    let states = States::read(&places);

    for name in [
        TIDY_DAILY,
        AUTOMOUNT,
        FOLDER_SIZES,
        GREETING,
        MAC_ACCENTS,
        PHONE_LINK,
        PANEL_POWER_SAVING,
        CRITICAL_WARNING,
        BATTERY_NOTES,
        BACKGROUND_YIELDS,
        UNFREE,
        KEEP_AWAKE,
        PROXY,
        PROXY_LOCAL_NETWORK,
        DND,
        PREVIEW,
        BLUETOOTH_UNNAMED,
        DEPTH,
        DEPTH_SKIPPED,
        HAS_DEPTH,
        FIRMWARE,
        UPDATE_BITWARDEN,
        UPDATE_NIX,
        NOISE_SUPPRESSION,
        ECHO_CANCELLATION,
        TAKEOVER,
        SELECTED_TEXT,
        WEATHER,
        BAR_WEATHER,
        WARNINGS,
        "kubaos.suites.test",
    ] {
        assert_eq!(states.get(name), None, "{name}");
    }
}

#[test]
fn every_file_a_state_is_read_from_is_watched() {
    let machine = Machine::new();
    let places = machine.places();
    let root = machine.dir.path();

    let files = places.files();

    for file in [
        "etc/kubaos/apt-groups",
        "usr/share/kubaos/system/packages.toml",
        "config/kubaos/desktop/files/tidy-downloads",
        "config/kubaos/desktop/files/no-automount",
        "config/kubaos/desktop/files/no-folder-sizes",
        "config/kubaos/desktop/workspaces/no-open-where-launched",
        "config/kubaos/terminal/zsh/no-greeting",
        "config/kubaos/desktop/keyboard/keyboard.toml",
        "config/kubaos/desktop/phone/phone-link",
        "config/kubaos/desktop/update/no-firmware",
        "config/kubaos/desktop/update/no-bitwarden",
        "config/kubaos/desktop/update/no-nix",
        "config/kubaos/desktop/audio/noise-suppression",
        "config/kubaos/desktop/audio/echo-cancellation",
        "config/kubaos/desktop/audio/takeover",
        "config/kubaos/desktop/power/power.toml",
        "config/kubaos/desktop/clock/clock.toml",
        "config/kubaos/home/kubaos.d/nixpkgs.toml",
        "config/kubaos/home/kubaos.d/held.toml",
        "config/kubaos/home/kubaos.d/suites/test.toml",
        "config/kubaos/desktop/network/proxy.toml",
        "config/kubaos/desktop/wallpapers/depth.toml",
        "home/.local/state/theme/wallpaper",
        "run/kubaos-keep-awake.json",
        "run/kubaos-proxy.json",
        "run/kubaos-dnd.json",
        "state/kubaos/preview.json",
        "state/quickshell/kubaos.json",
    ] {
        assert!(files.contains(&root.join(file)), "{file} isn't watched: {files:?}");
    }
}

#[test]
fn a_state_name_is_one_of_the_probes_or_a_package_group() {
    assert_eq!(values("packages.chrome"), Some(Values::Bool));
    assert_eq!(values(PROXY), Some(Values::Bool));
    assert_eq!(values(PROXY_LOCAL_NETWORK), Some(Values::Bool));
    assert_eq!(values(DND), Some(Values::Bool));
    assert_eq!(values(UNFREE), Some(Values::Bool));
    assert_eq!(values(PREVIEW), Some(Values::Bool));
    assert_eq!(values(HELD), Some(Values::Bool));
    assert_eq!(values(BLUETOOTH_UNNAMED), Some(Values::Bool));
    assert_eq!(values(FIRMWARE), Some(Values::Bool));
    assert_eq!(values(TAKEOVER), Some(Values::Bool));
    assert_eq!(values(SCHEDULER), Some(Values::Words(&["kernel", "lavd"])));
    assert_eq!(values("kubaos.suites.test"), Some(Values::Bool));
    assert_eq!(values("kubaos.suites.nope"), None);
    assert_eq!(values("packages."), None);
    assert_eq!(values("chrome"), None);
}

#[test]
fn the_word_states_take_the_words_the_power_settings_have() {
    let schedulers: Vec<&str> = CpuScheduler::ALL.into_iter().map(CpuScheduler::name).collect();
    let mut stops: Vec<&str> = PowerSettings::LOW_BATTERY_STOPS
        .into_iter()
        .map(kubaos_power::stop::Stop::id)
        .collect();
    stops.push("off");

    let words = |name| match values(name) {
        Some(Values::Words(words)) => words.to_vec(),
        other => panic!("{name} reads as {other:?}"),
    };

    assert_eq!(words(SCHEDULER), schedulers);
    assert_eq!(words(LOW_BATTERY), stops);
}

#[test]
fn a_reading_is_allowed_only_of_its_states_kind() {
    let words = Values::Words(&["kernel", "lavd"]);

    assert!(Values::Bool.allow(&Reading::Bool(false)));
    assert!(!Values::Bool.allow(&Reading::Word("on".to_owned())));
    assert!(words.allow(&Reading::Word("lavd".to_owned())));
    assert!(!words.allow(&Reading::Word("fifo".to_owned())));
    assert!(!words.allow(&Reading::Bool(true)));
}
