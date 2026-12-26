use std::io;
use std::sync::mpsc;

use kotodama_protocol::Manifest;
use kotodamad::discovery::Found;

use super::*;
use crate::fake::FakeRunner;
use crate::run::OnEnd;
use crate::run::OnLine;

const HOME: &str = "/home/tester";

/// A runner whose every failure quotes the whole command line, as a launcher's error may.
struct Quoting;

impl Runner for Quoting {
    fn output(&self, argv: &[String]) -> Result<String, RunError> {
        Err(RunError::Failed {
            program: argv.join(" "),
            stderr: argv.join(" "),
        })
    }

    fn output_within(&self, argv: &[String], _limit: Duration) -> Result<String, RunError> {
        self.output(argv)
    }

    fn launch(&self, argv: &[String], _delay: Duration) -> Result<(), RunError> {
        Err(RunError::Launch(io::Error::new(
            io::ErrorKind::NotFound,
            format!("couldn't start {}", argv.join(" ")),
        )))
    }

    fn background(&self, argv: &[String], _line: OnLine, _ended: OnEnd) -> Result<(), RunError> {
        Err(RunError::Start {
            program: argv.join(" "),
            source: io::Error::other(argv.join(" ")),
        })
    }
}

fn path_of(text: &str) -> Option<PathBuf> {
    candidate(text, Some(Path::new(HOME))).map(|candidate| candidate.path)
}

/// The Manifest's patterns, compiled as the Daemon compiles them.
fn sent(text: &str) -> bool {
    let manifest = Manifest::from_toml(include_str!("../../../manifest.toml")).unwrap();
    let found = Found::new(manifest, PathBuf::new()).unwrap();
    found.patterns.iter().any(|pattern| pattern.is_match(text))
}

#[test]
fn an_absolute_path_is_a_path_between_blanks() {
    assert_eq!(path_of("/etc/hosts"), Some(PathBuf::from("/etc/hosts")));
    assert_eq!(path_of("  /etc/hosts\n"), Some(PathBuf::from("/etc/hosts")));
    assert_eq!(path_of("/"), Some(PathBuf::from("/")));
}

#[test]
fn the_home_expands_from_a_tilde_and_from_home() {
    for text in ["~/notes.md", "$HOME/notes.md", "${HOME}/notes.md"] {
        assert_eq!(path_of(text), Some(PathBuf::from("/home/tester/notes.md")), "{text}");
    }
    for text in ["~", "$HOME", "${HOME}", "~/"] {
        assert_eq!(path_of(text), Some(PathBuf::from("/home/tester/")), "{text}");
    }
}

#[test]
fn text_that_is_not_an_absolute_path_names_nothing() {
    for text in [
        "notes.md",
        "./notes.md",
        "../notes.md",
        "src/main.rs",
        "~tester/notes.md",
        "$HOMEDIR/notes.md",
        "$XDG_CONFIG_HOME/kubaos",
        "/etc/hosts and more",
        "see /etc/hosts",
        "",
        "   ",
    ] {
        assert_eq!(path_of(text), None, "{text:?}");
    }
}

#[test]
fn the_home_expands_only_when_there_is_an_absolute_one() {
    assert!(candidate("~/notes.md", None).is_none());
    assert!(candidate("~/notes.md", Some(Path::new("relative"))).is_none());
}

#[test]
fn text_longer_than_any_path_names_nothing() {
    let long = format!("/{}", "a".repeat(PATH_MAX));

    assert!(candidate(&long, Some(Path::new(HOME))).is_none());
}

#[test]
fn a_file_that_exists_is_shown_with_its_spelling_under_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("report.pdf");
    std::fs::write(&file, "").unwrap();
    let text = file.to_str().unwrap();

    let reading = candidate(text, None).unwrap().check().unwrap();

    assert_eq!(reading.sort, SORT);
    assert_eq!(reading.item.id, READING);
    assert_eq!(reading.item.title, "Show in Files");
    assert_eq!(reading.item.subtitle.as_deref(), Some(text));
    assert_eq!(reading.item.kind, ItemKind::File { path: file.clone() });
    assert_eq!(reading.item.actions.len(), 1);
    assert_eq!(reading.item.actions[0].id, SHOW);
}

#[test]
fn a_folder_written_as_kotodamas_open_reads_it_has_no_reading() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("Downloads")).unwrap();
    let absolute = home.path().join("Downloads");

    for text in [absolute.to_str().unwrap(), "~/Downloads", "  ~/Downloads\n", "~/"] {
        let reading = candidate(text, Some(home.path())).unwrap().check();

        assert!(reading.is_none(), "{text}");
    }
}

#[test]
fn a_folder_written_as_kotodamas_open_does_not_read_it_is_shown_as_a_folder() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("Downloads")).unwrap();

    for (text, path) in [
        ("~", home.path().to_path_buf()),
        ("$HOME", home.path().to_path_buf()),
        ("${HOME}", home.path().to_path_buf()),
        ("$HOME/Downloads", home.path().join("Downloads")),
        ("${HOME}/Downloads/", home.path().join("Downloads")),
    ] {
        let reading = candidate(text, Some(home.path())).unwrap().check().unwrap();

        assert_eq!(reading.item.kind, ItemKind::Folder { path }, "{text}");
        assert_eq!(reading.item.subtitle.as_deref(), Some(text));
    }
}

#[test]
fn a_file_is_shown_however_it_is_written() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("notes.md"), "").unwrap();
    let absolute = home.path().join("notes.md");

    for text in [
        absolute.to_str().unwrap(),
        "~/notes.md",
        "$HOME/notes.md",
        "${HOME}/notes.md",
    ] {
        let reading = candidate(text, Some(home.path())).unwrap().check().unwrap();

        assert_eq!(reading.item.kind, ItemKind::File { path: absolute.clone() }, "{text}");
    }
}

#[test]
fn a_file_under_the_home_is_shown_as_a_file() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("notes.md"), "").unwrap();

    let reading = candidate("~/notes.md", Some(home.path())).unwrap().check().unwrap();

    assert_eq!(
        reading.item.kind,
        ItemKind::File {
            path: home.path().join("notes.md")
        }
    );
    assert_eq!(reading.item.subtitle.as_deref(), Some("~/notes.md"));
}

#[test]
fn a_path_that_does_not_exist_has_no_reading() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");

    assert!(candidate(missing.to_str().unwrap(), None).unwrap().check().is_none());
}

#[test]
fn the_sort_is_kotodamas_path_sort() {
    assert!(kotodama_protocol::READING_SORTS.contains(&SORT));
}

#[test]
fn neither_a_candidate_nor_its_reading_debug_prints_the_text() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("secret-plans.md"), "").unwrap();
    let candidate = candidate("~/secret-plans.md", Some(home.path())).unwrap();

    let printed = format!("{candidate:?} {:?}", candidate.check().unwrap());

    assert!(!printed.contains("secret-plans"), "{printed}");
}

/// Checks whose looks wait for `release` before each answer, saying on `started` when each
/// begins, as on a mount that doesn't answer; their answers go to the returned receiver.
fn held_checks(started: mpsc::Sender<()>, release: mpsc::Receiver<()>) -> (Checks, mpsc::Receiver<(u64, bool)>) {
    let (send, answers) = mpsc::channel();
    let checks = Checks::start(
        move |candidate| {
            started.send(()).unwrap();
            release.recv().unwrap();
            candidate.check()
        },
        move |id, reading| {
            let _ = send.send((id, reading.is_some()));
        },
    )
    .unwrap();
    (checks, answers)
}

#[test]
fn each_look_answers_on_the_thread_in_turn() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("report.pdf");
    std::fs::write(&file, "").unwrap();
    let (send, answers) = mpsc::channel();
    let checks = Checks::start(Candidate::check, move |id, reading| {
        send.send((id, reading.is_some())).unwrap();
    })
    .unwrap();

    let first = checks.check(1, candidate(file.to_str().unwrap(), None).unwrap());
    let found = answers.recv_timeout(Duration::from_secs(5)).unwrap();
    let second = checks.check(2, candidate("/nonexistent/kubaos", None).unwrap());
    let missing = answers.recv_timeout(Duration::from_secs(5)).unwrap();

    assert_eq!((first, second), (None, None));
    assert_eq!(found, (1, true));
    assert_eq!(missing, (2, false));
}

#[test]
fn while_a_look_hangs_only_the_newest_path_waits_and_it_is_looked_at_after() {
    let (started, began) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let (checks, answers) = held_checks(started, released);
    checks.check(1, candidate("/", None).unwrap());
    began.recv_timeout(Duration::from_secs(5)).unwrap();

    let second = checks.check(2, candidate("/nonexistent/two", None).unwrap());
    let third = checks.check(3, candidate("/nonexistent/three", None).unwrap());
    release.send(()).unwrap();
    began.recv_timeout(Duration::from_secs(5)).unwrap();
    release.send(()).unwrap();

    assert_eq!((second, third), (None, Some(2)));
    assert_eq!(answers.recv_timeout(Duration::from_secs(5)).unwrap(), (1, false));
    assert_eq!(answers.recv_timeout(Duration::from_secs(5)).unwrap(), (3, false));
}

#[test]
fn a_look_that_hangs_is_told_once_and_forgotten_once_it_returns() {
    let (started, began) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let (checks, answers) = held_checks(started, released);
    checks.check(1, candidate("/", None).unwrap());
    began.recv_timeout(Duration::from_secs(5)).unwrap();

    let early = checks.check(2, candidate("/nonexistent/two", None).unwrap());
    let told_early = checks.shared.lock().told;
    std::thread::sleep(STUCK + Duration::from_millis(100));
    checks.check(3, candidate("/nonexistent/three", None).unwrap());
    let told_late = checks.shared.lock().told;
    release.send(()).unwrap();
    answers.recv_timeout(Duration::from_secs(5)).unwrap();
    began.recv_timeout(Duration::from_secs(5)).unwrap();
    let told_while_the_next_looks = checks.shared.lock().told;
    release.send(()).unwrap();
    answers.recv_timeout(Duration::from_secs(5)).unwrap();

    assert_eq!(early, None);
    assert!(!told_early);
    assert!(told_late);
    assert!(!told_while_the_next_looks);
}

#[test]
fn show_in_files_starts_files_with_the_entry_selected() {
    let runner = FakeRunner::default();
    let kind = ItemKind::File {
        path: PathBuf::from("/home/tester/notes.md"),
    };

    let ran = run(SHOW, &kind, &runner).unwrap();

    assert_eq!(ran, Ran::Close);
    assert_eq!(
        runner.launched.borrow().as_slice(),
        [(
            ["nautilus", "--select", "/home/tester/notes.md"]
                .map(str::to_owned)
                .to_vec(),
            Duration::ZERO
        )]
    );
}

#[test]
fn a_failed_show_in_files_says_nothing_of_the_text() {
    let kind = ItemKind::File {
        path: PathBuf::from("/home/tester/secret-plans"),
    };

    let err = run(SHOW, &kind, &Quoting).unwrap_err();

    assert_eq!(err, "Files couldn't be started: entity not found");
    assert!(!err.contains("secret-plans"), "{err}");
}

#[test]
fn a_failure_of_any_kind_names_neither_the_path_nor_the_command() {
    let errors = [
        RunError::Failed {
            program: "nautilus --select /home/tester/secret-plans".to_owned(),
            stderr: "/home/tester/secret-plans: no such file".to_owned(),
        },
        RunError::Start {
            program: "nautilus --select /home/tester/secret-plans".to_owned(),
            source: io::Error::other("/home/tester/secret-plans"),
        },
    ];

    for err in errors {
        let said = failed(&err);
        assert!(!said.contains("secret-plans"), "{said}");
    }
}

#[test]
fn another_action_or_a_kind_that_is_no_path_is_refused() {
    let runner = FakeRunner::default();
    let file = ItemKind::File {
        path: PathBuf::from("/etc/hosts"),
    };
    let text = ItemKind::Text {
        text: "/etc/hosts".to_owned(),
    };

    assert_eq!(
        run("open", &file, &runner).unwrap_err(),
        "\"Show in Files\" has no Action `open`"
    );
    assert_eq!(
        run(SHOW, &text, &runner).unwrap_err(),
        "\"Show in Files\" got no path to show"
    );
    assert!(runner.launched.borrow().is_empty());
}

#[test]
fn the_daemon_sends_the_text_that_may_be_a_path() {
    for text in [
        "/etc/hosts",
        "  /etc/hosts\n",
        "~",
        "~/notes.md",
        "$HOME",
        "$HOME/notes.md",
        "${HOME}/notes.md",
    ] {
        assert!(sent(text), "{text:?}");
    }
}

#[test]
fn the_daemon_never_sends_prose_or_a_relative_path() {
    for text in [
        "Meet me at noon",
        "see /etc/hosts",
        "/etc/hosts and more",
        "and/or",
        "notes.md",
        "src/main.rs",
        "~ is home",
        "/ is the root\nof it all",
        "$5 for the lot",
    ] {
        assert!(!sent(text), "{text:?}");
    }
}

#[test]
fn show_in_files_starts_files_with_a_folder_selected_in_its_parent() {
    let runner = FakeRunner::default();
    let folder = ItemKind::Folder {
        path: PathBuf::from("/home/tester"),
    };

    let ran = run(SHOW, &folder, &runner).unwrap();

    assert_eq!(ran, Ran::Close);
    assert_eq!(runner.launched.borrow()[0].0, files::show("/home/tester"));
}
