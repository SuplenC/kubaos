use std::ffi::OsStr;
use std::fs;

use kubaos_core::apps::release::Asset;
use kubaos_core::sandbox;
use sha2::Digest as _;
use sha2::Sha256;

use super::*;
use crate::check::Row;
use crate::stub::Reply;
use crate::stub::Stub;

/// The app `tool`, `actions` after a GitHub release of `owner/tool`, in the folder `dir`.
fn tool(dir: &Path, actions: &str) -> Folder {
    let text = format!(
        r#"name = "Tool"
category = "ai"
tags = ["tool"]
summary = "A tool for the tests."
description = """\
A tool for the tests."""
description_from = "https://example.com/README.md"
icon = "openai"
keeps = """\
Nothing stays."""

{actions}"#
    );
    Folder::parse("tool", dir, &text).unwrap()
}

/// Ollama's shape: a tarball unpacked into a folder of its version, a second one unpacked into a
/// folder of the first, links into both, and a run of a program in the first.
const UNPACKED: &str = r#"[release]
github = "owner/tool"
tag = "v*"
digest = "github"
check = ["./works", "@DOWNLOADS@", "@VERSION@"]

[[action]]
name = "Download the tool"
kind = "download"
to = "/opt/tool/@VERSION@"
unpack = "tar-gz"
strip = 1
amd64 = { file = "tool.tar.gz" }

[[action]]
name = "Download the tool's plugins"
kind = "download"
to = "/opt/tool/@VERSION@/plugins"
unpack = "tar-gz"
amd64 = { file = "plugins.tar.gz" }

[[action]]
name = "Put the tool on your PATH"
kind = "symlink"
to = "/usr/local/bin/tool"
target = "/opt/tool/@VERSION@/bin/tool"

[[action]]
name = "Put the plugin on your PATH"
kind = "symlink"
to = "/usr/local/bin/tool-plugin"
target = "/opt/tool/@VERSION@/plugins/plugin"

[[action]]
name = "Set the tool up"
kind = "run"
do = ["sh", "/opt/tool/@VERSION@/bin/setup", "--quiet"]
check = ["test", "-e", "/etc/tool"]
undo = ["rm", "-f", "/etc/tool"]
root = true
"#;

/// The rows `each` reports.
fn rows(each: impl FnOnce(&mut Report<'_>)) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut row = |check, subject, outcome, detail| {
        rows.push(Row {
            app: "tool".to_owned(),
            check,
            subject,
            outcome,
            detail,
        });
    };
    each(&mut row);
    rows
}

fn of<'a>(rows: &'a [Row], check: &str) -> Vec<&'a Row> {
    rows.iter().filter(|row| row.check == check).collect()
}

fn sha256(bytes: &[u8]) -> Digest {
    Digest::Sha256(fetch::hex(&Sha256::digest(bytes)))
}

/// A gzipped tarball of `files` (path and text), made by tar from a folder of them.
fn tarball(files: &[(&str, &str)]) -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("from");
    for (path, text) in files {
        let path = from.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    // Its top entries by name, not `.`, so `--strip-components=1` takes off the first folder.
    let mut tops: Vec<&str> = files.iter().filter_map(|(path, _)| path.split('/').next()).collect();
    tops.sort_unstable();
    tops.dedup();
    let archive = dir.path().join("archive.tar.gz");
    let mut args = vec![
        OsStr::new("-czf"),
        archive.as_os_str(),
        OsStr::new("-C"),
        from.as_os_str(),
    ];
    args.extend(tops.iter().map(OsStr::new));
    let made = sandbox::output("tar", args);
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    fs::read(archive).unwrap()
}

/// A feed for [`checked`], always failing.
struct Failing {
    down: bool,
}

impl Web for Failing {
    fn get(&mut self, url: &str) -> Result<Vec<u8>, WebError> {
        Err(self.error(url))
    }

    fn github(&mut self, path: &str) -> Result<serde_json::Value, WebError> {
        Err(self.error(path))
    }

    fn modified(&mut self, url: &str) -> Result<String, WebError> {
        Err(self.error(url))
    }
}

impl Failing {
    fn error(&self, url: &str) -> WebError {
        if self.down {
            WebError::down(url, "HTTP 503")
        } else {
            WebError::answered(url, "HTTP 404")
        }
    }
}

#[test]
fn a_feed_that_is_down_warns_and_one_that_answers_wrong_fails() {
    let dir = tempfile::tempdir().unwrap();
    let app = tool(dir.path(), UNPACKED);

    let down = rows(|row| checked(&app, true, &mut Failing { down: true }, row));
    let wrong = rows(|row| checked(&app, true, &mut Failing { down: false }, row));

    // The app has files for amd64 alone, so only amd64's release is looked for.
    assert_eq!(down.len(), 1, "{down:?}");
    assert_eq!(down[0].check, "release");
    assert_eq!(down[0].subject, "github:owner/tool (amd64)");
    assert_eq!(down[0].outcome, Outcome::Warning);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert_eq!(wrong[0].outcome, Outcome::Error);
}

#[test]
fn an_app_with_no_release_has_no_release_rows() {
    let dir = tempfile::tempdir().unwrap();
    let app = tool(
        dir.path(),
        r#"[[action]]
name = "Install the tool"
kind = "apt"
packages = ["tool"]
"#,
    );

    assert!(rows(|row| checked(&app, true, &mut Failing { down: true }, row)).is_empty());
}

/// The newest release `1.0`, each of `files` (as the action names it, the name it is served by,
/// and its digest) served by `stub`.
fn newest(stub: &Stub, files: &[(&str, &str, Option<Digest>)]) -> Newest {
    Newest {
        version: "1.0".to_owned(),
        assets: files
            .iter()
            .map(|(file, served, digest)| {
                let asset = Asset {
                    url: stub.url(&format!("/{served}")),
                    digest: digest.clone(),
                };
                ((*file).to_owned(), asset)
            })
            .collect(),
    }
}

#[test]
fn each_file_is_held_to_its_vendors_digest() {
    let dir = tempfile::tempdir().unwrap();
    let app = tool(dir.path(), UNPACKED);
    let stub = Stub::always(Reply::Body(b"served".to_vec()));
    let release = newest(
        &stub,
        &[
            ("tool.tar.gz", "tool.tar.gz", Some(sha256(b"served"))),
            ("plugins.tar.gz", "plugins.tar.gz", Some(sha256(b"other"))),
        ],
    );

    let rows = rows(|row| served(&app, "amd64", &release, None, false, row));

    let digests = of(&rows, "digest");
    assert_eq!(digests.len(), 2, "{rows:?}");
    let plugins = digests
        .iter()
        .find(|row| row.subject == "plugins.tar.gz (amd64)")
        .unwrap();
    assert_eq!(plugins.outcome, Outcome::Mismatch);
    assert!(
        plugins.detail.contains(&sha256(b"other").to_string()),
        "{}",
        plugins.detail
    );
    let tool = digests.iter().find(|row| row.subject == "tool.tar.gz (amd64)").unwrap();
    assert_eq!(tool.outcome, Outcome::Ok, "{}", tool.detail);
}

#[test]
fn a_file_with_no_digest_is_a_note_and_a_sha512_is_checked_as_one() {
    let dir = tempfile::tempdir().unwrap();
    let app = tool(dir.path(), UNPACKED);
    let stub = Stub::always(Reply::Body(b"served".to_vec()));
    let sha512 = fetch::hex(&sha2::Sha512::digest(b"served"));
    let release = newest(
        &stub,
        &[
            ("tool.tar.gz", "tool.tar.gz", None),
            ("plugins.tar.gz", "plugins.tar.gz", Some(Digest::Sha512(sha512))),
        ],
    );

    let rows = rows(|row| served(&app, "amd64", &release, None, false, row));

    let digests = of(&rows, "digest");
    let none = digests.iter().find(|row| row.subject == "tool.tar.gz (amd64)").unwrap();
    assert_eq!(none.outcome, Outcome::Note);
    assert!(
        none.detail.contains(&sha256(b"served").hex().to_owned()),
        "{}",
        none.detail
    );
    let plugins = digests
        .iter()
        .find(|row| row.subject == "plugins.tar.gz (amd64)")
        .unwrap();
    assert_eq!(plugins.outcome, Outcome::Ok, "{}", plugins.detail);
}

#[test]
fn a_file_that_is_down_warns_and_looks_into_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let app = tool(dir.path(), UNPACKED);
    let stub = Stub::always(Reply::Status(503));
    let release = newest(&stub, &[("tool.tar.gz", "tool.tar.gz", Some(sha256(b"x")))]);
    let downloads = tempfile::tempdir().unwrap();

    let rows = rows(|row| served(&app, "amd64", &release, Some(downloads.path()), true, row));

    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].outcome, Outcome::Warning);
}

/// The two tarballs of [`UNPACKED`], the main one `tool` its files, served with their digests.
fn unpacked(tool: &[(&str, &str)]) -> (Stub, Newest) {
    let main = tarball(tool);
    let plugins = tarball(&[("plugin", "plugin")]);
    let (main_digest, plugins_digest) = (sha256(&main), sha256(&plugins));
    let stub = Stub::new(move |path, _| match path {
        "/tool-1.0.tar.gz" => Reply::Body(main.clone()),
        "/plugins.tar.gz" => Reply::Body(plugins.clone()),
        _ => Reply::Status(404),
    });
    let release = newest(
        &stub,
        &[
            ("tool.tar.gz", "tool-1.0.tar.gz", Some(main_digest)),
            ("plugins.tar.gz", "plugins.tar.gz", Some(plugins_digest)),
        ],
    );
    (stub, release)
}

#[test]
fn each_path_the_app_names_in_an_unpacked_download_is_looked_for_in_the_one_that_holds_it() {
    let dir = tempfile::tempdir().unwrap();
    let app = tool(dir.path(), UNPACKED);
    let (_stub, release) = unpacked(&[("tool-1.0/bin/tool", "tool"), ("tool-1.0/bin/setup", "setup")]);
    let downloads = tempfile::tempdir().unwrap();

    let rows = rows(|row| served(&app, "amd64", &release, Some(downloads.path()), false, row));

    let layout = of(&rows, "layout");
    let subjects: Vec<&str> = layout.iter().map(|row| row.subject.as_str()).collect();
    assert_eq!(
        subjects,
        [
            "/opt/tool/@VERSION@/bin/setup",
            "/opt/tool/@VERSION@/bin/tool",
            "/opt/tool/@VERSION@/plugins/plugin",
        ]
    );
    assert!(layout.iter().all(|row| row.outcome == Outcome::Ok), "{rows:?}");
    assert!(of(&rows, "works").is_empty());
}

#[test]
fn a_release_that_moved_a_file_the_app_links_to_fails() {
    let dir = tempfile::tempdir().unwrap();
    let app = tool(dir.path(), UNPACKED);
    let (_stub, release) = unpacked(&[("tool-1.0/tool", "tool"), ("tool-1.0/bin/setup", "setup")]);
    let downloads = tempfile::tempdir().unwrap();

    let rows = rows(|row| served(&app, "amd64", &release, Some(downloads.path()), false, row));

    let moved = of(&rows, "layout")
        .into_iter()
        .find(|row| row.subject == "/opt/tool/@VERSION@/bin/tool")
        .unwrap();
    assert_eq!(moved.outcome, Outcome::Mismatch);
    assert!(moved.detail.contains("has no bin/tool"), "{}", moved.detail);
}

/// The app's folder, with its `works` script: passing when the release's main file is in the
/// folder it is given and the version is 1.0, else saying why.
fn with_works(dir: &Path) -> Folder {
    sandbox::program(
        &dir.join("works"),
        "#!/bin/sh\n[ -f \"$1/tool-1.0.tar.gz\" ] || { echo \"no tarball in $1\" >&2; exit 1; }\n[ \"$2\" = 1.0 ] || { echo \"got $2\" >&2; exit 1; }\n",
    );
    tool(dir, UNPACKED)
}

#[test]
fn the_apps_check_runs_against_the_newest_releases_files() {
    let dir = tempfile::tempdir().unwrap();
    let app = with_works(dir.path());
    let (_stub, release) = unpacked(&[("tool-1.0/bin/tool", "tool"), ("tool-1.0/bin/setup", "setup")]);
    let downloads = tempfile::tempdir().unwrap();

    let rows = rows(|row| served(&app, "amd64", &release, Some(downloads.path()), true, row));

    let works = of(&rows, "works");
    assert_eq!(works.len(), 1, "{rows:?}");
    assert_eq!(works[0].outcome, Outcome::Ok, "{}", works[0].detail);
    assert_eq!(works[0].subject, "./works @DOWNLOADS@ @VERSION@");
}

#[test]
fn the_apps_check_runs_from_a_folder_named_by_a_relative_path() {
    // The catalog's folders are named from the checkout, `./apps/<id>`, as the command is run.
    let dir = tempfile::tempdir_in(".").unwrap();
    let relative = Path::new(".").join(dir.path().file_name().unwrap());
    let app = with_works(&relative);
    let (_stub, release) = unpacked(&[("tool-1.0/bin/tool", "tool"), ("tool-1.0/bin/setup", "setup")]);
    let downloads = tempfile::tempdir().unwrap();

    let rows = rows(|row| served(&app, "amd64", &release, Some(downloads.path()), true, row));

    let works = of(&rows, "works");
    assert_eq!(works.len(), 1, "{rows:?}");
    assert_eq!(works[0].outcome, Outcome::Ok, "{}", works[0].detail);
}

#[test]
fn a_check_that_fails_is_an_error_with_its_last_words() {
    let dir = tempfile::tempdir().unwrap();
    let app = with_works(dir.path());
    let (_stub, mut release) = unpacked(&[("tool-1.0/bin/tool", "tool"), ("tool-1.0/bin/setup", "setup")]);
    release.version = "2.0".to_owned();
    let downloads = tempfile::tempdir().unwrap();

    let rows = rows(|row| served(&app, "amd64", &release, Some(downloads.path()), true, row));

    let works = of(&rows, "works");
    assert_eq!(works.len(), 1, "{rows:?}");
    assert_eq!(works[0].outcome, Outcome::Error);
    assert!(works[0].detail.ends_with("got 2.0"), "{}", works[0].detail);
}

#[test]
fn a_fetch_error_is_a_web_error_of_its_url_down_when_an_outage() {
    let stub = Stub::always(Reply::Status(503));
    let url = stub.url("/feed.json");
    let down = web_error(&url, &fetch::get(&url).unwrap_err());
    let missing = Stub::always(Reply::Status(404));
    let gone = web_error(&missing.url("/x"), &fetch::get(&missing.url("/x")).unwrap_err());

    assert!(down.down);
    assert_eq!(down.url, url);
    assert!(!down.why.starts_with("fetching"), "{}", down.why);
    assert!(!gone.down);
}
