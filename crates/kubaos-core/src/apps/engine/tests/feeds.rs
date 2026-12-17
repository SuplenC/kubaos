//! An app's vendor that can't say its newest release: an installed app keeps the release its
//! journals record, however an older release of KubaOS wrote them, and an app the machine may
//! not have is taken in without asking a vendor it doesn't need.

use std::fs;

use super::Engine;
use super::EngineError;
use super::Events;
use super::Keeper;
use super::World;
use super::app;
use super::deb_app;
use super::release_table;
use super::serve_deb;
use crate::apps::action::Kind;
use crate::apps::action::Side;
use crate::apps::journal::Journal;
use crate::update::event::UpdateEvent;

/// Runs `go` with an engine of `world`, reporting to `events`.
fn with_engine<T>(
    world: &World,
    events: &mut Events,
    go: impl FnOnce(&mut Engine<'_>) -> Result<T, EngineError>,
) -> Result<T, EngineError> {
    let mut root = world.root();
    let mut user_host = world.host.clone();
    let keeper = Keeper::new(&mut user_host, Side::User, &world.catalog, &world.user_journals);
    let mut engine = Engine::new(keeper, &mut root, &world.root_journals, &world.lock, events, true);
    go(&mut engine)
}

/// The app `id`'s root journal as a release of KubaOS before steps named their release's files
/// wrote it: each download by its URL and digest alone.
fn files_unnamed(world: &World, id: &str) {
    let mut journal = world.journals(id).1.unwrap();
    for entry in &mut journal.entries {
        if let Kind::Deb { amd64, arm64, .. } | Kind::Download { amd64, arm64, .. } = &mut entry.action.kind {
            for download in [amd64, arm64].into_iter().flatten() {
                download.file = None;
            }
        }
    }
    journal.save(&world.root_journals).unwrap();
}

/// Whether `events` hold the note that the app named `Test` stays at `version`.
fn stays_at(events: &Events, version: &str) -> bool {
    let said = format!("Test stays at {version}: ");
    events
        .0
        .iter()
        .any(|e| matches!(e, UpdateEvent::Note { text } if text.starts_with(&said)))
}

/// The vendor app of [`deb_app`] with a configure step besides.
fn configured_deb_app() -> String {
    format!(
        "{}\n[[action]]\nname = \"Pick its theme\"\nstage = \"configure\"\nkind = \"file\"\n\
         to = \"~/.config/kubaos/vendor-app/theme\"\ntext = \"dark\\n\"\n",
        deb_app()
    )
}

#[test]
fn an_update_whose_vendor_is_down_keeps_a_release_recorded_before_steps_named_their_files() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    files_unnamed(&world, "vendor-app");
    world.feed_down("vendor-app");
    let from = world.host.state.borrow().log.len();

    let (result, events) = world.install("vendor-app", true);

    result.unwrap();
    assert_eq!(world.host.state.borrow().dpkg["vendor-app"], "1.0");
    assert!(world.log_since(from).is_empty(), "{:?}", world.log_since(from));
    assert!(stays_at(&events, "1.0"), "{:?}", events.0);
}

#[test]
fn a_record_written_before_steps_named_their_files_stands_for_the_release_it_holds() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    files_unnamed(&world, "vendor-app");
    let from = world.host.state.borrow().log.len();

    world.install("vendor-app", true).0.unwrap();

    assert!(world.log_since(from).is_empty(), "{:?}", world.log_since(from));
}

#[test]
fn an_update_whose_vendor_is_down_keeps_a_file_the_folder_now_names_otherwise() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    world.write_app(
        "vendor-app",
        &deb_app().replace("vendor-app-@VERSION@.deb", "vendor-app_@VERSION@_amd64.deb"),
    );
    world.feed_down("vendor-app");
    let from = world.host.state.borrow().log.len();

    let (result, events) = world.install("vendor-app", true);

    result.unwrap();
    assert_eq!(world.host.state.borrow().dpkg["vendor-app"], "1.0");
    assert!(world.log_since(from).is_empty(), "{:?}", world.log_since(from));
    assert!(stays_at(&events, "1.0"), "{:?}", events.0);
}

#[test]
fn a_download_no_journal_records_fails_its_app_naming_its_vendor_when_the_vendor_is_down() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    let grown = format!(
        "{}\n[[action]]\nname = \"Download its plugin\"\nkind = \"download\"\nto = \"~/.vendor/plugin\"\n\
         unpack = \"file\"\namd64 = {{ file = \"plugin-@VERSION@\" }}\n",
        deb_app()
    );
    world.write_app("vendor-app", &grown);
    world.feed_down("vendor-app");
    let installed = world.host.snapshot();

    let (result, _) = world.install("vendor-app", true);

    let message = format!("{:?}", result.unwrap_err());
    assert!(message.contains("NotRecorded"), "{message}");
    assert_eq!(world.host.snapshot(), installed);
}

#[test]
fn configure_holds_a_release_recorded_before_steps_named_their_files() {
    let world = World::new(&[("vendor-app", &configured_deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    files_unnamed(&world, "vendor-app");
    world.feed_down("vendor-app");
    let theme = world.host_home().join(".config/kubaos/vendor-app/theme");
    fs::remove_file(&theme).unwrap();

    with_engine(&world, &mut Events::default(), |e| e.configure("vendor-app")).unwrap();

    assert_eq!(fs::read_to_string(theme).unwrap(), "dark\n");
}

#[test]
fn taking_in_an_app_the_machine_lacks_asks_no_vendor() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");

    let taken = with_engine(&world, &mut Events::default(), |e| e.adopt("vendor-app", false, None)).unwrap();

    assert!(taken.is_none());
    assert!(world.host.state.borrow().feeds_asked.is_empty());
}

#[test]
fn taking_in_an_app_with_nothing_for_this_architecture_asks_no_vendor() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.host.state.borrow_mut().arm64 = true;
    world
        .host
        .state
        .borrow_mut()
        .dpkg
        .insert("vendor-app".to_owned(), "1.0".to_owned());

    let taken = with_engine(&world, &mut Events::default(), |e| e.adopt("vendor-app", false, None)).unwrap();

    assert!(taken.is_none());
    assert!(world.host.state.borrow().feeds_asked.is_empty());
}

#[test]
fn an_app_whose_vendor_is_down_is_left_for_a_later_run_to_take_in_with_a_warning() {
    let runtime = app(&format!(
        "{}\n[[action]]\nname = \"Download the runtime\"\nkind = \"download\"\n\
         to = \"~/.vendor/versions/@VERSION@/tool\"\nunpack = \"file\"\namd64 = {{ file = \"tool-@VERSION@\" }}\n",
        release_table("vendor/runtime")
    ));
    let world = World::new(&[("runtime", &runtime), ("vendor-app", &deb_app())]);
    world.serve("runtime", "1.1", "tool-@VERSION@", "one");
    world.install("runtime", true).0.unwrap();
    // Installed before KubaOS kept journals.
    Journal::forget(&world.user_journals, "runtime").unwrap();
    world.feed_down("runtime");
    let mut events = Events::default();

    let taken = with_engine(&world, &mut events, |e| {
        Ok((e.adopt("runtime", true, None)?, e.adopt("vendor-app", false, None)?))
    })
    .unwrap();

    assert_eq!(taken, (None, None));
    assert!(
        events.0.iter().any(
            |e| matches!(e, UpdateEvent::Warning { text } if text.starts_with("Test wasn't taken in, as it can't be told"))
        ),
        "{:?}",
        events.0
    );
}

#[test]
fn a_fresh_install_whose_root_side_cant_find_the_release_changes_nothing() {
    let actions = format!(
        "{}\n[[action]]\nname = \"Write its settings\"\nkind = \"file\"\nto = \"~/.config/vendor-app/settings\"\n\
         text = \"x\\n\"\n\n[[action]]\nname = \"Install the app\"\nkind = \"deb\"\npackage = \"vendor-app\"\n\
         amd64 = {{ file = \"vendor-app-@VERSION@.deb\" }}\n",
        release_table("vendor/app")
    );
    let world = World::new(&[("vendor-app", &app(&actions))]);
    serve_deb(&world, "1.0");
    // The user's side is answered, and every request after it finds GitHub's rate limit.
    world.host.state.borrow_mut().feeds_answer = Some(1);
    let before = world.host.snapshot();

    let (result, events) = world.install("vendor-app", true);

    assert!(result.is_err(), "the install went through");
    assert!(events.steps().is_empty(), "{:?}", events.0);
    assert_eq!(world.host.snapshot(), before);
    assert_eq!(world.host.state.borrow().feeds_asked.len(), 2);
}

#[test]
fn an_update_that_finds_nothing_new_asks_the_vendor_once_and_a_new_release_once_a_side() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    let asked = || world.host.state.borrow().feeds_asked.len();
    let before = asked();

    world.install("vendor-app", true).0.unwrap();
    let unchanged = asked() - before;
    serve_deb(&world, "2.0");
    world.install("vendor-app", true).0.unwrap();
    let moved = asked() - before - unchanged;

    assert_eq!((unchanged, moved), (1, 2));
}
