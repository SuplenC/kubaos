//! `kubaos-apps-verify`: holds the Apps catalog to its upstreams, for a reviewer and CI.
//!
//! ```text
//! kubaos-apps-verify [--root DIR] [--release CODENAME] [ID…]    those apps, or every app
//! kubaos-apps-verify [--root DIR] --changed BASE [--all]        the apps a branch changed, or all
//! kubaos-apps-verify [--root DIR] --feeds [--codes FILE] [ID…]  those apps' newest releases
//! ```
//!
//! For each app, in its own actions and every setup's: a vendor repository's key against its
//! pinned fingerprint, and its next key's where the vendor is moving to one, and its release file
//! (`InRelease`, or `Release` and `Release.gpg`) verified with those keys alone; each apt package's
//! candidate for each architecture the action is for, its per-architecture packages and a
//! `<name>:<architecture>` package's other architecture included, in the vendor's repository and
//! else Ubuntu's archive for the release (their `Packages` indexes, never the machine's apt), and
//! one of the app's `versions` where the action names them; a DKMS source's sha256 as served and as
//! the vendor publishes it; the app's newest release for each architecture as an install finds it
//! (`[release]`), each file of it its `deb` and `download` actions name as served against the
//! digest its vendor publishes, and each path its links and runs name inside an unpacked download
//! found in the listing of the newest release's file; each nixpkgs package at the checkout's
//! `flake.lock`, for each system the action is for, and its `unfree` mark against nixpkgs'; and a
//! web app's URL. It prints a table and exits 1 on a mismatch or a check that couldn't run, 2 on a
//! usage error. An upstream that is down on every try (an HTTP 5xx or 429, a redirect loop, a
//! timeout, a name that doesn't resolve, a refused or broken connection, a failed TLS handshake) is
//! a warning: its row says `WARN`, GitHub Actions shows it as an annotation, and the run passes, as
//! the catalog may well be right. A fetch gets 7 tries within 3 minutes, a timeout 2, and a host
//! out of reach at connect time isn't tried again in the run; no fetch starts 18 minutes after the
//! run's first. An app whose checks panic is an error row, the others' rows kept. It installs
//! nothing and reads no apt, dpkg or gpg state of the machine's: keys are checked in a gpg home of
//! their own.
//!
//! `--changed BASE` checks the apps whose folder changed since the merge base with BASE, and the
//! apps whose vendor repository changed (`system/packages.toml`, a sources file). There an outage
//! on a pin the branch changed (an action that differs from the merge base's, or a repository whose
//! pin or sources file changed) is an error: nothing has checked that pin yet. `--all` checks every
//! app, an outage on a changed pin still an error. A `[release]` that changed, or a `deb` or
//! `download` action, counts for the app's whole release. With no merge base, as in a shallow
//! clone, every app is checked and every pin counts as changed.
//!
//! `--feeds` checks the releases of the apps named, or of every app, alone, and runs each app's
//! `[release] check` against its newest release's files, as installs take the newest release the
//! day it is out: the KubaOS part an app has, a wrapper or a service, still works with it. It exits
//! 1 when a release can't be found, has no file an action names, fails its digest or its check, and
//! 3 when a feed was down and nothing failed. `--codes FILE` writes each app's code, as it would
//! exit for that app alone, to FILE, a line `ID CODE` an app, so one run checks every app side by
//! side. The daily `Apps check` workflow runs it and opens an issue for each app that fails.
//!
//! # Owns
//!
//! - The command line, picking the apps, running them side by side, the table and the exit code.
//!
//! # Not here
//!
//! - The checks: `check.rs`. An app's release: `release.rs`. Repositories: `apt.rs`. Fetching:
//!   `fetch.rs`.

mod apt;
mod changed;
mod check;
mod fetch;
mod release;
#[cfg(test)]
mod stub;

use std::any::Any;
use std::collections::BTreeSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;

use kubaos_core::apps::Catalog;
use kubaos_core::apps::Folder;
use kubaos_core::apps::action::Kind;
use kubaos_core::apps::catalog::CATALOG;
use kubaos_core::apt::Manifest;

use crate::changed::Changed;
use crate::check::Context;
use crate::check::Outcome;
use crate::check::Row;
use crate::check::chain;

/// The Ubuntu release KubaOS installs, as `install/iso/lib/build-iso.sh`'s `SUITE` names it.
const DEFAULT_RELEASE: &str = "resolute";

const USAGE: &str = "\
usage: kubaos-apps-verify [--root DIR] [--release CODENAME] [ID...]
       kubaos-apps-verify [--root DIR] [--release CODENAME] --changed BASE [--all]
       kubaos-apps-verify [--root DIR] --feeds [--codes FILE] [ID...]

Holds the Apps catalog to its upstreams: vendor keys and InRelease signatures, package
candidates, newest releases and their vendors' digests, DKMS sources' sha256, nixpkgs versions
and web app URLs. Every app with no ID. --changed checks the apps a branch changed since its
merge base with BASE, or with --all every app; an outage on a pin the branch changed fails.
--feeds checks the apps' newest releases alone and runs each app's release check against them,
and --codes writes each app's exit code to FILE.";

struct Args {
    root: PathBuf,
    release: String,
    changed: Option<String>,
    /// With `--changed`, every app, not only those the branch reaches.
    all: bool,
    feeds: bool,
    /// With `--feeds`, where each app's code goes.
    codes: Option<PathBuf>,
    ids: Vec<String>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Option<Args>, String> {
    let mut parsed = Args {
        root: PathBuf::from("."),
        release: DEFAULT_RELEASE.to_owned(),
        changed: None,
        all: false,
        feeds: false,
        codes: None,
        ids: Vec::new(),
    };
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} takes a value"));
        match arg.as_str() {
            "--help" | "-h" => return Ok(None),
            "--root" => parsed.root = PathBuf::from(value("--root")?),
            "--release" => parsed.release = value("--release")?,
            "--changed" => parsed.changed = Some(value("--changed")?),
            "--all" => parsed.all = true,
            "--feeds" => parsed.feeds = true,
            "--codes" => parsed.codes = Some(PathBuf::from(value("--codes")?)),
            flag if flag.starts_with('-') => return Err(format!("unknown flag {flag}")),
            _ if parsed.ids.contains(&arg) => return Err(format!("{arg} is named twice")),
            _ => parsed.ids.push(arg),
        }
    }
    if parsed.changed.is_some() && !parsed.ids.is_empty() {
        return Err("--changed takes no IDs".to_owned());
    }
    if parsed.changed.is_some() && parsed.feeds {
        return Err("--feeds and --changed don't go together".to_owned());
    }
    if parsed.all && parsed.changed.is_none() {
        return Err("--all goes with --changed".to_owned());
    }
    if parsed.codes.is_some() && !parsed.feeds {
        return Err("--codes goes with --feeds".to_owned());
    }
    Ok(Some(parsed))
}

#[expect(clippy::print_stdout, clippy::print_stderr, reason = "the command's output")]
fn main() -> ExitCode {
    let args = match parse(env::args().skip(1)) {
        Ok(Some(args)) => args,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("kubaos-apps-verify: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(rows) => {
            print!("{}", table(&rows));
            if env::var_os("GITHUB_ACTIONS").is_some_and(|on| on == "true") {
                print!("{}", annotations(&rows));
            }
            let warned = rows.iter().filter(|row| row.outcome == Outcome::Warning).count();
            if warned > 0 {
                eprintln!("kubaos-apps-verify: {warned} warned, upstream down");
            }
            let failed = rows.iter().filter(|row| row.outcome.fails()).count();
            if failed > 0 {
                eprintln!("kubaos-apps-verify: {failed} failed");
            }
            if let Some(path) = &args.codes
                && let Err(e) = fs::write(path, codes(&rows))
            {
                eprintln!("kubaos-apps-verify: writing {}: {e}", path.display());
                return ExitCode::from(2);
            }
            ExitCode::from(exit_code(&rows, args.feeds))
        }
        Err(Usage(e)) => {
            eprintln!("kubaos-apps-verify: {e}");
            ExitCode::from(2)
        }
    }
}

/// 1 when a row fails; else, for `--feeds`, 3 when a row warned, so `test/apps-check/run` can
/// count an app's outages; else 0: a check's warnings pass.
fn exit_code(rows: &[Row], feeds: bool) -> u8 {
    if rows.iter().any(|row| row.outcome.fails()) {
        1
    } else if feeds && rows.iter().any(|row| row.outcome == Outcome::Warning) {
        3
    } else {
        0
    }
}

/// Each app's code, as `--feeds` would exit for that app alone: a line `ID CODE` an app, in the
/// rows' order.
fn codes(rows: &[Row]) -> String {
    let mut apps: Vec<&str> = Vec::new();
    for row in rows {
        if !apps.contains(&row.app.as_str()) {
            apps.push(&row.app);
        }
    }
    let mut out = String::new();
    for app in apps {
        let own: Vec<Row> = rows.iter().filter(|row| row.app == app).cloned().collect();
        let _ = writeln!(out, "{app} {}", exit_code(&own, true));
    }
    out
}

/// A GitHub Actions `::warning::` line for each warning, so an outage shows on the run's summary
/// even though the run passes.
///
/// <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands#setting-a-warning-message>
fn annotations(rows: &[Row]) -> String {
    let mut out = String::new();
    for row in rows.iter().filter(|row| row.outcome == Outcome::Warning) {
        let message = format!("{} {} {}: {}", row.app, row.check, row.subject, row.detail);
        out.push_str("::warning title=Upstream down::");
        out.push_str(&escape(&message));
        out.push('\n');
    }
    out
}

/// `text` escaped for a workflow command's message: `%`, CR and LF would end or change it.
fn escape(text: &str) -> String {
    text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A")
}

/// An app that isn't the catalog's, or a catalog or manifest that can't be read.
struct Usage(String);

#[expect(clippy::print_stdout, clippy::print_stderr, reason = "the command's output")]
fn run(args: &Args) -> Result<Vec<Row>, Usage> {
    let catalog = Catalog::load(&args.root.join(CATALOG)).map_err(|e| Usage(chain(&e)))?;
    let manifest = Manifest::read(&args.root.join("system/packages.toml"))
        .map_err(|e| Usage(chain(&e)))?
        .unwrap_or_default();
    let mut fresh = None;
    let apps: Vec<&Folder> = match &args.changed {
        Some(base) => {
            if let Some(merge_base) = merge_base(&args.root, base) {
                fresh = Some(Changed::read(&args.root, &merge_base, &manifest));
                if args.all {
                    catalog.apps().iter().collect()
                } else {
                    changed(&args.root, &merge_base, &catalog)?
                }
            } else {
                eprintln!("kubaos-apps-verify: no merge base with {base}: every app, every pin counted as changed");
                fresh = Some(Changed::all(&manifest));
                catalog.apps().iter().collect()
            }
        }
        None if args.ids.is_empty() => catalog.apps().iter().collect(),
        None => args
            .ids
            .iter()
            .map(|id| {
                catalog
                    .get(id)
                    .ok_or_else(|| Usage(format!("the catalog has no app {id}")))
            })
            .collect::<Result<_, _>>()?,
    };
    if apps.is_empty() {
        println!("kubaos-apps-verify: no app to check");
        return Ok(Vec::new());
    }
    let root = args
        .root
        .canonicalize()
        .map_err(|e| Usage(format!("{}: {e}", args.root.display())))?;
    let mut context = Context::new(root, manifest, args.release.clone());
    if args.feeds {
        context = context.feeds();
    }
    if let Some(fresh) = fresh {
        context = context.with_changed(fresh);
    }
    Ok(side_by_side(&apps, |app| check::app(&context, app)))
}

/// `each` app's rows, in the apps' order. Each app waits on the network, so the apps run side by
/// side.
fn side_by_side(apps: &[&Folder], each: impl Fn(&Folder) -> Vec<Row> + Sync) -> Vec<Row> {
    thread::scope(|scope| {
        let running: Vec<_> = apps.iter().map(|app| (app, scope.spawn(|| each(app)))).collect();
        running
            .into_iter()
            .flat_map(|(app, rows)| rows.join().unwrap_or_else(|panic| vec![panicked(app, panic.as_ref())]))
            .collect()
    })
}

/// The error row of an app whose checks panicked, so the other apps' rows, and their issues, still
/// come through.
fn panicked(app: &Folder, panic: &(dyn Any + Send)) -> Row {
    let message = panic
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message");
    Row {
        app: app.id.clone(),
        check: "panic",
        subject: app.id.clone(),
        outcome: Outcome::Error,
        detail: format!("its checks stopped: {message}"),
    }
}

/// The merge base of `base` and `HEAD`; none when git finds none, as in a shallow clone.
fn merge_base(root: &Path, base: &str) -> Option<String> {
    let output = kubaos_git::at(root).args(["merge-base", base, "HEAD"]).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The apps whose folder changed since `merge_base`, and those taking packages from a vendor
/// repository whose pin or sources file changed.
fn changed<'a>(root: &Path, merge_base: &str, catalog: &'a Catalog) -> Result<Vec<&'a Folder>, Usage> {
    let output = kubaos_git::at(root)
        .args(["diff", "--name-only", merge_base, "HEAD", "--"])
        .output()
        .map_err(|e| Usage(format!("running git: {e}")))?;
    if !output.status.success() {
        return Err(Usage(format!(
            "git diff against {merge_base}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(touched(&String::from_utf8_lossy(&output.stdout), catalog))
}

/// The apps the changed `paths`, one a line, reach: an app's own folder, or the pin or sources
/// file of a vendor repository it takes packages from.
fn touched<'a>(paths: &str, catalog: &'a Catalog) -> Vec<&'a Folder> {
    let mut ids = BTreeSet::new();
    let mut repos = BTreeSet::new();
    let mut every_repo = false;
    for path in paths.lines() {
        if let Some(rest) = path.strip_prefix(&format!("{CATALOG}/"))
            && let Some((id, _)) = rest.split_once('/')
        {
            ids.insert(id.to_owned());
        } else if path == "system/packages.toml" {
            every_repo = true;
        } else if let Some(name) = path
            .strip_prefix("system/files/apt/sources.list.d/")
            .and_then(|file| file.strip_suffix(".sources"))
        {
            repos.insert(name.to_owned());
        }
    }
    catalog
        .apps()
        .iter()
        .filter(|app| {
            ids.contains(&app.id)
                || app.actions.iter().chain(app.setups.iter().flat_map(|setup| &setup.actions)).any(
                    |action| matches!(&action.kind, Kind::Apt { repo: Some(repo), .. } if every_repo || repos.contains(repo)),
                )
        })
        .collect()
}

/// The rows as a table, its columns as wide as their widest cell, each cell of the last column
/// left whole. A row is one line, its detail's line breaks made spaces, so `test/apps-check/run`
/// can take an app's rows by their first word.
fn table(rows: &[Row]) -> String {
    let header = ["APP", "CHECK", "WHAT", "RESULT", "DETAIL"];
    let details: Vec<String> = rows.iter().map(|row| row.detail.replace(['\r', '\n'], " ")).collect();
    let cells: Vec<[&str; 5]> = rows
        .iter()
        .zip(&details)
        .map(|(row, detail)| {
            [
                row.app.as_str(),
                row.check,
                row.subject.as_str(),
                row.outcome.word(),
                detail.as_str(),
            ]
        })
        .collect();
    let mut widths = header.map(str::len);
    for line in &cells {
        for (width, cell) in widths.iter_mut().zip(line) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let mut out = String::new();
    for line in std::iter::once(&header).chain(&cells) {
        for (i, cell) in line.iter().enumerate() {
            if i + 1 == line.len() {
                out.push_str(cell);
            } else {
                out.push_str(cell);
                out.push_str(&" ".repeat(widths[i] - cell.chars().count() + 2));
            }
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests;
