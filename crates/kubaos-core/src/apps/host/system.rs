//! The real machine: apt, dpkg, systemctl, loginctl, the group tools and curl, run as whoever
//! this process is, for the user it acts for; curl reads release feeds too.
//!
//! # Owns
//!
//! - [`SystemHost`].
//!
//! # Not here
//!
//! - The seam it implements: `host.rs`.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

use super::AptPlan;
use super::AptSimulation;
use super::Compression;
use super::DkmsInstall;
use super::DkmsStatus;
use super::Downgrade;
use super::Host;
use super::HostError;
use super::Known;
use super::Mok;
use super::Removal;
use super::SecureBoot;
use super::UNIT_PROPERTIES;
use super::UnitState;
use super::untar_args;
use crate::apps::action::RUN_PATH;
use crate::apps::action::Scope;
use crate::apps::release;
use crate::apps::release::Digest;
use crate::apps::release::Newest;
use crate::apps::release::Release;
use crate::apps::release::ReleaseError;
use crate::apps::release::Web;
use crate::apps::release::WebError;
use crate::apps::version::compare;
use crate::apt::Manifest;
use crate::apt::manifest::MANIFEST;
use crate::packages::Packages;
use crate::unfree::Setting;
use crate::unfree::Unfree;

/// Root's home, the `HOME` of what root runs.
const ROOT_HOME: &str = "/root";

/// Where the installed kernels' modules are, a folder a kernel, `build` in it its headers.
const KERNEL_MODULES: &str = "/lib/modules";

/// DKMS's configuration, and the folder of the files that add to it, which name the MOK it signs
/// with (`mok_certificate`).
const DKMS_FRAMEWORK: &str = "/etc/dkms/framework.conf";
const DKMS_FRAMEWORK_D: &str = "/etc/dkms/framework.conf.d";

/// The exit code of `dkms install` for a kernel the module's `dkms.conf` leaves out
/// (`BUILD_EXCLUSIVE_KERNEL`, `_MIN`, `_MAX`, `_CONFIG`, `_ARCH`).
const DKMS_EXCLUDED: i32 = 77;

/// DKMS's folder of configuration, which root alone may write for its files to be sourced.
const DKMS_CONFIG: &str = "/etc/dkms";

/// The MOK's certificate DKMS signs with on Ubuntu when its configuration sets no signing key:
/// shim-signed's, whatever `mok_certificate` says (`prepare_mok` in `/usr/sbin/dkms`, 3.2).
const SHIM_MOK: &str = "/var/lib/shim-signed/mok/MOK.der";

/// The certificate DKMS signs with when its configuration sets a signing key and no certificate.
const DKMS_MOK: &str = "/var/lib/dkms/mok.pub";

/// The options every apt-get install and remove takes: unattended, keeping changed configuration.
const APT_OPTIONS: [&str; 4] = [
    "-o",
    "Dpkg::Options::=--force-confdef",
    "-o",
    "Dpkg::Options::=--force-confold",
];

/// The name and home of the user `uid`, as the password database (`/etc/passwd`) has them.
pub fn account(uid: u32) -> Option<(String, PathBuf)> {
    let passwd = fs::read_to_string("/etc/passwd").ok()?;
    passwd.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        (fields.len() >= 6 && fields[2].parse::<u32>().ok() == Some(uid))
            .then(|| (fields[0].to_owned(), PathBuf::from(fields[5])))
    })
}

/// The machine itself, for `user`.
#[derive(Debug)]
pub struct SystemHost {
    user: String,
    home: PathBuf,
    arch: String,
    /// The release's checkout, whose `system/apt-repo.sh` sets up a vendor repository.
    checkout: PathBuf,
    /// The User flake's `packages.toml`, on the user's side.
    packages: Option<Packages>,
    /// It is root's side: what it runs gets root's own environment, none of the user's.
    root: bool,
    /// The `PATH` of what it runs: [`RUN_PATH`], but for the root helper the tests run.
    path: OsString,
}

impl SystemHost {
    /// The machine, acting for `user` with the home `home`, the release's checkout `checkout`.
    #[must_use]
    pub fn new(user: impl Into<String>, home: impl Into<PathBuf>, checkout: impl Into<PathBuf>) -> Self {
        Self {
            user: user.into(),
            home: home.into(),
            arch: crate::apps::arch().to_owned(),
            checkout: checkout.into(),
            packages: None,
            root: false,
            path: OsString::from(RUN_PATH),
        }
    }

    /// The same, as root's side: every program it runs gets a clean environment, root's
    /// (`HOME=/root`), never the one of the user it acts for.
    #[must_use]
    pub fn as_root(mut self) -> Self {
        self.root = true;
        self
    }

    /// The same, finding programs on `path` instead of [`RUN_PATH`]: the root helper the tests run
    /// as themselves, whose `PATH` is their sandbox's.
    #[must_use]
    pub fn with_path(mut self, path: impl Into<OsString>) -> Self {
        self.path = path.into();
        self
    }

    /// The same, editing the User flake's `packages.toml` through `packages`.
    #[must_use]
    pub fn with_packages(mut self, packages: Packages) -> Self {
        self.packages = Some(packages);
        self
    }

    fn command(&self, program: impl AsRef<OsStr>) -> Command {
        let mut command = Command::new(program);
        // An app's script may run git, which must find the repository it is given.
        kubaos_git::clear(&mut command);
        if self.root {
            command
                .env_clear()
                .env("HOME", ROOT_HOME)
                .env("USER", "root")
                .env("LOGNAME", "root");
        }
        command
            .env("PATH", &self.path)
            .env("LANG", "C.UTF-8")
            .env("DEBIAN_FRONTEND", "noninteractive")
            .stdin(Stdio::null());
        command
    }

    /// Runs `command`; its stdout, when it exits 0.
    fn out(command: &mut Command) -> Result<String, HostError> {
        let program = command.get_program().to_string_lossy().into_owned();
        let shown = std::iter::once(program.clone())
            .chain(command.get_args().map(|a| a.to_string_lossy().into_owned()))
            .collect::<Vec<_>>()
            .join(" ");
        let output = command
            .output()
            .map_err(|source| HostError::Spawn { program, source })?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(HostError::Failed {
                command: shown,
                code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            })
        }
    }

    /// The signing key and certificate DKMS's configuration files `configs` set through a variable,
    /// worked out as DKMS works them out: each file sourced by bash in turn, `kernelver` and
    /// `arch` set as DKMS sets them for `kernel`, nothing else of this process's environment, each
    /// empty when unset. Only files root owns and no one else may write are sourced, in folders
    /// root owns and no one else may write, as root reads them.
    fn signing_through_dkms(&self, configs: &[PathBuf], kernel: &str) -> Result<(String, String), HostError> {
        let folders = [Path::new(DKMS_CONFIG), Path::new(DKMS_FRAMEWORK_D)];
        let present = folders.into_iter().filter(|f| f.symlink_metadata().is_ok());
        for path in present.chain(configs.iter().map(PathBuf::as_path)) {
            let meta = fs::symlink_metadata(path).map_err(HostError::io(path))?;
            if meta.uid() != 0 || meta.mode() & 0o022 != 0 || meta.file_type().is_symlink() {
                return Err(HostError::Mok {
                    why: format!(
                        "{} isn't root's alone to write, or is a link, so DKMS's configuration isn't sourced",
                        path.display()
                    ),
                });
            }
        }
        let machine = match self.arch.as_str() {
            "arm64" => "aarch64",
            _ => "x86_64",
        };
        let output = self
            .command("bash")
            .args(mok_source_args(configs, kernel, machine))
            .output()
            .map_err(|source| HostError::Spawn {
                program: "bash".to_owned(),
                source,
            })?;
        let shown = String::from_utf8_lossy(&output.stdout).into_owned();
        let parsed = shown.split_once('\0').map(|(k, c)| (k.to_owned(), c.to_owned()));
        match parsed {
            Some((key, certificate))
                if output.status.success() && (certificate.is_empty() || certificate.starts_with('/')) =>
            {
                Ok((key, certificate))
            }
            _ => Err(HostError::Mok {
                why: format!(
                    "sourcing {} for {kernel} sets {:?}",
                    configs
                        .iter()
                        .map(|c| c.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                    shown.replace('\0', " ")
                ),
            }),
        }
    }

    fn systemctl(&self, scope: Scope) -> Command {
        let mut command = self.command("systemctl");
        if scope == Scope::User {
            command.arg("--user");
        }
        command
    }

    fn nix(&self) -> Result<&Packages, HostError> {
        self.packages
            .as_ref()
            .ok_or_else(|| HostError::Nix("this side doesn't edit the User flake".into()))
    }
}

/// The web through curl, over https alone, as the machine's side reads a release feed.
struct CurlWeb<'h> {
    host: &'h SystemHost,
}

/// curl's exit codes for a server that is down or out of reach rather than one that answered: a
/// name that doesn't resolve, a refused or broken connection, a timeout, a failed TLS handshake.
/// <https://curl.se/docs/manpage.html#EXIT>
const CURL_DOWN: [i32; 8] = [5, 6, 7, 28, 35, 52, 55, 56];

/// curl's bounds on a feed's answer, read whole into memory as root: a feed is a page of text,
/// GitHub's longest a few megabytes, so one past these is a server gone wrong.
const FEED_BOUNDS: [&str; 6] = ["--max-filesize", "32M", "--max-redirs", "10", "--max-time", "300"];

/// curl's bounds on a release's file, as root: larger than any app's download, and a transfer
/// stalled below 1 KiB/s for two minutes is given up rather than holding the run for hours.
const DOWNLOAD_BOUNDS: [&str; 10] = [
    "--max-filesize",
    "16G",
    "--max-redirs",
    "10",
    "--connect-timeout",
    "30",
    "--speed-limit",
    "1024",
    "--speed-time",
    "120",
];

impl CurlWeb<'_> {
    /// curl's answer to `url`, with `args` before it: the body, or the headers with `--head`; a
    /// status of 5xx or 429 is a server that is down.
    fn ask(&self, url: &str, args: &[&str]) -> Result<Vec<u8>, WebError> {
        let body =
            tempfile::NamedTempFile::new().map_err(|e| WebError::answered(url, format!("a temporary file: {e}")))?;
        let output = self
            .host
            .command("curl")
            .args([
                "-sSL",
                "--proto",
                "=https",
                "--tlsv1.2",
                "--retry",
                "2",
                "--connect-timeout",
                "30",
            ])
            .args(FEED_BOUNDS)
            .args(["--write-out", "%{http_code}", "-o"])
            .arg(body.path())
            .args(args)
            .arg(url)
            .output()
            .map_err(|e| WebError::answered(url, format!("starting curl: {e}")))?;
        let status: u16 = String::from_utf8_lossy(&output.stdout).trim().parse().unwrap_or(0);
        if !output.status.success() {
            let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            let down = output.status.code().is_some_and(|code| CURL_DOWN.contains(&code));
            return Err(WebError {
                url: url.to_owned(),
                why: said,
                down,
            });
        }
        match status {
            200..=299 => fs::read(body.path()).map_err(|e| WebError::answered(url, format!("reading its answer: {e}"))),
            429 | 500..=599 => Err(WebError::down(url, format!("HTTP {status}"))),
            // GitHub answers its rate limit with 403.
            403 if url.starts_with(GITHUB_API) => Err(WebError::down(url, "HTTP 403, GitHub's rate limit")),
            _ => Err(WebError::answered(url, format!("HTTP {status}"))),
        }
    }
}

/// GitHub's REST API.
const GITHUB_API: &str = "https://api.github.com/";

impl Web for CurlWeb<'_> {
    fn get(&mut self, url: &str) -> Result<Vec<u8>, WebError> {
        self.ask(url, &[])
    }

    fn github(&mut self, path: &str) -> Result<serde_json::Value, WebError> {
        let url = format!("{GITHUB_API}{path}");
        let body = self.ask(
            &url,
            &[
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                "X-GitHub-Api-Version: 2022-11-28",
            ],
        )?;
        serde_json::from_slice(&body).map_err(|e| WebError::answered(&url, format!("not JSON: {e}")))
    }

    fn modified(&mut self, url: &str) -> Result<String, WebError> {
        let headers = self.ask(url, &["--head"])?;
        last_modified(&String::from_utf8_lossy(&headers))
            .ok_or_else(|| WebError::answered(url, "it says no Last-Modified"))
    }
}

/// The `Last-Modified` of the last answer in `headers`, curl's `--head` output over every
/// redirect.
fn last_modified(headers: &str) -> Option<String> {
    let last = headers.rsplit("HTTP/").next()?;
    last.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("last-modified")
            .then(|| value.trim().to_owned())
    })
}

impl Host for SystemHost {
    fn user(&self) -> &str {
        &self.user
    }

    fn home(&self) -> &Path {
        &self.home
    }

    fn arch(&self) -> &str {
        &self.arch
    }

    fn place(&self, path: &Path) -> PathBuf {
        path.to_path_buf()
    }

    fn installed(&mut self, packages: &[String]) -> Result<BTreeSet<String>, HostError> {
        if packages.is_empty() {
            return Ok(BTreeSet::new());
        }
        // dpkg-query exits 1 when it knows none of them, which is an answer, not a failure.
        let output = self
            .command("dpkg-query")
            .args(["-W", "-f=${db:Status-Abbrev}\t${Package}\t${Architecture}\n"])
            .args(packages)
            .output()
            .map_err(|source| HostError::Spawn {
                program: "dpkg-query".to_owned(),
                source,
            })?;
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .filter(|(status, _)| status.starts_with("ii"))
            .filter_map(|(_, rest)| rest.split_once('\t'))
            .map(|(name, arch)| package_name(name, arch, &self.arch))
            .collect())
    }

    fn manual(&mut self, packages: &[String]) -> Result<BTreeSet<String>, HostError> {
        if packages.is_empty() {
            return Ok(BTreeSet::new());
        }
        let shown = Self::out(self.command("apt-mark").arg("showmanual").args(packages))?;
        Ok(shown
            .lines()
            .map(|line| qualified(line.trim(), &self.arch))
            .filter(|name| packages.contains(name))
            .collect())
    }

    fn version(&mut self, package: &str) -> Result<Option<String>, HostError> {
        if self.installed(&[package.to_owned()])?.is_empty() {
            return Ok(None);
        }
        Self::out(self.command("dpkg-query").args(["-W", "-f=${Version}", package])).map(Some)
    }

    fn candidate(&mut self, package: &str) -> Result<Option<String>, HostError> {
        let shown = Self::out(self.command("apt-cache").args(["policy", "--", package]))?;
        Ok(candidate(&shown))
    }

    fn apt_repo(&mut self, repo: &str) -> Result<(), HostError> {
        Self::out(self.command(self.checkout.join("system/apt-repo.sh")).arg(repo)).map(drop)
    }

    fn apt_repo_ready(&mut self, repo: &str) -> Result<bool, HostError> {
        let path = self.checkout.join(MANIFEST);
        let manifest = Manifest::read(&path).map_err(HostError::Manifest)?.unwrap_or_default();
        Ok(manifest
            .repos()
            .get(repo)
            .is_some_and(|r| r.in_place(repo, Path::new("/"))))
    }

    fn apt_keys_due(&mut self, repos: &[String]) -> Result<BTreeSet<String>, HostError> {
        if repos.is_empty() {
            return Ok(BTreeSet::new());
        }
        let shown = Self::out(
            self.command(self.checkout.join("system/apt-repo.sh"))
                .arg("--keys-due")
                .args(repos),
        )?;
        Ok(shown.lines().map(str::to_owned).collect())
    }

    fn apt_simulate(&mut self, plan: AptPlan<'_>) -> Result<AptSimulation, HostError> {
        let mut command = self.command("apt-get");
        command.arg("-s");
        match plan {
            AptPlan::Install(packages) => command.args(["install", "--no-install-recommends"]).args(packages),
            AptPlan::Deb(deb) => command.args(["install", "--no-install-recommends"]).arg(deb),
            AptPlan::Remove(packages) => command.arg("remove").args(packages),
        };
        Ok(simulation(&Self::out(&mut command)?, &self.arch))
    }

    fn apt_install(&mut self, packages: &[String], downgrade: Downgrade) -> Result<(), HostError> {
        if packages.is_empty() {
            return Ok(());
        }
        let mut command = self.command("apt-get");
        command.args(["install", "-y", "--no-install-recommends"]);
        if downgrade == Downgrade::Allow {
            command.arg("--allow-downgrades");
        }
        Self::out(command.args(APT_OPTIONS).args(packages)).map(drop)
    }

    fn untar(&mut self, archive: &Path, into: &Path, compression: Compression, strip: u32) -> Result<(), HostError> {
        Self::out(self.command("tar").args(untar_args(archive, into, compression, strip))).map(drop)
    }

    fn deb_install(&mut self, deb: &Path) -> Result<(), HostError> {
        Self::out(
            self.command("apt-get")
                .args(["install", "-y", "--no-install-recommends"])
                .args(APT_OPTIONS)
                .arg(deb),
        )
        .map(drop)
    }

    fn apt_remove(&mut self, packages: &[String], removal: Removal) -> Result<(), HostError> {
        let mut command = self.command("apt-get");
        match removal {
            Removal::KeepConfig => command.args(["remove", "-y"]),
            Removal::Purge => command.args(["purge", "-y"]),
        };
        Self::out(command.args(APT_OPTIONS).args(packages)).map(drop)
    }

    fn dpkg_purge(&mut self, packages: &[String]) -> Result<(), HostError> {
        Self::out(
            self.command("dpkg")
                .args(["--purge", "--force-remove-essential", "--force-remove-protected"])
                .args(packages),
        )
        .map(drop)
    }

    fn important(&mut self, packages: &[String]) -> Result<BTreeSet<String>, HostError> {
        if packages.is_empty() {
            return Ok(BTreeSet::new());
        }
        // dpkg-query exits 1 when it knows none of them, which is an answer, not a failure.
        let output = self
            .command("dpkg-query")
            .args(["-W", "-f=${Package}\t${Architecture}\t${Essential}\t${Protected}\n"])
            .args(packages)
            .output()
            .map_err(|source| HostError::Spawn {
                program: "dpkg-query".to_owned(),
                source,
            })?;
        Ok(important(&String::from_utf8_lossy(&output.stdout), &self.arch))
    }

    fn fetch(&mut self, url: &str, digest: Option<&Digest>, to: &Path) -> Result<(), HostError> {
        Self::out(
            self.command("curl")
                .args(["-fsSL", "--proto", "=https", "--tlsv1.2", "--retry", "2"])
                .args(DOWNLOAD_BOUNDS)
                .arg("-o")
                .arg(to)
                .arg(url),
        )?;
        let Some(digest) = digest else {
            return Ok(());
        };
        let sum = Self::out(self.command(digest.program()).arg(to))?;
        if sum.split_whitespace().next() == Some(digest.hex()) {
            Ok(())
        } else {
            let _ = fs::remove_file(to);
            Err(HostError::Digest {
                url: url.to_owned(),
                digest: digest.to_string(),
            })
        }
    }

    fn newest(&mut self, release: &Release, files: &[&str]) -> Result<Newest, ReleaseError> {
        release::newest(release, files, &mut CurlWeb { host: self })
    }

    fn nix_list(&mut self) -> Result<BTreeSet<String>, HostError> {
        let names = self.nix()?.list().map_err(|e| HostError::Nix(Box::new(e)))?;
        Ok(names.into_iter().collect())
    }

    fn unfree(&mut self) -> Result<Unfree, HostError> {
        Setting::read(self.nix()?.state().root()).map_err(|e| HostError::Nix(Box::new(e)))
    }

    fn nix_add(&mut self, names: &[String]) -> Result<(), HostError> {
        self.nix()?
            .add(names)
            .map(drop)
            .map_err(|e| HostError::Nix(Box::new(e)))
    }

    fn nix_remove(&mut self, names: &[String]) -> Result<(), HostError> {
        self.nix()?
            .remove(names)
            .map(drop)
            .map_err(|e| HostError::Nix(Box::new(e)))
    }

    fn group_exists(&mut self, group: &str) -> Result<bool, HostError> {
        match Self::out(self.command("getent").args(["group", group])) {
            Ok(_) => Ok(true),
            Err(HostError::Failed { code: Some(2), .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn member(&mut self, group: &str) -> Result<bool, HostError> {
        let groups = Self::out(self.command("id").args(["-nG", &self.user]))?;
        Ok(groups.split_whitespace().any(|g| g == group))
    }

    fn group_create(&mut self, group: &str) -> Result<(), HostError> {
        Self::out(self.command("groupadd").arg(group)).map(drop)
    }

    fn group_delete(&mut self, group: &str) -> Result<(), HostError> {
        Self::out(self.command("groupdel").arg(group)).map(drop)
    }

    fn set_member(&mut self, group: &str, member: bool) -> Result<(), HostError> {
        let mut command = if member {
            let mut c = self.command("usermod");
            c.args(["-aG", group, &self.user]);
            c
        } else {
            let mut c = self.command("gpasswd");
            c.args(["-d", &self.user, group]);
            c
        };
        Self::out(&mut command).map(drop)
    }

    fn unit_state(&mut self, scope: Scope, unit: &str) -> Result<UnitState, HostError> {
        let property = format!("--property={UNIT_PROPERTIES}");
        let shown = Self::out(self.systemctl(scope).args(["show", &property, unit]))?;
        Ok(UnitState::from_show(&shown))
    }

    fn daemon_reload(&mut self, scope: Scope) -> Result<(), HostError> {
        Self::out(self.systemctl(scope).arg("daemon-reload")).map(drop)
    }

    fn set_enabled(&mut self, scope: Scope, unit: &str, enabled: bool) -> Result<(), HostError> {
        let verb = if enabled { "enable" } else { "disable" };
        Self::out(self.systemctl(scope).args([verb, unit])).map(drop)
    }

    fn set_active(&mut self, scope: Scope, unit: &str, active: bool) -> Result<(), HostError> {
        let verb = if active { "start" } else { "stop" };
        Self::out(self.systemctl(scope).args([verb, unit])).map(drop)
    }

    fn restart(&mut self, scope: Scope, unit: &str) -> Result<(), HostError> {
        Self::out(self.systemctl(scope).args(["try-restart", unit])).map(drop)
    }

    fn lingers(&mut self) -> Result<bool, HostError> {
        let shown =
            Self::out(
                self.command("loginctl")
                    .args(["show-user", &self.user, "--property=Linger", "--value"]),
            )?;
        Ok(shown.trim() == "yes")
    }

    fn set_linger(&mut self, on: bool) -> Result<(), HostError> {
        let verb = if on { "enable-linger" } else { "disable-linger" };
        Self::out(self.command("loginctl").args([verb, &self.user])).map(drop)
    }

    fn foreign_arches(&mut self) -> Result<BTreeSet<String>, HostError> {
        let shown = Self::out(self.command("dpkg").arg("--print-foreign-architectures"))?;
        Ok(shown.split_whitespace().map(str::to_owned).collect())
    }

    fn set_foreign_arch(&mut self, arch: &str, on: bool) -> Result<(), HostError> {
        let verb = if on {
            "--add-architecture"
        } else {
            "--remove-architecture"
        };
        Self::out(self.command("dpkg").args([verb, arch])).map(drop)
    }

    fn arch_packages(&mut self, arch: &str) -> Result<BTreeMap<String, Known>, HostError> {
        let shown = Self::out(
            self.command("dpkg-query")
                .args(["-W", "-f=${db:Status-Abbrev}\t${Package}\t${Architecture}\n"]),
        )?;
        Ok(known_of_arch(&shown, arch, &self.arch))
    }

    fn apt_update(&mut self) -> Result<(), HostError> {
        Self::out(self.command("apt-get").args(["update", "-q"])).map(drop)
    }

    fn kernels(&mut self) -> Result<BTreeSet<String>, HostError> {
        let dir = Path::new(KERNEL_MODULES);
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
            Err(e) => return Err(HostError::io(dir)(e)),
        };
        Ok(entries
            .flatten()
            .filter(|entry| entry.path().join("build").is_dir())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect())
    }

    fn dkms_status(&mut self, module: &str, version: &str) -> Result<DkmsStatus, HostError> {
        let shown = Self::out(self.command("dkms").args(["status", "-m", module, "-v", version]))?;
        Ok(dkms_status(&shown, module, version))
    }

    fn dkms_add(&mut self, module: &str, version: &str) -> Result<(), HostError> {
        Self::out(self.command("dkms").args(["add", "-m", module, "-v", version])).map(drop)
    }

    fn dkms_install(&mut self, module: &str, version: &str, kernel: &str) -> Result<DkmsInstall, HostError> {
        match Self::out(
            self.command("dkms")
                .args(["install", "--force", "-m", module, "-v", version, "-k", kernel]),
        ) {
            Ok(_) => Ok(DkmsInstall::Installed),
            Err(HostError::Failed {
                code: Some(DKMS_EXCLUDED),
                ..
            }) => Ok(DkmsInstall::Excluded),
            Err(e) => Err(e),
        }
    }

    fn dkms_remove(&mut self, module: &str, version: &str) -> Result<(), HostError> {
        Self::out(
            self.command("dkms")
                .args(["remove", "-m", module, "-v", version, "--all"]),
        )
        .map(drop)
    }

    fn module_signer(&mut self, module: &str, kernel: &str) -> Result<Option<String>, HostError> {
        match Self::out(self.command("modinfo").args(["-k", kernel, "-F", "sig_key", module])) {
            Ok(shown) => Ok(Some(shown.trim().to_owned()).filter(|key| !key.is_empty())),
            Err(HostError::Failed { .. }) => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn mok(&mut self, kernel: &str) -> Result<Option<Mok>, HostError> {
        let mut configs = vec![PathBuf::from(DKMS_FRAMEWORK)];
        if let Ok(entries) = fs::read_dir(DKMS_FRAMEWORK_D) {
            let mut more: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "conf"))
                .collect();
            more.sort();
            configs.extend(more);
        }
        configs.retain(|p| p.is_file());
        let texts: Vec<String> = configs.iter().filter_map(|p| fs::read_to_string(p).ok()).collect();
        let (key, certificate) = match signing_named(texts.iter().map(String::as_str)) {
            Named::Values { key, certificate } => (key, certificate),
            Named::Variable => self.signing_through_dkms(&configs, kernel)?,
        };
        // One that isn't there yet DKMS makes as it signs the next module.
        let certificate = dkms_certificate(&key, &certificate);
        if !certificate.is_file() {
            return Ok(None);
        }
        let mut serial = None;
        for form in ["DER", "PEM"] {
            let shown = self
                .command("openssl")
                .args(["x509", "-inform", form, "-noout", "-serial", "-in"])
                .arg(&certificate)
                .output()
                .map_err(|source| HostError::Spawn {
                    program: "openssl".to_owned(),
                    source,
                })?;
            if shown.status.success() {
                serial = certificate_serial(&String::from_utf8_lossy(&shown.stdout));
                break;
            }
        }
        Ok(serial.map(|serial| Mok { certificate, serial }))
    }

    fn secure_boot(&mut self, certificate: Option<&Path>) -> Result<SecureBoot, HostError> {
        let said = |command: &mut Command| -> Result<String, HostError> {
            let output = command.output().map_err(|source| HostError::Spawn {
                program: "mokutil".to_owned(),
                source,
            })?;
            Ok(format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ))
        };
        // mokutil exits 1 for a key that is enrolled or queued, so its words say, not its code.
        let state = said(self.command("mokutil").arg("--sb-state"))?;
        if !state.contains("SecureBoot enabled") {
            return Ok(SecureBoot::Off);
        }
        let Some(certificate) = certificate else {
            return Ok(SecureBoot::Unknown);
        };
        Ok(enrolment(&said(
            self.command("mokutil").arg("--test-key").arg(certificate),
        )?))
    }

    fn module_users(&mut self, module: &str) -> Result<Option<u32>, HostError> {
        let dir = PathBuf::from(format!("/sys/module/{}", module.replace('-', "_")));
        if !dir.is_dir() {
            return Ok(None);
        }
        let refcnt = dir.join("refcnt");
        let held = match fs::read_to_string(&refcnt) {
            Ok(text) => text.trim().parse().unwrap_or(0),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
            Err(e) => return Err(HostError::io(&refcnt)(e)),
        };
        Ok(Some(held + bound_devices(&dir)))
    }

    fn unload(&mut self, module: &str) -> Result<(), HostError> {
        Self::out(self.command("modprobe").args(["-r", module])).map(drop)
    }

    fn run(&mut self, argv: &[String], dir: &Path) -> Result<(), HostError> {
        let Some((program, rest)) = argv.split_first() else {
            return Ok(());
        };
        let program = match program.strip_prefix("./") {
            Some(script) => dir.join(script),
            None => PathBuf::from(program),
        };
        let mut command = self.command(&program);
        command.args(rest).current_dir(dir);
        if !self.root {
            command.env("HOME", &self.home).env("USER", &self.user);
        }
        Self::out(&mut command).map(drop)
    }
}

/// What `apt-get -s` printed: `Remv <package> [<version>]` for each package it would remove, and
/// `Inst <package> (<version> …)` for each it would newly install; a package that is there already
/// is `Inst <package> [<old version>] (<new version> …)`, an upgrade or, when the new version sorts
/// below the old one, a downgrade. A package of another architecture than `arch`, the machine's,
/// keeps its `:<arch>`, as it is another package.
fn simulation(shown: &str, arch: &str) -> AptSimulation {
    let mut simulation = AptSimulation::default();
    for line in shown.lines() {
        let mut words = line.split_whitespace();
        let (Some(verb), Some(package)) = (words.next(), words.next()) else {
            continue;
        };
        let package = qualified(package, arch);
        match (verb, words.next()) {
            ("Remv", _) => {
                simulation.removes.insert(package);
            }
            ("Inst", Some(old)) if old.starts_with('[') => {
                let old = old.trim_start_matches('[').trim_end_matches(']');
                let new = words.next().map(|w| w.trim_start_matches('('));
                if new.is_some_and(|new| compare(new, old) == Ordering::Less) {
                    simulation.downgrades.insert(package);
                }
            }
            ("Inst", _) => {
                simulation.installs.insert(package);
            }
            _ => {}
        }
    }
    simulation
}

/// `word`, a package apt named, as the engine names it: `<package>` for one of `arch`, the
/// machine's, or of every architecture, `<package>:<arch>` for one of another.
fn qualified(word: &str, arch: &str) -> String {
    match word.split_once(':') {
        Some((name, of)) => package_name(name, of, arch),
        None => word.to_owned(),
    }
}

/// Package `name` of architecture `of` as the engine names it, on a machine of `arch`.
fn package_name(name: &str, of: &str, arch: &str) -> String {
    if of == arch || of == "all" {
        name.to_owned()
    } else {
        format!("{name}:{of}")
    }
}

/// The packages of `of` in what `dpkg-query -W` shows, `<status>\t<package>\t<architecture>` a
/// line, on a machine of `arch`: every one dpkg has in a state other than not installed (its
/// status's second letter `n`), as dpkg refuses to drop an architecture while it has one, each
/// with whether only its configuration is left (`c`).
fn known_of_arch(shown: &str, of: &str, arch: &str) -> BTreeMap<String, Known> {
    shown
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let (status, name, its) = (fields.next()?, fields.next()?, fields.next()?);
            let known = match status.chars().nth(1)? {
                'n' => return None,
                'c' => Known::ConfigFiles,
                _ => Known::Installed,
            };
            (its == of).then(|| (package_name(name, its, arch), known))
        })
        .collect()
}

/// What `dkms status -m <module> -v <version>` shows of them: a line a kernel,
/// `<module>/<version>, <kernel>, <arch>: installed`, or `<module>/<version>: added` before any is
/// built.
fn dkms_status(shown: &str, module: &str, version: &str) -> DkmsStatus {
    let mut status = DkmsStatus::default();
    let ours = format!("{module}/{version}");
    for line in shown.lines() {
        let Some((head, state)) = line.split_once(": ") else {
            continue;
        };
        let mut parts = head.split(", ");
        if parts.next().map(str::trim) != Some(ours.as_str()) {
            continue;
        }
        status.added = true;
        if let Some(kernel) = parts.next()
            && state.trim_start().starts_with("installed")
        {
            status.installed.insert(kernel.trim().to_owned());
        }
    }
    status
}

/// What DKMS's configuration sets of its signing key and certificate.
#[derive(Debug, PartialEq, Eq)]
enum Named {
    /// Each as written, empty when unset.
    Values { key: String, certificate: String },
    /// One through a variable (`$kernelver`), which only sourcing the files works out.
    Variable,
}

/// What DKMS's configuration files `texts`, in the order DKMS reads them, set of
/// `mok_signing_key` and `mok_certificate`, the last of each one read.
fn signing_named<'a>(texts: impl Iterator<Item = &'a str>) -> Named {
    let (mut key, mut certificate) = (String::new(), String::new());
    for line in texts.flat_map(str::lines) {
        let line = line.trim();
        let (slot, value) = if let Some(value) = line.strip_prefix("mok_signing_key=") {
            (&mut key, value)
        } else if let Some(value) = line.strip_prefix("mok_certificate=") {
            (&mut certificate, value)
        } else {
            continue;
        };
        let value = value.trim().trim_matches('"').trim_matches('\'');
        if value.contains(['$', '`']) {
            return Named::Variable;
        }
        value.clone_into(slot);
    }
    Named::Values { key, certificate }
}

/// The certificate DKMS signs with, from what its configuration sets, as `prepare_mok` in DKMS
/// 3.2 on Ubuntu has it: no signing key is shim-signed's key and certificate, whatever
/// `mok_certificate` says; a signing key with no certificate is DKMS's own `mok.pub`.
fn dkms_certificate(key: &str, certificate: &str) -> PathBuf {
    if key.is_empty() {
        PathBuf::from(SHIM_MOK)
    } else if certificate.is_empty() {
        PathBuf::from(DKMS_MOK)
    } else {
        PathBuf::from(certificate)
    }
}

/// bash's arguments that source `configs` in turn, as DKMS does, with `kernelver` and `arch`
/// set as DKMS sets them for `kernel` on a `machine` (`uname -m`), and print the
/// `mok_signing_key` and `mok_certificate` they set, a NUL between.
fn mok_source_args(configs: &[PathBuf], kernel: &str, machine: &str) -> Vec<OsString> {
    let script = "kernelver=$1 arch=$2; shift 2; for f; do . \"$f\" || exit 1; done; printf '%s\\0%s' \"${mok_signing_key-}\" \"${mok_certificate-}\"";
    let mut args: Vec<OsString> = vec![
        "-c".into(),
        script.into(),
        "kubaos-mok".into(),
        kernel.into(),
        machine.into(),
    ];
    args.extend(configs.iter().map(|c| c.as_os_str().to_owned()));
    args
}

/// The devices bound to the drivers of the loaded module whose `/sys/module` folder is `dir`:
/// its `drivers/` links each to a driver's folder, where each bound device is a link.
fn bound_devices(dir: &Path) -> u32 {
    let Ok(drivers) = fs::read_dir(dir.join("drivers")) else {
        return 0;
    };
    let mut bound = 0;
    for driver in drivers.flatten() {
        let Ok(entries) = fs::read_dir(driver.path()) else {
            continue;
        };
        let devices = entries
            .flatten()
            .filter(|entry| entry.file_name() != "module" && entry.file_type().is_ok_and(|t| t.is_symlink()));
        bound += u32::try_from(devices.count()).unwrap_or(u32::MAX);
    }
    bound
}

/// The packages apt marks important in what `dpkg-query -W` shows,
/// `<package>\t<architecture>\t<Essential>\t<Protected>` a line, on a machine of `arch`.
fn important(shown: &str, arch: &str) -> BTreeSet<String> {
    shown
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, of, essential, protected] = fields[..] else {
                return None;
            };
            (essential == "yes" || protected == "yes").then(|| package_name(name, of, arch))
        })
        .collect()
}

/// The serial `openssl x509 -serial` printed (`serial=0A1B…`), as `modinfo` names a key: hex
/// pairs, uppercase, joined by `:`.
fn certificate_serial(shown: &str) -> Option<String> {
    let hex = shown.trim().strip_prefix("serial=")?;
    if hex.is_empty() || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let hex = if hex.len() % 2 == 1 {
        format!("0{hex}")
    } else {
        hex.to_owned()
    };
    let pairs: Vec<String> = hex
        .to_ascii_uppercase()
        .as_bytes()
        .chunks(2)
        .map(|pair| String::from_utf8_lossy(pair).into_owned())
        .collect();
    Some(pairs.join(":"))
}

/// What `mokutil --test-key` said of the MOK, Secure Boot being on.
fn enrolment(said: &str) -> SecureBoot {
    if said.contains("is already enrolled") || said.contains("is already in db") {
        SecureBoot::Enrolled
    } else if said.contains("already in the enrollment request") {
        SecureBoot::Queued
    } else if said.contains("is not enrolled") {
        SecureBoot::NotEnrolled
    } else {
        SecureBoot::Unknown
    }
}

/// The candidate `apt-cache policy` shows, none when it shows `(none)` or no package.
fn candidate(policy: &str) -> Option<String> {
    policy
        .lines()
        .find_map(|line| line.trim().strip_prefix("Candidate:"))
        .map(str::trim)
        .filter(|version| !version.is_empty() && *version != "(none)")
        .map(str::to_owned)
}

#[cfg(test)]
mod tests;
