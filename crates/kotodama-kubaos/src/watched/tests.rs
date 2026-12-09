use std::fs;
use std::sync::mpsc;
use std::time::Duration;

use kotodama_extension::watch::EventKind;
use kotodama_extension::watch::RecursiveMode;
use kotodama_extension::watch::Watcher;
use kotodama_extension::watch::notify::event::AccessKind;
use kotodama_extension::watch::notify::event::AccessMode;
use kotodama_extension::watch::notify::event::CreateKind;
use kotodama_extension::watch::notify::event::ModifyKind;
use kotodama_extension::watch::notify::event::RemoveKind;
use kotodama_extension::watch::notify::event::RenameMode;
use tempfile::TempDir;

use super::*;

const FILE: &str = "/run/user/1000/kubaos-drives";

fn event(kind: EventKind, path: &str) -> Event {
    Event::new(kind).add_path(path.into())
}

#[test]
fn a_write_a_rename_onto_and_a_creation_of_the_file_change_it() {
    let file = Path::new(FILE);

    for kind in [
        EventKind::Modify(ModifyKind::Any),
        EventKind::Modify(ModifyKind::Name(RenameMode::To)),
        EventKind::Create(CreateKind::File),
    ] {
        assert!(changes(&event(kind, FILE), file), "{kind:?}");
    }
}

#[test]
fn opening_or_reading_the_file_doesnt_change_it() {
    let file = Path::new(FILE);

    for kind in [
        EventKind::Access(AccessKind::Open(AccessMode::Any)),
        EventKind::Access(AccessKind::Read),
        EventKind::Access(AccessKind::Close(AccessMode::Read)),
    ] {
        assert!(!changes(&event(kind, FILE), file), "{kind:?}");
    }
}

#[test]
fn a_change_of_another_file_in_the_folder_doesnt_count() {
    let other = event(EventKind::Modify(ModifyKind::Any), "/run/user/1000/kubaos-other");

    assert!(!changes(&other, Path::new(FILE)));
}

#[test]
fn a_watcher_reading_its_file_once_it_settles_isnt_set_off_again() {
    // Regression: SuplenC/kotodama#240.
    let root = TempDir::new().unwrap();
    let dir = root.path().canonicalize().unwrap();
    let file = dir.join("desk");
    fs::write(&file, "1").unwrap();
    let (settled, reads) = mpsc::channel();
    let changed = file.clone();
    let read = file.clone();
    let watcher = Watcher::start(
        "watch",
        RecursiveMode::NonRecursive,
        Duration::from_millis(50),
        move |event, _| changes(event, &changed),
        move |_| {
            let _ = settled.send(fs::read_to_string(&read).unwrap());
        },
    )
    .unwrap_or_else(|err| panic!("starting the watcher: {}", why(&err)));
    watcher.watch(vec![dir]);

    fs::write(&file, "2").unwrap();

    assert_eq!(reads.recv_timeout(Duration::from_secs(5)).unwrap(), "2");
    assert!(reads.recv_timeout(Duration::from_millis(500)).is_err());
}

#[test]
fn a_toml_file_made_written_or_removed_in_the_folder_changes_it() {
    let dir = Path::new("/home/tester/.config/kotodama");

    for kind in [
        EventKind::Create(CreateKind::File),
        EventKind::Modify(ModifyKind::Any),
        EventKind::Modify(ModifyKind::Name(RenameMode::To)),
        EventKind::Remove(RemoveKind::File),
    ] {
        assert!(
            changes_in(&event(kind, "/home/tester/.config/kotodama/zz.toml"), dir, "toml"),
            "{kind:?}"
        );
    }
}

#[test]
fn reading_a_toml_file_or_changing_another_file_doesnt_change_the_folder() {
    let dir = Path::new("/home/tester/.config/kotodama");
    let write = EventKind::Modify(ModifyKind::Any);

    for (kind, path) in [
        (
            EventKind::Access(AccessKind::Open(AccessMode::Read)),
            "/home/tester/.config/kotodama/zz.toml",
        ),
        (write, "/home/tester/.config/kotodama/user.toml.new"),
        (write, "/home/tester/.config/kotodama/extensions/x/manifest.toml"),
        (write, "/home/tester/.config/other/zz.toml"),
    ] {
        assert!(!changes_in(&event(kind, path), dir, "toml"), "{kind:?} {path}");
    }
}

#[test]
fn a_toml_file_made_in_a_folder_that_appears_after_the_watch_starts_is_seen() {
    let root = TempDir::new().unwrap();
    let dir = root.path().canonicalize().unwrap().join("kotodama");
    let (settled, seen) = mpsc::channel();
    let watched = dir.clone();
    let watcher = Watcher::start(
        "watch",
        RecursiveMode::NonRecursive,
        Duration::from_millis(50),
        move |event, _| changes_in(event, &watched, "toml"),
        move |_| {
            let _ = settled.send(());
        },
    )
    .unwrap_or_else(|err| panic!("starting the watcher: {}", why(&err)));
    watcher.watch(vec![dir.clone()]);

    fs::create_dir(&dir).unwrap();
    // The folder is watched once the watcher has seen it appear.
    std::thread::sleep(Duration::from_millis(200));
    fs::write(dir.join("zz.toml"), "[selected_text]\nenabled = false\n").unwrap();

    assert!(seen.recv_timeout(Duration::from_secs(5)).is_ok());
}

#[test]
fn a_watcher_that_cant_start_names_the_limit_that_ran_out() {
    let other = notify::Error::generic("no such folder");

    let instances = why(&notify::Error::io(std::io::Error::from_raw_os_error(EMFILE)));
    let watches = why(&notify::Error::new(notify::ErrorKind::MaxFilesWatch));

    assert!(instances.contains("fs.inotify.max_user_instances"), "{instances}");
    assert!(watches.contains("fs.inotify.max_user_watches"), "{watches}");
    assert_eq!(why(&other), other.to_string());
}
