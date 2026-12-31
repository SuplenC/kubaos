//! The scripts' side of the manifest, `system/manifest.sh`, run by bash against a fixture
//! manifest with apt, dpkg and sudo replaced by functions that keep their state in a folder.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use super::Choices;
use super::Record;
use super::Switch;
use crate::sandbox;
use crate::sandbox::Sandbox;

mod keys;

const MANIFEST: &str = r#"
[repo.docker]
key_url = "https://example.com/gpg"
fingerprint = "AB"
keyring = "/etc/apt/keyrings/docker.gpg"

[group.tools]
summary = "Tools"
packages = ["curl", "git"]

[group.docker]
summary = "Docker"
repo = "docker"
optional = "on"
packages = ["docker-ce"]

[group.piv]
summary = "PIV"
optional = "off"
packages = ["pcscd"]

[group.chrome]
summary = "Chrome"
arch = "amd64"
packages = ["google-chrome-stable"]

[group.hyprland]
summary = "Hyprland"
hold = true
if_available = true
packages = ["hyprland", "nope-guiutils"]
"#;

/// The functions that stand in for apt, dpkg and sudo. `installed` lists the installed
/// packages, `held` the held ones, and `log` what was asked.
const FAKES: &str = r#"
pkg_installed() { grep -qx "$1" "$FAKE/installed" 2>/dev/null; }
pkg_has_candidate() { [[ "$1" != nope-* ]]; }
arch() { echo "${FAKE_ARCH:-amd64}"; }
apt_install() {
  local p
  for p in "$@"; do pkg_installed "$p" || echo "$p" >>"$FAKE/installed"; done
  echo "install $*" >>"$FAKE/log"
}
apt-mark() {
  case "$1" in
    showhold) cat "$FAKE/held" 2>/dev/null || true ;;
    hold) shift; printf '%s\n' "$@" >>"$FAKE/held"; echo "hold $*" >>"$FAKE/log" ;;
    unhold)
      shift
      grep -vxF -f <(printf '%s\n' "$@") "$FAKE/held" >"$FAKE/held.new" || true
      mv "$FAKE/held.new" "$FAKE/held"
      echo "unhold $*" >>"$FAKE/log"
      ;;
  esac
}
repo_setup() { echo "repo $*" >>"$FAKE/log"; }
sudo_run() { if [[ $1 == apt-mark ]]; then "$@"; else run "$@" >/dev/null; fi; }
"#;

/// A folder with the fixture manifest, the fakes' state, and the choices and record files, and
/// the sandbox the scripts run in.
struct Machine {
    dir: sandbox::TempDir,
    sandbox: Sandbox,
}

impl Machine {
    fn new(installed: &[&str]) -> Self {
        let dir = sandbox::tempdir().unwrap();
        fs::write(dir.path().join("packages.toml"), MANIFEST).unwrap();
        fs::write(
            dir.path().join("installed"),
            installed.iter().flat_map(|p| [*p, "\n"]).collect::<String>(),
        )
        .unwrap();
        let sandbox = Sandbox::new(&dir.path().join("sandbox"), &dir.path().join("home"), "tester");
        Self { dir, sandbox }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Runs `script` after `system/lib.sh` and the fakes, on `arch`.
    fn bash(&self, arch: &str, script: &str) -> String {
        let system = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../system");
        let out = self
            .sandbox
            .command("bash")
            .args(["-c", &format!("source \"$SYSTEM/lib.sh\"\n{FAKES}\n{script}")])
            .env("SYSTEM", &system)
            .env("FAKE", self.dir.path())
            .env("FAKE_ARCH", arch)
            .env("APT_MANIFEST", self.path("packages.toml"))
            .env("APT_CHOICES", self.path("apt-groups"))
            .env("APT_RECORD", self.path("apt-installed"))
            .env("SUDO_USER", "")
            .output()
            .expect("run bash");
        assert!(
            out.status.success(),
            "{script}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap_or_default()
    }

    fn record(&self) -> Record {
        Record::parse(&self.read("apt-installed"))
    }
}

fn lines(text: &str) -> Vec<&str> {
    text.lines().collect()
}

#[test]
fn group_install_installs_what_the_wanted_groups_lack_and_records_it_under_its_group() {
    let m = Machine::new(&["git"]);

    m.bash("amd64", "group_install tools docker piv chrome");

    assert_eq!(
        lines(&m.read("log")),
        ["repo docker", "install curl git docker-ce google-chrome-stable"]
    );
    let record = m.record();
    assert_eq!(record.group_of("curl"), Some("tools"));
    assert_eq!(record.group_of("docker-ce"), Some("docker"));
    assert!(!record.has("git"), "git was there before KubaOS");
    assert!(!record.has("pcscd"), "piv is off unless turned on");
}

#[test]
fn a_group_for_another_architecture_is_skipped_with_the_reason() {
    let m = Machine::new(&[]);

    let out = m.bash("arm64", "group_install chrome");

    assert!(out.contains("skip group chrome: amd64 only"), "{out}");
    assert_eq!(m.read("log"), "");
}

#[test]
fn a_choice_set_by_a_flag_is_kept_and_followed() {
    let m = Machine::new(&[]);

    m.bash(
        "amd64",
        "choice_set docker off; choice_set piv on; choice_set docker off",
    );
    let out = m.bash("amd64", "group_install docker piv");

    let choices = Choices::parse(&m.read("apt-groups"));
    assert_eq!(choices.get("docker"), Some(Switch::Off));
    assert_eq!(choices.get("piv"), Some(Switch::On));
    assert!(m.read("apt-groups").ends_with("docker=off\npiv=on\n"));
    assert!(out.contains("skip group docker: turned off"), "{out}");
    assert_eq!(lines(&m.read("log")), ["install pcscd"]);
}

#[test]
fn group_wanted_and_group_packages_follow_the_choices_and_the_architecture() {
    let m = Machine::new(&[]);
    fs::write(m.path("apt-groups"), "docker=off\n").unwrap();

    let out = m.bash(
        "arm64",
        "for g in tools docker piv chrome; do group_wanted $g && echo $g; done; group_packages tools docker",
    );

    assert_eq!(lines(&out), ["tools", "curl", "git"]);
}

#[test]
fn a_held_group_unholds_what_it_installs_and_holds_it_again() {
    let m = Machine::new(&[]);
    fs::write(m.path("held"), "hyprland\n").unwrap();

    let out = m.bash("arm64", "group_install hyprland");

    assert!(out.contains("no nope-guiutils for arm64"), "{out}");
    assert_eq!(
        lines(&m.read("log")),
        ["unhold hyprland", "install hyprland", "hold hyprland"]
    );
    assert_eq!(m.record().group_of("hyprland"), Some("hyprland"));
}

#[test]
fn the_record_keeps_what_it_had_and_each_package_once() {
    let m = Machine::new(&[]);
    fs::write(m.path("apt-installed"), "# old header\nzsh\tshell\n").unwrap();

    m.bash("amd64", "group_install tools; record_installed nix curl");

    let text = m.read("apt-installed");
    assert!(text.starts_with("# The apt packages KubaOS installed"));
    assert_eq!(
        text.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>(),
        ["curl\ttools", "git\ttools", "zsh\tshell"]
    );
}

/// Programs that stand in for sudo, dpkg and apt on `PATH`, keeping their state in `$FAKE`.
const FAKE_PROGRAMS: [(&str, &str); 6] = [
    ("sudo", "exec \"$@\""),
    ("dpkg", "echo amd64"),
    (
        "dpkg-query",
        "for last; do :; done; grep -qx \"$last\" \"$FAKE/installed\" && echo installed || exit 1",
    ),
    (
        "apt-cache",
        "[[ $2 == nope-* ]] || printf '%s:\\n  Candidate: 1.0\\n' \"$2\"",
    ),
    (
        "apt-get",
        "echo \"apt-get $*\" >>\"$FAKE/log\"; [[ $1 == install ]] || exit 0; \
         for p in \"$@\"; do [[ $p == -* || $p == install ]] || echo \"$p\" >>\"$FAKE/installed\"; done",
    ),
    ("apt-mark", "true"),
];

#[test]
fn the_bridge_migration_keeps_what_the_install_left_out_and_installs_the_rest() {
    let m = Machine::new(&["curl", "pcscd"]);
    let bin = m.path("bin");
    fs::create_dir_all(&bin).unwrap();
    for (name, body) in FAKE_PROGRAMS {
        let path = bin.join(name);
        sandbox::program(&path, &format!("#!/usr/bin/env bash\n{body}\n"));
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let migration = fs::read_dir(root.join("migrations/system"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.to_string_lossy().ends_with("-package-manifest.sh"))
        .expect("the package-manifest migration");
    let path = format!("{}:{}", bin.display(), m.sandbox.bin().display());

    let out = m
        .sandbox
        .command("bash")
        .args(["-euo", "pipefail"])
        .arg(&migration)
        .env("PATH", path)
        .env("KUBAOS_DIR", &root)
        .env("FAKE", m.dir.path())
        .env("APT_MANIFEST", m.path("packages.toml"))
        .env("APT_CHOICES", m.path("apt-groups"))
        .env("APT_RECORD", m.path("apt-installed"))
        .output()
        .unwrap();

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let choices = Choices::parse(&m.read("apt-groups"));
    assert_eq!(choices.get("docker"), Some(Switch::Off), "docker was left out");
    assert_eq!(choices.get("piv"), Some(Switch::On), "pcscd was installed");
    assert_eq!(
        m.read("log"),
        "apt-get install -y --no-install-recommends git google-chrome-stable hyprland\n",
        "pcscd and curl were there, docker is off, nope-guiutils has no candidate"
    );
    assert!(m.record().has("git") && m.record().has("hyprland"));
}

/// Runs `enable_intel_group` on a machine whose `/proc/cpuinfo` names `vendor`, with the fake
/// programs on `PATH`, and returns what apt was asked to do.
fn enable_intel_group(m: &Machine, vendor: &str) -> String {
    let bin = m.path("bin");
    fs::create_dir_all(&bin).unwrap();
    for (name, body) in FAKE_PROGRAMS {
        sandbox::program(&bin.join(name), &format!("#!/usr/bin/env bash\n{body}\n"));
    }
    fs::write(m.path("cpuinfo"), format!("processor\t: 0\nvendor_id\t: {vendor}\n")).unwrap();
    fs::write(m.path("log"), "").unwrap();
    let system = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../system");

    let out = m
        .sandbox
        .command("bash")
        .args([
            "-c",
            "source \"$SYSTEM/lib.sh\"; in_container() { false; }; enable_intel_group",
        ])
        .env("PATH", format!("{}:{}", bin.display(), m.sandbox.bin().display()))
        .env("SYSTEM", &system)
        .env("FAKE", m.dir.path())
        .env("CPUINFO", m.path("cpuinfo"))
        .env("APT_CHOICES", m.path("apt-groups"))
        .env("APT_RECORD", m.path("apt-installed"))
        .output()
        .unwrap();

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    m.read("log")
}

#[test]
fn an_intel_cpu_turns_the_intel_group_on_once() {
    let m = Machine::new(&[]);

    let first = enable_intel_group(&m, "GenuineIntel");
    let again = enable_intel_group(&m, "GenuineIntel");

    assert_eq!(
        first,
        "apt-get install -y --no-install-recommends intel-media-va-driver thermald\n"
    );
    assert_eq!(Choices::parse(&m.read("apt-groups")).get("intel"), Some(Switch::On));
    assert!(m.record().has("thermald"));
    assert_eq!(again, "", "a choice is there, so nothing is done again");
}

#[test]
fn another_cpu_or_a_group_turned_off_leaves_the_intel_group_alone() {
    let m = Machine::new(&[]);

    let amd = enable_intel_group(&m, "AuthenticAMD");

    assert_eq!(amd, "");
    assert!(!m.path("apt-groups").exists());

    fs::write(m.path("apt-groups"), "intel=off\n").unwrap();

    let off = enable_intel_group(&m, "GenuineIntel");

    assert_eq!(off, "");
    assert_eq!(m.read("apt-groups"), "intel=off\n");
}

#[test]
fn a_dry_run_records_nothing() {
    let m = Machine::new(&[]);

    m.bash("amd64", "DRY_RUN=1; group_install tools");

    assert!(!Path::new(&m.path("apt-installed")).exists());
}

const CLAUDE_SOURCES: &str = "\
Types: deb
URIs: https://downloads.claude.ai/claude-code/apt/stable
Suites: stable
Components: main
Signed-By: /etc/apt/keyrings/claude-code.gpg";

#[test]
fn a_vendors_own_source_of_the_same_repository_is_turned_off_for_ours() {
    let m = Machine::new(&[]);
    let d = m.path("sources.list.d");
    fs::create_dir(&d).unwrap();
    // As the vendor's own instructions write it, with its own key path, beside a line of another
    // repository that stays.
    fs::write(
        d.join("claude-code.list"),
        "deb [arch=amd64 signed-by=/etc/apt/keyrings/claude-code.asc] https://downloads.claude.ai/claude-code/apt/stable/ stable main\n\
         deb https://example.com/other stable main\n",
    )
    .unwrap();
    fs::write(
        d.join("vendor.sources"),
        "Types: deb\nURIs: https://downloads.claude.ai/claude-code/apt/stable\nSuites: stable\nComponents: main\nEnabled: yes\n\n\
         Types: deb\nURIs: https://example.com/other\nSuites: stable\nComponents: main\n",
    )
    .unwrap();
    fs::write(
        d.join("ubuntu.sources"),
        "Types: deb\nURIs: http://archive.ubuntu.com/ubuntu\nSuites: resolute\nComponents: main\n",
    )
    .unwrap();
    let script = format!(
        "APT_SOURCES_D=\"$FAKE/sources.list.d\"\nadd_apt_source claude-code \"$(cat <<'EOF'\n{CLAUDE_SOURCES}\nEOF\n)\"\necho \"dirty $APT_DIRTY\""
    );

    let out = m.bash("amd64", &script);

    assert!(out.contains("dirty 1"), "{out}");
    let read = |name: &str| fs::read_to_string(d.join(name)).unwrap();
    assert_eq!(read("claude-code.sources"), format!("{CLAUDE_SOURCES}\n"));
    assert_eq!(
        lines(&read("claude-code.list")),
        [
            "# claude-code.sources has this repository: deb [arch=amd64 signed-by=/etc/apt/keyrings/claude-code.asc] https://downloads.claude.ai/claude-code/apt/stable/ stable main",
            "deb https://example.com/other stable main",
        ]
    );
    assert_eq!(
        lines(&read("vendor.sources")),
        [
            "Types: deb",
            "URIs: https://downloads.claude.ai/claude-code/apt/stable",
            "Suites: stable",
            "Components: main",
            "Enabled: no",
            "",
            "Types: deb",
            "URIs: https://example.com/other",
            "Suites: stable",
            "Components: main",
        ]
    );
    assert!(!read("ubuntu.sources").contains("Enabled"));

    let again = m.bash("amd64", &script);

    assert!(again.contains("dirty 0"), "a second run changes nothing: {again}");
}

#[test]
fn a_repository_whose_setup_fails_after_its_sources_file_changed_still_gets_apt_updated() {
    let dir = sandbox::tempdir().unwrap();
    let sandbox = Sandbox::new(&dir.path().join("sandbox"), dir.path(), "kuba");
    let sources = dir.path().join("sources.list.d");
    fs::create_dir(&sources).unwrap();
    // The vendor's own source of the repository, which turning off fails.
    fs::write(
        sources.join("vivaldi.list"),
        "deb [arch=amd64] https://repo.vivaldi.com/stable/deb/ stable main\n",
    )
    .unwrap();
    let manifest = dir.path().join("packages.toml");
    fs::write(
        &manifest,
        format!(
            "[repo.vivaldi]\nkey_url = \"https://example.com/key\"\nfingerprint = \"AB\"\nkeyring = \"{}\"\n",
            dir.path().join("vivaldi.gpg").display()
        ),
    )
    .unwrap();
    sandbox.stub("gpg", "printf 'pub:\\nfpr:::::::::AB:\\n'");
    sandbox.stub(
        "curl",
        r#"while [ $# -gt 0 ]; do [ "$1" != -o ] || : >"$2"; shift; done"#,
    );
    sandbox.stub(
        "sudo",
        &format!(
            r#"case "$*" in *vivaldi.list*) exit 1 ;; install\ *'{}'*) exec "$@" ;; esac"#,
            dir.path().display()
        ),
    );
    let system = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../system");

    let out = sandbox
        .command("bash")
        .args(["-c", "source \"$SYSTEM/lib.sh\"; repo_refresh vivaldi"])
        .env("SYSTEM", &system)
        .env("APT_MANIFEST", &manifest)
        .env("APT_SOURCES_D", &sources)
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(stderr.contains("apt repository vivaldi not refreshed"), "{stderr}");
    assert!(sources.join("vivaldi.sources").is_file(), "{stderr}");
    assert!(
        sandbox.calls().contains(&"sudo apt-get update".to_owned()),
        "{:?}",
        sandbox.calls()
    );
}

/// The lines of `system/*.sh` that install apt packages outside the manifest, each for a reason
/// `docs/CONTRACTS.md` gives ("The package manifest", "Install"): the installers themselves, the
/// running kernel's headers, and grub-btrfs with what builds it while Ubuntu doesn't package it.
const OUTSIDE_THE_MANIFEST: [(&str, &str); 7] = [
    (
        "lib.sh",
        r#"sudo_run env DEBIAN_FRONTEND="$DEBIAN_FRONTEND" apt-get install -y --no-install-recommends "${missing[@]}""#,
    ),
    (
        "lib.sh",
        r#"sudo_run apt-get install -y --no-install-recommends "${missing[@]}""#,
    ),
    ("manifest.sh", r#"apt_install "${all[@]}""#),
    ("30-hardware.sh", r#"apt_install "$@""#),
    (
        "30-hardware.sh",
        r#"((${#headers[@]} == 0)) || apt_install_fresh "${headers[@]}""#,
    ),
    ("20-base.sh", "apt_install grub-btrfs"),
    ("20-base.sh", "apt_install make"),
];

/// Whether a script's line installs apt packages: a call of `apt_install` or `apt_install_fresh`,
/// or apt itself, not a definition or a comment.
fn installs(line: &str) -> bool {
    if line.starts_with('#') || line.ends_with("() {") {
        return false;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    words.iter().any(|w| matches!(*w, "apt_install" | "apt_install_fresh"))
        || words
            .windows(2)
            .any(|pair| matches!(pair[0], "apt-get" | "apt") && pair[1] == "install")
}

/// What a forgotten migration can't leave behind: every apt package a system script installs is
/// in `system/packages.toml`, which every update brings the machine in line with, unless it is a
/// downloaded `.deb` or one of the few lines above.
#[test]
fn the_system_scripts_install_apt_packages_only_through_the_manifest() {
    let system = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../system");
    let mut outside = Vec::new();
    for entry in fs::read_dir(&system).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "sh") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        for line in fs::read_to_string(&path).unwrap().lines().map(str::trim) {
            if installs(line) && !line.contains(".deb\"") {
                outside.push((name.clone(), line.to_owned()));
            }
        }
    }
    outside.sort();
    let mut allowed: Vec<(String, String)> = OUTSIDE_THE_MANIFEST
        .iter()
        .map(|(file, line)| ((*file).to_owned(), (*line).to_owned()))
        .collect();
    allowed.sort();

    assert_eq!(
        outside, allowed,
        "a system script installs apt packages outside system/packages.toml: put them in a group \
         and install it with group_install, so kubaos update installs them on earlier machines too"
    );
}
