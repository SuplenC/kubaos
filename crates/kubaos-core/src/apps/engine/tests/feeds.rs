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
fn an_app_there_whose_vendor_is_down_is_untold_and_one_not_there_asks_nothing() {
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
        let runtime = e.adopt("runtime", true, None);
        Ok((runtime, e.adopt("vendor-app", false, None)?))
    })
    .unwrap();

    assert!(matches!(taken.0, Err(EngineError::Unreachable { .. })), "{:?}", taken.0);
    assert_eq!(taken.1, None);
    assert!(world.journals("runtime").0.is_none());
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

/// An app of a GitHub release whose root step needs none of it, an `apt` package, beside the
/// user's download of it, as Logseq's and Zen's are; the download first with `download_first`.
fn apt_beside_download(download_first: bool) -> String {
    let apt = "[[action]]\nname = \"Install zstd\"\nkind = \"apt\"\npackages = [\"zstd\"]\n";
    let download = "[[action]]\nname = \"Download the tool\"\nkind = \"download\"\nto = \"~/.local/opt/tool/tool\"\n\
                    unpack = \"file\"\namd64 = { file = \"tool-@VERSION@\" }\n";
    let (first, second) = if download_first {
        (download, apt)
    } else {
        (apt, download)
    };
    app(&format!("{}\n{first}\n{second}", release_table("vendor/tool-app")))
}

/// An app of one root `apt` step, which starts root in a run.
fn plain() -> String {
    app("[[action]]\nname = \"Install the editor\"\nkind = \"apt\"\npackages = [\"editor\"]\n")
}

#[test]
fn root_never_asks_for_a_release_its_own_steps_dont_take() {
    let world = World::new(&[("plain", &plain()), ("tool-app", &apt_beside_download(false))]);
    world.serve("tool-app", "1.0", "tool-@VERSION@", "one");
    world.install("tool-app", true).0.unwrap();
    assert_eq!(
        world.host.state.borrow().feeds_asked.len(),
        1,
        "a fresh install asks once"
    );
    world.feed_down("tool-app");
    let mut events = Events::default();

    with_engine(&world, &mut events, |e| {
        e.install("plain", None)?;
        e.install("tool-app", None)
    })
    .unwrap();

    assert!(stays_at(&events, "1.0"), "{:?}", events.0);
    let tool = world.host_home().join(".local/opt/tool/tool");
    assert_eq!(fs::read_to_string(tool).unwrap(), "one");
}

#[test]
fn a_new_release_reaches_the_users_side_though_root_started_earlier_could_ask_no_vendor() {
    let world = World::new(&[("plain", &plain()), ("tool-app", &apt_beside_download(true))]);
    world.serve("tool-app", "1.0", "tool-@VERSION@", "one");
    world.install("tool-app", true).0.unwrap();
    world.serve("tool-app", "2.0", "tool-@VERSION@", "two");
    // The user's side is answered, and every request after it finds GitHub's rate limit.
    let asked = world.host.state.borrow().feeds_asked.len();
    world.host.state.borrow_mut().feeds_answer = Some(asked + 1);

    with_engine(&world, &mut Events::default(), |e| {
        e.install("plain", None)?;
        e.install("tool-app", None)
    })
    .unwrap();

    let tool = world.host_home().join(".local/opt/tool/tool");
    assert_eq!(fs::read_to_string(tool).unwrap(), "two");
    assert_eq!(world.host.state.borrow().feeds_asked.len(), asked + 1);
}

/// `world`'s app `id`, installed, taken in again as if it was there before KubaOS kept journals,
/// owned, with its vendor answering: root's half waits for the next run that starts root.
fn taken_in(world: &World, id: &str) {
    Journal::forget(&world.user_journals, id).unwrap();
    Journal::forget(&world.root_journals, id).unwrap();
    let taken = with_engine(world, &mut Events::default(), |e| e.adopt(id, true, None)).unwrap();
    assert!(taken.is_some(), "not taken in");
    assert!(world.journals(id).0.unwrap().root_adoption.is_some());
}

/// Whether `events` hold a warning that starts with `text`.
fn warned(events: &Events, text: &str) -> bool {
    events
        .0
        .iter()
        .any(|e| matches!(e, UpdateEvent::Warning { text: said } if said.starts_with(text)))
}

/// An app of one root download of its release, as argocd's and kind's are.
fn root_download() -> String {
    app(&format!(
        "{}\n[[action]]\nname = \"Download the tool\"\nkind = \"download\"\nto = \"/usr/local/bin/tool\"\n\
         unpack = \"file\"\namd64 = {{ file = \"tool-@VERSION@\" }}\n",
        release_table("vendor/tool-app")
    ))
}

/// The vendor app of [`deb_app`] with the user's download of the same release beside its root
/// `.deb`, as T3 Code's service setup has.
fn deb_beside_download() -> String {
    format!(
        "{}\n[[action]]\nname = \"Download the runtime\"\nkind = \"download\"\nto = \"~/.local/opt/vendor/runtime\"\n\
         unpack = \"file\"\namd64 = {{ file = \"runtime-@VERSION@\" }}\n",
        deb_app()
    )
}

#[test]
fn an_app_taken_in_whose_root_half_needs_its_vendor_isnt_removed_while_the_vendor_is_down() {
    let world = World::new(&[("tool-app", &root_download())]);
    world.serve("tool-app", "1.0", "tool-@VERSION@", "one");
    world.install("tool-app", true).0.unwrap();
    taken_in(&world, "tool-app");
    world.feed_down("tool-app");
    let before = (world.host.snapshot(), world.journals("tool-app"));

    let (result, _) = world.remove("tool-app");

    let Err(e @ EngineError::Unreachable { .. }) = result else {
        panic!("not refused: {result:?}");
    };
    assert!(
        e.to_string()
            .ends_with("so KubaOS can't tell what it installed; try again when it answers"),
        "{e}"
    );
    assert_eq!((world.host.snapshot(), world.journals("tool-app")), before);
    world.serve("tool-app", "1.0", "tool-@VERSION@", "one");
    world.remove("tool-app").0.unwrap();
    assert!(!world.system_path("/usr/local/bin/tool").exists());
}

#[test]
fn an_app_whose_vendor_is_down_isnt_taken_in_and_is_taken_in_whole_once_it_answers() {
    let world = World::new(&[("tool-app", &apt_beside_download(false))]);
    world.serve("tool-app", "1.0", "tool-@VERSION@", "one");
    world.install("tool-app", true).0.unwrap();
    Journal::forget(&world.user_journals, "tool-app").unwrap();
    Journal::forget(&world.root_journals, "tool-app").unwrap();
    world.feed_down("tool-app");
    let mut events = Events::default();

    let taken = with_engine(&world, &mut events, |e| e.adopt("tool-app", true, None));

    assert!(matches!(taken, Err(EngineError::Unreachable { .. })), "{taken:?}");
    assert_eq!(world.journals("tool-app"), (None, None));
    world.serve("tool-app", "1.0", "tool-@VERSION@", "one");
    taken_in(&world, "tool-app");
    world.remove("tool-app").0.unwrap();
    assert!(!world.host_home().join(".local/opt/tool/tool").exists());
}

#[test]
fn an_app_taken_in_whose_root_half_needs_its_vendor_is_left_as_it_is_by_an_update_while_it_is_down() {
    let world = World::new(&[("vendor-app", &deb_beside_download())]);
    serve_deb(&world, "1.0");
    world.serve("vendor-app", "1.0", "runtime-@VERSION@", "rt");
    world.install("vendor-app", true).0.unwrap();
    taken_in(&world, "vendor-app");
    world.feed_down("vendor-app");
    let before = (world.host.snapshot(), world.journals("vendor-app"));

    let (result, events) = world.install("vendor-app", true);

    result.unwrap();
    assert!(
        warned(&events, "Test is left as it is: its vendor can't be reached"),
        "{:?}",
        events.0
    );
    assert_eq!((world.host.snapshot(), world.journals("vendor-app")), before);
    serve_deb(&world, "1.0");
    world.serve("vendor-app", "1.0", "runtime-@VERSION@", "rt");
    world.install("vendor-app", true).0.unwrap();
    assert!(world.journals("vendor-app").0.unwrap().root_adoption.is_none());
}

#[test]
fn an_installed_app_that_gains_its_first_download_while_its_vendor_is_down_fails() {
    let world = World::new(&[("tool-app", &plain())]);
    world.install("tool-app", true).0.unwrap();
    world.write_app("tool-app", &apt_beside_download(false));
    let installed = world.host.snapshot();

    let (result, _) = world.install("tool-app", true);

    assert!(matches!(result, Err(EngineError::Release(_))), "{result:?}");
    assert_eq!(world.host.snapshot(), installed);
}

/// The vendor app of [`deb_app`] in two setups: alone, or with its user service lingering.
fn deb_app_in_setups() -> String {
    format!(
        "{}\n[setup.plain]\nname = \"Plain\"\nsummary = \"The app alone\"\n\n\
         [setup.service]\nname = \"Service\"\nsummary = \"With a service\"\n\n\
         [[setup.service.action]]\nname = \"Keep its service running\"\nkind = \"linger\"\n",
        deb_app()
    )
}

#[test]
fn a_setup_switch_of_an_app_taken_in_whose_vendor_is_down_leaves_it_as_it_is_without_root() {
    let world = World::new(&[("vendor-app", &deb_app_in_setups())]);
    serve_deb(&world, "1.0");
    world
        .run(&mut world.root(), &mut Events::default(), true, |e| {
            e.install("vendor-app", Some("plain"))
        })
        .unwrap();
    Journal::forget(&world.user_journals, "vendor-app").unwrap();
    Journal::forget(&world.root_journals, "vendor-app").unwrap();
    let taken = with_engine(&world, &mut Events::default(), |e| {
        e.adopt("vendor-app", true, Some("plain"))
    });
    assert!(taken.unwrap().is_some(), "not taken in");
    world.feed_down("vendor-app");
    let before = (world.host.snapshot(), world.journals("vendor-app"));
    let mut root = world.root();
    let mut events = Events::default();

    world
        .run(&mut root, &mut events, true, |e| {
            e.install("vendor-app", Some("service"))
        })
        .unwrap();

    assert!(!root.started, "root was asked for");
    assert!(warned(&events, "Test is left as it is"), "{:?}", events.0);
    assert_eq!((world.host.snapshot(), world.journals("vendor-app")), before);
}

#[test]
fn root_finding_no_release_where_the_user_did_leaves_an_app_taken_in_as_it_is_or_refuses_its_removal() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    taken_in(&world, "vendor-app");
    let before = (world.host.snapshot(), world.journals("vendor-app"));
    // Each run's first request, the user's, is answered, and root's finds GitHub's rate limit.
    let limit = |world: &World| {
        let mut state = world.host.state.borrow_mut();
        state.feeds_answer = Some(state.feeds_asked.len() + 1);
    };

    limit(&world);
    let (updated, events) = world.install("vendor-app", true);
    limit(&world);
    let (removed, _) = world.remove("vendor-app");

    updated.unwrap();
    assert!(warned(&events, "Test is left as it is"), "{:?}", events.0);
    assert!(matches!(removed, Err(EngineError::Unreachable { .. })), "{removed:?}");
    assert_eq!((world.host.snapshot(), world.journals("vendor-app")), before);
}

#[test]
fn an_app_whose_root_half_root_recorded_is_removed_while_its_vendor_is_down() {
    let world = World::new(&[("vendor-app", &deb_app())]);
    serve_deb(&world, "1.0");
    world.install("vendor-app", true).0.unwrap();
    // Root recorded its half, and the user's journal wasn't written after: its mark stays.
    let mut user = world.journals("vendor-app").0.unwrap();
    user.root_adoption = Some(crate::apps::journal::Adoption::Owned);
    user.save(&world.user_journals).unwrap();
    world.feed_down("vendor-app");

    world.remove("vendor-app").0.unwrap();

    assert!(!world.host.state.borrow().dpkg.contains_key("vendor-app"));
}
