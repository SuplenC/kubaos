import QtQuick
import QtTest
import KubaOS.Components as K
import qs.services
import qs.settings
import qs.modules.powermenu
import qs.modules.overview
import "../../config/quickshell/modules/powermenu/facts.js" as Facts
import "../shots/fakes/Quickshell/Io/files.js" as Files

// The power menu driven as it is used, with keys and presses on its tiles and its blocker, over
// its desktop, as the frame holds them: the action held is the one that runs, once; nothing of the
// room is left on the desktop however the menu goes; and the black screen comes back on a fresh
// key or a press anywhere.
TestCase {
    id: suite

    name: "PowerMenu"
    when: windowShown
    width: Stills.screen.width
    height: Stills.screen.height
    visible: true

    // The apps that won't quit, matched to the stand-in desktop's two windows.
    readonly property var zedAndKitty: [
        {
            who: "Zed",
            why: "Changes to main.rs aren't saved.",
            pid: 4101
        },
        {
            who: "kitty",
            why: "Still running cargo build.",
            pid: 4102
        }
    ]
    readonly property real hold: K.Tokens.duration.hold
    // Long enough for any of the room's moves, the sign going out the longest.
    readonly property real moveEnds: K.Tokens.duration.scene * 8

    readonly property PowerMenu menu: frame.item?.menu ?? null
    readonly property PowerRoom room: frame.item?.room ?? null

    // As the frame holds them: a press where no card lies closes the menu, Esc too. Made once the
    // stand-in's wallpaper, a path only the shots resolve, is cleared: the desktop draws no picture.
    Loader {
        id: frame

        anchors.fill: parent
        active: false

        sourceComponent: Item {
            readonly property alias menu: menu
            readonly property alias room: room

            MouseArea {
                anchors.fill: parent
                onClicked: Panels.close()
            }

            PowerRoom {
                id: room

                anchors.fill: parent
                screen: Stills.screen
            }

            K.Desk {
                id: desk

                anchors.fill: parent

                FocusScope {
                    anchors.fill: parent
                    focus: true
                    Keys.onEscapePressed: Panels.close()

                    PowerMenu {
                        id: menu

                        desk: desk
                        room: room
                    }
                }
            }
        }
    }

    // The menu closes as Panels would close it.
    Connections {
        target: Panels

        function onClosesChanged(): void {
            suite.menu.shown = false;
        }
    }

    function find(item, test) {
        if (!item)
            return null;
        if (test(item))
            return item;
        for (const child of item.children) {
            const found = find(child, test);
            if (found)
                return found;
        }
        return null;
    }

    function tile(name) {
        return find(menu, it => it.committed !== undefined && it.name === name);
    }

    function quitAnyway() {
        return find(menu, it => it.held === true && it.text === "Quit anyway");
    }

    function calls(name) {
        return Session.calls.filter(each => each[0] === name);
    }

    // Opened as the frame opens it, the keyboard on it and its card in.
    function open() {
        menu.shown = true;
        tryCompare(menu, "progress", 1, K.Tokens.duration.scene * 2);
        tryVerify(() => room.playing === "" || room.n.push === 1, K.Tokens.duration.scene * 2);
    }

    // Held with `key` until the hold has run its length.
    function holdKey(key) {
        keyPress(key);
        tryVerify(() => menu.dark || menu.blocked || menu.waiting, hold * 3, "the hold ran to its end");
    }

    function initTestCase() {
        Wallpapers.current = "";
        frame.active = true;
    }

    function init() {
        Session.locked = false;
        Session.calls = [];
        Session.lockedFrom = null;
        Session.secure = false;
        Session.going = "";
        Inhibitors.blocking = [];
        Inhibitors.answers = true;
        Inhibitors.fails = false;
        Inhibitors.known = true;
        Inhibitors.next = null;
        Inhibitors.reading = false;
        // The pointer off the card, so no tile is pointed at as it opens.
        mouseMove(suite, 0, 0);
        open();
    }

    function cleanup() {
        // An action a test sent and left under way ends here, so the dark it keeps goes too.
        Session.going = "";
        Session.locked = false;
        menu.shown = false;
        tryVerify(() => !menu.active && !room.active, moveEnds);
        verify(!menu.active, "the menu gone");
        verify(!room.active, `the room gone, still playing "${room.playing}"`);
        compare(room.n.black, 0, "no black left over the desktop");
        compare(room.n.splash, 0, "no sign left over the desktop");
        compare(room.n.dark, 0, "no dusk left over the desktop");
    }

    // A shipped wallpaper with its depth (`<name>.depth/depth.toml`) brings its cut-out and its
    // plate to the room's desktop, as to the lock: a folder of sets of the test's own, whose
    // pictures are only named.
    function test_the_desktop_draws_a_shipped_wallpaper_s_plate() {
        const sets = Settings.wallpaperSets;
        Settings.wallpaperSets = "/sets";
        Files.texts["/sets/set/picture.depth/depth.toml"] = 'format = 1\nmethod = "sky"\n';
        Wallpapers.current = "/sets/set/picture.jpg";
        const desk = find(room, it => it.givenTint !== undefined && it.pushedIn !== undefined);
        tryCompare(desk, "plate", "file:///sets/set/picture.depth/plate.png");
        compare(desk.cutout, "file:///sets/set/picture.depth/cutout.png");
        Wallpapers.current = "";
        delete Files.texts["/sets/set/picture.depth/depth.toml"];
        Settings.wallpaperSets = sets;
        compare(desk.plate, "");
    }

    function test_the_tile_held_runs_not_the_one_looked_at() {
        keyClick(Qt.Key_Left);
        compare(menu.current, 4, "the keyboard on Shut down");
        tryCompare(room, "playing", "look");

        holdKey(Qt.Key_R);
        keyRelease(Qt.Key_R);

        tryVerify(() => Session.calls.length > 0, moveEnds);
        compare(Session.calls, [["reboot", false]]);
        wait(K.Tokens.duration.long);
        compare(Session.calls.length, 1, "once");
    }

    function test_the_pointer_holding_a_tile_runs_that_tile() {
        keyClick(Qt.Key_Right);
        const restart = tile("Restart");
        mouseMove(restart, restart.width / 2, restart.height / 2);
        mousePress(restart, restart.width / 2, restart.height / 2);
        tryVerify(() => menu.dark, hold * 3);
        mouseRelease(restart, restart.width / 2, restart.height / 2);

        tryVerify(() => Session.calls.length > 0, moveEnds);
        compare(Session.calls, [["reboot", false]]);
    }

    function test_the_key_that_finished_the_hold_still_down_leaves_the_action_on() {
        holdKey(Qt.Key_D);
        verify(menu.dark);

        // Still held: what a key repeats as, never released between.
        keyPress(Qt.Key_D);
        keyPress(Qt.Key_D);
        verify(menu.shown, "the repeat brings nothing back");
        keyRelease(Qt.Key_D);

        tryVerify(() => Session.calls.length > 0, moveEnds);
        compare(Session.calls, [["poweroff", false]]);
    }

    function test_a_fresh_key_in_the_dark_brings_the_desktop_back() {
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        const closes = Panels.closes;

        keyClick(Qt.Key_A);

        compare(Panels.closes, closes + 1);
        verify(!menu.shown);
        wait(moveEnds / 2);
        compare(Session.calls, [], "nothing ran");
    }

    function test_a_press_where_the_card_lay_in_the_dark_brings_the_desktop_back() {
        keyClick(Qt.Key_S);
        tryVerify(() => calls("suspend").length === 1, moveEnds);
        verify(menu.dark);
        const closes = Panels.closes;

        mouseClick(menu, menu.width / 2, menu.height / 2);

        compare(Panels.closes, closes + 1, "the press reached the frame");
        verify(!menu.shown);
    }

    function test_a_modifier_pressed_mid_hold_still_lets_it_go() {
        keyPress(Qt.Key_D);
        wait(hold / 3);
        // Ctrl changes the key's text, not the key.
        keyPress(Qt.Key_Control, Qt.ControlModifier);
        keyRelease(Qt.Key_D, Qt.ControlModifier);
        keyRelease(Qt.Key_Control);

        compare(menu.keyHeld, -1, "the release was the held key's");
        wait(hold);
        verify(!menu.dark, "let go early, it acts not at all");
        compare(Session.calls, []);
    }

    function test_esc_mid_hold_leaves_nothing_of_the_room() {
        keyClick(Qt.Key_Left);
        holdKeyPart(Qt.Key_D);

        keyClick(Qt.Key_Escape);
        verify(!menu.shown);
        keyRelease(Qt.Key_D);

        // cleanup() finds the room gone and nothing of it left.
        wait(hold);
        compare(Session.calls, []);
    }

    function test_a_hold_ending_as_the_menu_fades_does_nothing() {
        const shut = tile("Shut down");
        mouseMove(shut, shut.width / 2, shut.height / 2);
        mousePress(shut, shut.width / 2, shut.height / 2);
        wait(hold * 3 / 4);

        menu.shown = false;
        wait(hold);
        mouseRelease(shut, shut.width / 2, shut.height / 2);

        verify(!menu.dark, "nothing went dark");
        wait(moveEnds / 2);
        compare(Session.calls, []);
    }

    function test_letting_restart_go_early_cycles_its_lights_at_once() {
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Right);
        compare(menu.current, 3);
        // Its look's first cycle played out, the lights resting between two.
        tryVerify(() => room.playing === "look" && room.n.bar > 0.99 && room.n.dark < 0.01, K.Tokens.duration.scene * 6);

        keyPress(Qt.Key_R);
        wait(hold / 3);
        keyRelease(Qt.Key_R);
        const left = room.n.dark;

        // A cycle dims the glass and darkens the room; the hold's dusk alone only lifts.
        tryVerify(() => room.n.bar < 1 && room.n.dark > left, K.Tokens.duration.medium * 2, "a cycle starts at once");
    }

    function test_lock_from_another_tile_plays_its_look_a_long_first() {
        keyClick(Qt.Key_Left);
        tryCompare(room, "playing", "look");

        keyClick(Qt.Key_L);

        wait(K.Tokens.duration.long / 2);
        compare(Session.calls, [], "the look plays first");
        tryVerify(() => calls("lockFrom").length === 1, K.Tokens.duration.long * 2);
        compare(Session.lockedFrom.look.windows, 0, "the lock takes the look's windows hidden");
        verify(Session.locked);
        verify(!menu.shown);
        verify(room.active, "the room stands at the look until the lock covers the screen");
        compare(room.playing, "", "and plays no closing");
        Session.secure = true;
        verify(!room.active, "covered, the room stands down under the lock");
    }

    // Suspend, then hypridle's lock before the machine sleeps: the black stays whole until the
    // lock covers the screen, and then leaves nothing over the desktop.
    function test_locked_from_the_dark_the_black_stands_until_the_lock_covers() {
        keyClick(Qt.Key_S);
        tryVerify(() => calls("suspend").length === 1, moveEnds);
        compare(room.n.black, 1);

        Session.lock();
        verify(!menu.shown);
        wait(K.Tokens.duration.short);

        compare(room.n.black, 1, "the black stands while the lock isn't up yet");
        verify(room.playing !== "revealing", "and doesn't lift");
        Session.secure = true;
        verify(!room.active);
        compare(room.n.black, 0);
        compare(room.n.splash, 0);
    }

    // Locked by its key or by idle with the menu on a look: the room stands at it, playing no
    // closing, until the lock covers the screen.
    function test_locked_over_a_look_the_room_stands_until_the_lock_covers() {
        keyClick(Qt.Key_Right);
        tryCompare(room, "playing", "look");

        Session.lock();
        verify(!menu.shown);
        wait(K.Tokens.duration.short);

        verify(room.active, "the room stands while the lock isn't up yet");
        verify(room.playing !== "closing", "and plays no closing");
        Session.secure = true;
        verify(!room.active);
    }

    function test_refused_the_desktop_comes_back() {
        holdKey(Qt.Key_R);
        keyRelease(Qt.Key_R);
        tryVerify(() => calls("reboot").length === 1, moveEnds);

        Session.refuse();

        verify(!menu.shown);
        tryVerify(() => !room.active, moveEnds, `the room gone, still playing "${room.playing}"`);
        compare(room.n.black, 0);
    }

    // Closed in the dark of a shut down that never went, past its limit: the desktop comes back.
    function test_a_shut_down_that_hangs_gives_the_desktop_back() {
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        tryVerify(() => Session.calls.length > 0, moveEnds);
        menu.shown = false;
        wait(moveEnds / 4);
        compare(room.n.black, 1);

        Session.going = "";

        tryVerify(() => !room.active, moveEnds, `the room gone, still playing "${room.playing}"`);
        compare(room.n.black, 0);
    }

    // A shut down that hangs past its limit with the menu left open: the menu closes and the
    // desktop comes back.
    function test_a_shut_down_that_hangs_with_the_menu_open_gives_the_desktop_back() {
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        tryVerify(() => Session.calls.length > 0, moveEnds);
        verify(menu.shown && menu.dark);

        Session.going = "";

        verify(!menu.shown, "the menu closed");
        tryVerify(() => !room.active, moveEnds, `the room gone, still playing "${room.playing}"`);
        compare(room.n.black, 0);
        compare(Session.calls, [["poweroff", false]]);
    }

    // Opened again while its room still plays its closing, with a shut down under way elsewhere:
    // the room wasn't dark, so the menu opens over the desktop as it is, and Esc closes it.
    function test_reopened_over_a_closing_room_while_under_way_takes_no_dark() {
        menu.shown = false;
        tryVerify(() => !room.active, moveEnds);
        Session.going = "poweroff";
        open();
        menu.shown = false;
        verify(room.active && room.n.black === 0, "the room plays its closing");

        menu.shown = true;
        verify(!menu.dark, "a closing room isn't the dark");
        tryCompare(menu, "progress", 1, K.Tokens.duration.scene * 2);
        keyClick(Qt.Key_Escape);
        verify(!menu.shown, "Esc closes it");
    }

    // The Overview opened over the menu: the room goes at once, so the Overview's flight in shows.
    function test_the_overview_opened_over_the_menu_finds_the_room_gone() {
        // The menu open as the frame opens it, which is what the Overview closes.
        Panels.current = "powermenu";
        Overview.show();
        Panels.current = "";

        verify(!menu.shown);
        verify(!room.active, `the room stood down, still playing "${room.playing}"`);
        tryCompare(Overview, "open", true);
        Overview.hide("", "", null);
        tryVerify(() => !Overview.drawn, moveEnds);
    }

    // Show from the blocker with the Overview open under the menu: the Overview closes onto the
    // window, and focuses it once it has given the keyboard back.
    function test_show_over_the_overview_closes_the_overview_onto_the_window() {
        menu.shown = false;
        tryVerify(() => !room.active, moveEnds);
        Hypr.asked = [];
        Overview.show();
        tryCompare(Overview, "open", true);
        open();

        menu.show("a1b2");

        verify(!menu.shown);
        verify(!Overview.open, "the Overview closes");
        tryVerify(() => Hypr.asked.some(each => each.includes("focus_window") && each.includes("a1b2")), moveEnds, "and focuses the window");
        tryVerify(() => !Overview.drawn, moveEnds);
    }

    // Opened on another screen while a shut down is under way, then refused: the tiles take a
    // hold again.
    function test_opened_elsewhere_while_under_way_then_refused_the_tiles_come_back() {
        menu.shown = false;
        tryVerify(() => !room.active, moveEnds);
        Session.going = "poweroff";
        open();
        verify(menu.busy);
        verify(!menu.dark, "this screen's room wasn't dark");

        Session.refuse();
        verify(!menu.busy);
        holdKey(Qt.Key_R);
        keyRelease(Qt.Key_R);

        tryVerify(() => calls("reboot").length === 1, moveEnds);
    }

    function test_apps_that_wont_quit_ask_first_and_quit_anyway_runs_the_held_action_once() {
        Inhibitors.blocking = suite.zedAndKitty;
        keyClick(Qt.Key_Left);
        holdKey(Qt.Key_R);
        keyRelease(Qt.Key_R);
        verify(menu.blocked);
        compare(Inhibitors.reads > 0, true);

        // As the blocker rises, before it has the keyboard: the arrows move nothing.
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Tab);
        compare(menu.current, 3, "still on Restart");
        verify(menu.blocked);

        const quit = quitAnyway();
        tryVerify(() => card().blocker.first.activeFocus, K.Tokens.duration.medium * 3);
        quit.forceActiveFocus();
        keyPress(Qt.Key_Return);
        tryVerify(() => menu.dark, hold * 3, "Quit anyway held to its end");
        keyRelease(Qt.Key_Return);
        verify(!quit.activeFocus, "the keyboard left the hidden button");

        tryVerify(() => Session.calls.length > 0, moveEnds);
        compare(Session.calls, [["reboot", true]]);
        wait(hold * 2);
        compare(Session.calls.length, 1, "once");
    }

    function test_esc_as_the_blocker_rises_goes_back_to_the_tiles() {
        Inhibitors.blocking = suite.zedAndKitty;
        keyClick(Qt.Key_Left);
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        verify(menu.blocked);

        keyClick(Qt.Key_Escape);

        verify(menu.shown, "the menu stays");
        verify(!menu.blocked);
        compare(room.playing, "look", "the look plays again");
        tryVerify(() => Math.abs(room.n.dark - K.Tokens.opacity.power_dusk) < 0.01, K.Tokens.duration.slow * 2, "back at the look's dusk");
    }

    function test_esc_from_the_blocker_goes_back_to_the_tiles() {
        Inhibitors.blocking = suite.zedAndKitty;
        holdKey(Qt.Key_O);
        keyRelease(Qt.Key_O);
        tryVerify(() => card().blocker.first.activeFocus, K.Tokens.duration.medium * 3);

        keyClick(Qt.Key_Escape);

        verify(menu.shown);
        verify(!menu.blocked);
        compare(menu.chosen, -1);
    }

    function test_a_hold_ending_while_the_apps_are_read_waits_for_them() {
        Inhibitors.answers = false;
        holdKey(Qt.Key_D);
        const dusk = room.n.dark;
        keyRelease(Qt.Key_D);
        verify(menu.waiting, "it waits for the answer");
        verify(!menu.dark);
        wait(K.Tokens.duration.slow);
        verify(room.playing !== "look", "the hold's end isn't taken for letting go");
        verify(room.n.dark >= dusk - 0.01, "the room stays at the hold's dark while it waits");

        Inhibitors.next = suite.zedAndKitty;
        Inhibitors.answer();

        verify(menu.blocked, "they were holding it");
        compare(Session.calls, []);
    }

    function test_apps_quitting_while_the_blocker_asks_let_the_action_on() {
        Inhibitors.blocking = suite.zedAndKitty;
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        verify(menu.blocked);

        Inhibitors.next = [];
        Inhibitors.refresh();

        verify(!menu.blocked, "none left, back to the tiles");
        compare(Session.calls, []);
    }

    function test_closed_from_the_blocker_with_the_pointer_still_down_leaves_nothing() {
        Inhibitors.blocking = suite.zedAndKitty;
        const shut = tile("Shut down");
        mouseMove(shut, shut.width / 2, shut.height / 2);
        mousePress(shut, shut.width / 2, shut.height / 2);
        tryVerify(() => menu.blocked, hold * 3);

        // Closed as Super Escape closes it, the button still down on the tile.
        menu.shown = false;

        tryVerify(() => !room.active, moveEnds, `the room stood down, still playing "${room.playing}"`);
        mouseRelease(shut, shut.width / 2, shut.height / 2);
        compare(Session.calls, []);
    }

    function test_the_pointer_onto_another_tile_as_the_card_fades_leaves_nothing() {
        const restart = tile("Restart");

        // Closed as another panel takes over, the card still fading under the pointer.
        menu.shown = false;
        mouseMove(restart, restart.width / 2, restart.height / 2);

        tryVerify(() => !room.active, moveEnds, `the room stood down, still playing "${room.playing}"`);
        compare(menu.looked, -1, "nothing was looked at");
    }

    function test_locks_that_cant_be_read_are_read_again_and_log_out_goes_on_once_they_are() {
        Inhibitors.fails = true;
        Inhibitors.answers = false;
        keyPress(Qt.Key_O);
        tryVerify(() => menu.waiting, hold * 3, "the hold's end waits on the read");
        Inhibitors.answer();
        verify(menu.waiting, "failed, they are read once more");
        verify(Inhibitors.reading);

        Inhibitors.fails = false;
        Inhibitors.answer();
        keyRelease(Qt.Key_O);

        tryVerify(() => calls("logout").length === 1, moveEnds);
    }

    function test_locks_that_cant_be_read_twice_leave_log_out_on_the_tiles() {
        Inhibitors.fails = true;
        Inhibitors.blocking = suite.zedAndKitty;
        keyPress(Qt.Key_O);
        tryVerify(() => menu.unchecked, hold * 3, "the hold ran to its end");
        const reads = Inhibitors.reads;
        wait(hold * 3 / 2);
        compare(Inhibitors.reads, reads, "held on, the tile takes no second hold");
        keyRelease(Qt.Key_O);

        verify(!menu.dark, "nothing goes dark");
        verify(!menu.blocked, "no apps are named that weren't read");
        compare(menu.said, Facts.unchecked());
        wait(moveEnds / 2);
        compare(Session.calls, [], "Log out didn't run");

        keyClick(Qt.Key_Left);
        verify(menu.said !== Facts.unchecked(), "moving on, the line is the tile's again");
    }

    function test_a_read_that_fails_under_the_blocker_keeps_it() {
        Inhibitors.blocking = suite.zedAndKitty;
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        verify(menu.blocked);

        Inhibitors.fails = true;
        Inhibitors.refresh();

        verify(menu.blocked, "a failed read is no app quitting");
        compare(menu.blocking.length, 2, "the last list stays");
        compare(Session.calls, []);
    }

    function pressTile(name) {
        const it = tile(name);
        mouseMove(it, it.width / 2, it.height / 2);
        mousePress(it, it.width / 2, it.height / 2);
    }

    function releaseTile(name) {
        const it = tile(name);
        mouseRelease(it, it.width / 2, it.height / 2);
    }

    function test_a_tile_pressed_during_the_wait_takes_no_hold_and_the_one_held_runs() {
        Inhibitors.answers = false;
        pressTile("Shut down");
        tryVerify(() => menu.waiting, hold * 3, "Shut down held to its end, waiting on the read");
        releaseTile("Shut down");
        pressTile("Restart");
        wait(hold / 2);
        compare(menu.holding, -1, "no hold while it waits");

        Inhibitors.answer();

        compare(menu.current, 4, "still on Shut down");
        compare(menu.holding, -1, "Restart took no hold as the wait ended");
        tryVerify(() => Session.calls.length > 0, moveEnds);
        releaseTile("Restart");
        wait(hold * 2);
        compare(Session.calls, [["poweroff", false]], "the one held to its end, once");
    }

    function test_a_failed_read_then_one_that_finds_apps_asks_first() {
        Inhibitors.fails = true;
        Inhibitors.answers = false;
        keyPress(Qt.Key_D);
        tryVerify(() => menu.waiting, hold * 3);
        Inhibitors.answer();
        verify(menu.waiting, "read once more");

        Inhibitors.fails = false;
        Inhibitors.next = suite.zedAndKitty;
        Inhibitors.answer();
        keyRelease(Qt.Key_D);

        verify(menu.blocked, "the apps it found ask first");
        compare(menu.chosen, 4);
        compare(Session.calls, []);
    }

    function test_esc_during_the_second_read_then_its_late_answer_does_nothing() {
        Inhibitors.fails = true;
        Inhibitors.answers = false;
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        Inhibitors.answer();
        verify(menu.waiting && Inhibitors.reading, "read once more");

        keyClick(Qt.Key_Escape);
        verify(!menu.shown);
        Inhibitors.fails = false;
        Inhibitors.answer();

        wait(moveEnds / 2);
        compare(Session.calls, []);
    }

    function test_esc_while_waiting_then_a_late_answer_does_nothing() {
        Inhibitors.answers = false;
        holdKey(Qt.Key_R);
        keyRelease(Qt.Key_R);
        verify(menu.waiting);

        keyClick(Qt.Key_Escape);
        Inhibitors.answer();

        wait(moveEnds / 2);
        compare(Session.calls, []);
    }

    function test_another_panel_taking_over_while_waiting_runs_nothing() {
        Inhibitors.answers = false;
        holdKey(Qt.Key_O);
        keyRelease(Qt.Key_O);
        verify(menu.waiting);

        // The frame shows another panel: the menu is closed under it.
        menu.shown = false;
        Inhibitors.answer();

        wait(moveEnds / 2);
        compare(Session.calls, []);
    }

    function test_quit_anyway_after_a_failed_reread_shuts_down_past_the_locks() {
        Inhibitors.blocking = suite.zedAndKitty;
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        verify(menu.blocked);
        Inhibitors.fails = true;
        Inhibitors.refresh();
        verify(menu.blocked);

        const quit = quitAnyway();
        tryVerify(() => card().blocker.first.activeFocus, K.Tokens.duration.medium * 3);
        quit.forceActiveFocus();
        keyPress(Qt.Key_Return);
        tryVerify(() => menu.dark, hold * 3);
        keyRelease(Qt.Key_Return);

        tryVerify(() => Session.calls.length > 0, moveEnds);
        compare(Session.calls, [["poweroff", true]]);
    }

    function test_quit_anyway_for_log_out_logs_out() {
        Inhibitors.blocking = suite.zedAndKitty;
        holdKey(Qt.Key_O);
        keyRelease(Qt.Key_O);
        verify(menu.blocked);

        const quit = quitAnyway();
        tryVerify(() => card().blocker.first.activeFocus, K.Tokens.duration.medium * 3);
        quit.forceActiveFocus();
        keyPress(Qt.Key_Return);
        tryVerify(() => menu.dark, hold * 3);
        keyRelease(Qt.Key_Return);

        tryVerify(() => Session.calls.length > 0, moveEnds);
        compare(Session.calls, [["logout", false]]);
    }

    function test_a_reread_under_the_blocker_with_other_apps_names_them() {
        Inhibitors.blocking = suite.zedAndKitty;
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        verify(menu.blocked);

        Inhibitors.next = [suite.zedAndKitty[1]];
        Inhibitors.refresh();

        verify(menu.blocked);
        compare(menu.blockers.map(each => each.who), ["kitty"]);
        compare(menu.said, Facts.waitingOn(1));
    }

    function test_a_tile_held_again_by_key_after_a_release_runs() {
        Inhibitors.fails = true;
        keyPress(Qt.Key_O);
        tryVerify(() => menu.unchecked, hold * 3);
        keyRelease(Qt.Key_O);

        Inhibitors.fails = false;
        holdKey(Qt.Key_O);
        keyRelease(Qt.Key_O);

        tryVerify(() => calls("logout").length === 1, moveEnds);
    }

    function test_a_tile_held_again_by_pointer_after_a_release_runs() {
        Inhibitors.fails = true;
        pressTile("Log out");
        tryVerify(() => menu.unchecked, hold * 3);
        releaseTile("Log out");

        Inhibitors.fails = false;
        pressTile("Log out");
        tryVerify(() => menu.dark, hold * 3);
        releaseTile("Log out");

        tryVerify(() => calls("logout").length === 1, moveEnds);
    }

    function test_a_tile_pressed_while_the_blocker_asks_then_a_close_leaves_nothing() {
        Inhibitors.blocking = suite.zedAndKitty;
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        verify(menu.blocked);
        // A fresh press: the tile has never held, so only the menu's guard keeps it from holding.
        pressTile("Restart");

        menu.shown = false;

        tryVerify(() => !room.active, moveEnds, `the room stood down, still playing "${room.playing}"`);
        releaseTile("Restart");
        compare(Session.calls, []);
    }

    function test_a_key_once_shut_down_is_sent_keeps_the_dark() {
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        tryVerify(() => Session.calls.length > 0, moveEnds);

        keyClick(Qt.Key_A);

        verify(menu.shown, "nothing cancels it, so nothing comes back");
        compare(room.n.black, 1);
        Session.refuse();
        verify(!menu.shown, "refused, the desktop comes back");
    }

    function test_closed_once_sent_the_dark_stays_and_no_second_action_goes() {
        holdKey(Qt.Key_D);
        keyRelease(Qt.Key_D);
        tryVerify(() => Session.calls.length > 0, moveEnds);

        menu.shown = false;
        wait(moveEnds / 4);
        verify(room.active, "the dark stays over the desktop");
        compare(room.n.black, 1);

        menu.shown = true;
        tryVerify(() => menu.dark && menu.busy, K.Tokens.duration.scene, "opened again over it, it takes nothing");
        keyPress(Qt.Key_R);
        wait(hold * 2);
        keyRelease(Qt.Key_R);
        compare(Session.calls, [["poweroff", false]]);

        Session.refuse();
        tryVerify(() => !menu.shown && room.n.black === 0, moveEnds, "refused, the desktop comes back");
    }

    function test_after_a_refusal_it_can_be_tried_again() {
        holdKey(Qt.Key_R);
        keyRelease(Qt.Key_R);
        tryVerify(() => Session.calls.length > 0, moveEnds);
        Session.refuse();
        verify(!menu.shown);
        tryVerify(() => !room.active, moveEnds);

        open();
        holdKey(Qt.Key_R);
        keyRelease(Qt.Key_R);

        tryVerify(() => Session.calls.length === 2, moveEnds);
        compare(Session.calls, [["reboot", false], ["reboot", false]]);
    }

    function test_the_room_goes_from_over_a_lock_that_never_says_it_covers() {
        keyClick(Qt.Key_L);
        tryVerify(() => calls("lockFrom").length === 1, K.Tokens.duration.long * 2);

        verify(room.active);

        tryVerify(() => !room.active, K.Tokens.duration.long * 2, "gone after a long at most");
    }

    function test_unlocked_before_the_lock_covers_the_room_goes_at_once() {
        keyClick(Qt.Key_L);
        tryVerify(() => calls("lockFrom").length === 1, K.Tokens.duration.long * 2);
        verify(room.active);

        Session.locked = false;

        verify(!room.active);
    }

    function test_the_stills_are_let_go_by_the_name_they_were_taken_by() {
        verify(Stills.holders.includes("power:HEADLESS-1"));

        // Unplugged, a screen loses its name before the room lets go.
        Stills.screen.name = "";
        menu.shown = false;
        tryVerify(() => !room.active, moveEnds);
        Stills.screen.name = "HEADLESS-1";

        compare(Stills.holders.filter(each => each.startsWith("power:")), []);
    }

    function card() {
        return find(menu, it => it.blocker !== undefined && it.actions !== undefined && it.keyHeld !== undefined && it !== menu);
    }

    // Held with `key` part of the way.
    function holdKeyPart(key) {
        keyPress(key);
        wait(hold / 2);
        verify(!menu.dark && menu.keyHeld >= 0);
    }
}
