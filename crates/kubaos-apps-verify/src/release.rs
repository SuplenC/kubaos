//! An app's release as an install takes it: its newest release found for each architecture, each
//! file held to the digest its vendor publishes, the paths the app's other steps name inside its
//! unpacked downloads there, and, in the daily feed check, the app's own `[release] check` run
//! against the newest release's files.
//!
//! # Owns
//!
//! - [`FetchWeb`]: the [`Web`] a release feed is read through, over `fetch.rs`.
//! - [`app`]: an app's release rows.
//!
//! # Not here
//!
//! - Reading a feed and finding a digest: kubaos-core's `apps::release`, the installer's own. The
//!   table and the exit codes: `main.rs`.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use kubaos_core::apps::Folder;
use kubaos_core::apps::action::Action;
use kubaos_core::apps::action::Kind;
use kubaos_core::apps::action::Unpack;
use kubaos_core::apps::action::Words;
use kubaos_core::apps::release;
use kubaos_core::apps::release::Digest;
use kubaos_core::apps::release::Newest;
use kubaos_core::apps::release::Web;
use kubaos_core::apps::release::WebError;

use crate::check::Outcome;
use crate::check::Report;
use crate::check::chain;
use crate::fetch;
use crate::fetch::Class;
use crate::fetch::FetchError;
use crate::fetch::Hash;

/// The architectures KubaOS is built for, as dpkg names them.
const ARCHES: [&str; 2] = ["amd64", "arm64"];

/// How long an app's `[release] check` may run, in seconds.
const CHECK_TIME: &str = "900";

/// The home and user the paths of an app's steps are filled in with: what they name under a
/// download's folder is what is looked for, wherever the home is.
const HOME: &str = "/home/kubaos-check";
const USER: &str = "kubaos-check";

/// The web as `fetch.rs` reads it: tried again while a server is down, an outage told apart.
pub struct FetchWeb;

impl Web for FetchWeb {
    fn get(&mut self, url: &str) -> Result<Vec<u8>, WebError> {
        fetch::get(url).map_err(|e| web_error(url, &e))
    }

    fn github(&mut self, path: &str) -> Result<serde_json::Value, WebError> {
        fetch::github(path).map_err(|e| web_error(&format!("https://api.github.com/{path}"), &e))
    }

    fn modified(&mut self, url: &str) -> Result<String, WebError> {
        fetch::modified(url).map_err(|e| web_error(url, &e))
    }
}

/// `e` as a [`WebError`] of `url`, down when it was an outage.
fn web_error(url: &str, e: &FetchError) -> WebError {
    let said = chain(e);
    let why = said
        .strip_prefix(&format!("fetching {url}: "))
        .unwrap_or(&said)
        .to_owned();
    match e.class() {
        Class::Outage => WebError::down(url, why),
        Class::Failure => WebError::answered(url, why),
    }
}

/// This machine's architecture, as dpkg names it: the one whose files are kept to look into.
fn this_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "amd64"
    }
}

/// The rows of `app`'s release, for an app with one: for each architecture it has files for, its
/// newest release and each file's digest; for this machine's, the paths its other steps name in
/// its unpacked downloads, and, with `works`, its `[release] check` run against them.
pub fn app(app: &Folder, works: bool, row: &mut Report<'_>) {
    checked(app, works, &mut FetchWeb, row);
}

/// The same, its feeds read through `web`.
fn checked(app: &Folder, works: bool, web: &mut dyn Web, row: &mut Report<'_>) {
    let Some(release) = &app.release else {
        return;
    };
    let dir = match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(e) => {
            return row(
                "release",
                app.id.clone(),
                Outcome::Error,
                format!("a folder for its downloads: {e}"),
            );
        }
    };
    for arch in ARCHES {
        let files = app.files(arch);
        if files.is_empty() {
            continue;
        }
        let subject = format!("{} ({arch})", release.key());
        match release::newest(release, &files, web) {
            Ok(newest) => {
                row("release", subject, Outcome::Ok, newest.version.clone());
                let keep = (arch == this_arch()).then(|| dir.path());
                served(app, arch, &newest, keep, works, row);
            }
            Err(e) => {
                let outcome = if e.down() { Outcome::Warning } else { Outcome::Error };
                row("release", subject, outcome, chain(&e));
            }
        }
    }
}

/// Each file of `newest` for `arch` as served, against its vendor's digest; with `keep`, the
/// folder the files it looks into are saved in, the paths the app's other steps name in them, and,
/// with `works`, the app's `[release] check` run against every file of the release.
fn served(app: &Folder, arch: &str, newest: &Newest, keep: Option<&Path>, works: bool, row: &mut Report<'_>) {
    let looks = keep.map(|_| looked_for(app, arch, newest)).unwrap_or_default();
    let checked = works && app.release.as_ref().is_some_and(|release| !release.check.is_empty());
    let mut saved = BTreeMap::new();
    let mut whole = true;
    for (file, asset) in &newest.assets {
        let name = served_name(&asset.url);
        let subject = format!("{name} ({arch})");
        // Only what is looked into is kept: a release's files may run to gigabytes.
        let wanted = checked || looks.iter().any(|look| look.file == file);
        let to = keep.filter(|_| wanted).map(|dir| dir.join(&name));
        let hash = match &asset.digest {
            Some(Digest::Sha512(_)) => Hash::Sha512,
            _ => Hash::Sha256,
        };
        let got = match fetch::hashed(&asset.url, hash, to.as_deref()) {
            Ok(got) => got,
            Err(e) => {
                let outcome = match e.class() {
                    Class::Outage => Outcome::Warning,
                    Class::Failure => Outcome::Error,
                };
                row("digest", subject, outcome, chain(&e));
                whole = false;
                continue;
            }
        };
        match &asset.digest {
            Some(digest) if digest.hex() == got => row("digest", subject, Outcome::Ok, digest.to_string()),
            Some(digest) => row(
                "digest",
                subject,
                Outcome::Mismatch,
                format!("its vendor says {digest}, it serves {got}"),
            ),
            None => row(
                "digest",
                subject,
                Outcome::Note,
                format!("its vendor publishes no digest; it serves sha256 {got}"),
            ),
        }
        if let Some(to) = to {
            saved.insert(file.as_str(), to);
        }
    }
    // A file that didn't come leaves nothing whole to look into.
    let Some(dir) = keep.filter(|_| whole) else {
        return;
    };
    layout(&looks, newest, &saved, row);
    if checked && let Some(release) = &app.release {
        check(app, &release.check, newest, dir, row);
    }
}

/// The name a release serves a file by: its URL's last part.
fn served_name(url: &str) -> String {
    url.rsplit('/').next().unwrap_or(url).to_owned()
}

/// A path one of the app's steps names inside a folder one of its downloads unpacks, and where in
/// that download's file it is.
#[derive(Debug)]
struct Look<'a> {
    /// The path, its words filled in.
    path: String,
    /// The download's file, as its action names it.
    file: &'a str,
    unpack: Unpack,
    strip: u32,
    /// The path inside the download's folder.
    rest: String,
}

/// Each absolute path `app`'s other steps name inside a folder a download of its unpacks there, a
/// link's target or a program a run starts, with the download whose folder holds it most closely,
/// as one unpacked into another's folder holds its own files.
fn looked_for<'a>(app: &'a Folder, arch: &str, newest: &Newest) -> Vec<Look<'a>> {
    let words = Words {
        user: USER.to_owned(),
        home: PathBuf::from(HOME),
        arch: arch.to_owned(),
        version: None,
        release: None,
    }
    .with_release(Some(newest.clone()));
    let filled = |text: &str| words.path(&words.fill(text, None)).to_string_lossy().into_owned();
    let downloads: Vec<(String, &Action)> = app
        .all_actions()
        .filter_map(|action| match &action.kind {
            Kind::Download { to, unpack, .. } if *unpack != Unpack::File => Some((filled(to), action)),
            _ => None,
        })
        .collect();
    let mut named: Vec<String> = Vec::new();
    for action in app.all_actions() {
        match &action.kind {
            Kind::Symlink { target, .. } => named.push(filled(target)),
            Kind::Run { run, check, undo, .. } => named.extend(
                run.iter()
                    .chain(check)
                    .chain(undo)
                    .filter(|word| word.starts_with('/') || word.starts_with("@HOME@/") || word.starts_with("~/"))
                    .map(|word| filled(word)),
            ),
            _ => {}
        }
    }
    named.sort();
    named.dedup();
    named
        .into_iter()
        .filter_map(|path| {
            let (to, action) = downloads
                .iter()
                .filter(|(to, _)| path.starts_with(&format!("{to}/")))
                .max_by_key(|(to, _)| to.len())?;
            let Kind::Download { unpack, strip, .. } = &action.kind else {
                return None;
            };
            let file = action.download(arch)?.file.as_deref()?;
            let rest = path[to.len() + 1..].to_owned();
            Some(Look {
                path,
                file,
                unpack: *unpack,
                strip: *strip,
                rest,
            })
        })
        .collect()
}

/// Each of `looks` in the listing of its download's file of the newest release, `saved` by the
/// file's name in the action: a release that moved a file the app links to breaks the app.
fn layout(looks: &[Look<'_>], newest: &Newest, saved: &BTreeMap<&str, PathBuf>, row: &mut Report<'_>) {
    let mut listings: BTreeMap<&str, Result<BTreeSet<String>, String>> = BTreeMap::new();
    for look in looks {
        let Some(archive) = saved.get(look.file) else {
            continue;
        };
        let name = served_name(&archive.to_string_lossy());
        let subject = look.path.replace(&newest.version, "@VERSION@");
        match listings.entry(look.file).or_insert_with(|| listing(archive, look)) {
            Ok(paths) if holds(paths, &look.rest) => row("layout", subject, Outcome::Ok, format!("in {name}")),
            Ok(_) => row(
                "layout",
                subject,
                Outcome::Mismatch,
                format!("{name} of {} has no {}", newest.version, look.rest),
            ),
            Err(e) => row("layout", subject, Outcome::Error, e.clone()),
        }
    }
}

/// Every path `archive` holds as the download unpacks it, its first `strip` folders dropped as
/// tar's `--strip-components` drops them, a leading `.` among them: read from tar's listing, so
/// nothing is unpacked, as a release's unpacked files may run to gigabytes.
fn listing(archive: &Path, look: &Look<'_>) -> Result<BTreeSet<String>, String> {
    let compression = match look.unpack {
        Unpack::TarZst => "--zstd",
        Unpack::TarXz => "--xz",
        Unpack::TarGz | Unpack::File => "--gzip",
    };
    let output = Command::new("tar")
        .args(["-t", compression, "-f"])
        .arg(archive)
        .output()
        .map_err(|e| format!("running tar: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "tar couldn't read {}: {}",
            served_name(&archive.to_string_lossy()),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let strip = usize::try_from(look.strip).unwrap_or(usize::MAX);
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|entry| {
            let parts: Vec<&str> = entry.split('/').filter(|part| !part.is_empty()).collect();
            let kept = parts.get(strip..).filter(|kept| !kept.is_empty())?;
            Some(kept.join("/"))
        })
        .collect())
}

/// Whether `paths` has `path`, as an entry of its own or as the folder of one: an archive need not
/// list its folders.
fn holds(paths: &BTreeSet<String>, path: &str) -> bool {
    let folder = format!("{path}/");
    paths.contains(path)
        || paths
            .range(folder.clone()..)
            .next()
            .is_some_and(|next| next.starts_with(&folder))
}

/// The app's `[release] check`, `./<script>` in its folder, run against the newest release: its
/// `@VERSION@` the release's, its `@DOWNLOADS@` the folder holding the release's files by the
/// names it serves them by.
fn check(app: &Folder, argv: &[String], newest: &Newest, downloads: &Path, row: &mut Report<'_>) {
    let filled: Vec<String> = argv
        .iter()
        .map(|word| {
            word.replace("@VERSION@", &newest.version)
                .replace("@DOWNLOADS@", &downloads.to_string_lossy())
        })
        .collect();
    let Some((program, rest)) = filled.split_first() else {
        return;
    };
    // The folder as an absolute path: a relative one would be read again from inside itself.
    let dir = app.dir.canonicalize().unwrap_or_else(|_| app.dir.clone());
    let program = program
        .strip_prefix("./")
        .map_or_else(|| PathBuf::from(program), |name| dir.join(name));
    let subject = argv.join(" ");
    let output = Command::new("timeout")
        .arg(CHECK_TIME)
        .arg(&program)
        .args(rest)
        .current_dir(&dir)
        .output();
    match output {
        Ok(output) if output.status.success() => row("works", subject, Outcome::Ok, newest.version.clone()),
        Ok(output) => {
            let said = String::from_utf8_lossy(&output.stderr);
            let last = said
                .lines()
                .rfind(|line| !line.trim().is_empty())
                .unwrap_or("it failed and said nothing");
            row(
                "works",
                subject,
                Outcome::Error,
                format!("{} against {}: {}", program.display(), newest.version, last.trim()),
            );
        }
        Err(e) => row(
            "works",
            subject,
            Outcome::Error,
            format!("running {}: {e}", program.display()),
        ),
    }
}

#[cfg(test)]
mod tests;
