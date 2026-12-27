//! The screen GRUB's theme is installed for (`grub_screen` and `grub_theme_scale` in
//! `system/lib.sh`), which the install runs on the target before `update-grub`: bash runs them in
//! a sandbox, over a stand-in for `/sys/class/drm` with the screens a test connects.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::sandbox::Sandbox;

struct Machine {
    dir: crate::sandbox::TempDir,
    sandbox: Sandbox,
}

impl Machine {
    fn new() -> Self {
        let dir = crate::sandbox::tempdir().unwrap();
        let home = dir.path().join("home");
        fs::create_dir_all(&home).unwrap();
        let sandbox = Sandbox::new(&dir.path().join("sandbox"), &home, "kuba");
        fs::create_dir_all(dir.path().join("drm")).unwrap();
        Self { dir, sandbox }
    }

    /// A connector, `connected` or not, whose preferred mode is `mode`.
    fn connector(&self, name: &str, status: &str, mode: &str) -> &Self {
        let at = self.dir.path().join("drm").join(name);
        fs::create_dir_all(&at).unwrap();
        fs::write(at.join("status"), format!("{status}\n")).unwrap();
        fs::write(at.join("modes"), format!("{mode}\n1024x768\n")).unwrap();
        self
    }

    /// What `function` from lib.sh prints, run as a machine install runs it.
    fn run(&self, function: &str) -> String {
        let system = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../system");
        let script = format!("source \"$SYSTEM/lib.sh\"\n{function}\n");
        let out = self
            .sandbox
            .command("bash")
            .args(["-c", &script])
            .env("SYSTEM", system)
            .env("KUBAOS_DRM_DIR", self.dir.path().join("drm"))
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }
}

#[test]
fn a_hidpi_panel_takes_the_2x_theme() {
    let machine = Machine::new();
    machine.connector("card1-eDP-1", "connected", "2880x1800");
    assert_eq!(machine.run("grub_screen"), "2880 1800");
    assert_eq!(machine.run("grub_theme_scale"), "2");
}

#[test]
fn a_portrait_screen_tall_enough_for_2x_but_narrower_than_its_sign_takes_1x() {
    let machine = Machine::new();
    machine.connector("card1-DP-1", "connected", "1080x1920");
    assert_eq!(machine.run("grub_screen"), "1080 1920");
    assert_eq!(machine.run("grub_theme_scale"), "1");
}

#[test]
fn a_full_hd_monitor_takes_the_1x_theme() {
    let machine = Machine::new();
    machine.connector("card1-HDMI-A-1", "connected", "1920x1080");
    assert_eq!(machine.run("grub_theme_scale"), "1");
}

#[test]
fn the_built_in_panel_comes_before_any_monitor() {
    let machine = Machine::new();
    machine
        .connector("card1-DP-1", "connected", "3840x2160")
        .connector("card1-eDP-1", "connected", "1920x1200")
        .connector("card1-HDMI-A-1", "disconnected", "2560x1440");
    assert_eq!(machine.run("grub_screen"), "1920 1200");
}

#[test]
fn with_no_screen_connected_grub_takes_the_1x_theme() {
    let machine = Machine::new();
    machine.connector("card1-HDMI-A-1", "disconnected", "2880x1800");
    assert_eq!(machine.run("grub_screen"), "");
    assert_eq!(machine.run("grub_theme_scale"), "1");
}

#[test]
fn the_backdrop_is_drawn_at_the_screens_size() {
    let machine = Machine::new();
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../system/files/grub");
    let out = machine.dir.path().join("background.png");
    let draw = format!(
        "\"$SYSTEM/files/grub/kubaos-grub-pictures\" background 1080 1920 '{}' '#130d08' '{}'",
        files.join("kubaos/sign-base.png").display(),
        out.display()
    );
    machine.run(&draw);
    let png = fs::read(&out).unwrap();
    let be = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    assert_eq!((be(16), be(20)), (1080, 1920));
}
