import QtQuick
import QtTest
import KubaOS.Components as K
import qs.services
import qs.theme
import "../../config/quickshell/modules/wallpaper"
import "gallery-tones.js" as Tones

// The wallpaper picker itself, driven by its keys and presses over the Wallpapers stand-in: what
// it leaves behind on every way out, a listing that lands while it is open, its keys and focus,
// and what it asks of the service.
TestCase {
    id: suite

    name: "WallpaperPicker"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    // design-allow(size): a test's fixture, not a design value.
    height: 500
    visible: true

    // Pictures of the repository's own, so every frame has a picture that loads.
    function pic(name: string): string {
        return Qt.resolvedUrl(`../../branding/photo/neon-sign-states/${name}.jpg`).toString().replace("file://", "");
    }

    readonly property string dir: suite.pic("ku").replace(/\/[^/]*$/, "")
    readonly property var five: ["ba", "dakuten", "ku", "kuba", "off"].map(name => suite.pic(name))
    // A scheme for each picture, as `dot-theme scheme` makes them, the primary told apart.
    readonly property var schemes: {
        const made = {};
        suite.five.forEach((path, i) => made[path] = {
                dark: {
                    primary: Tones.lamps[i],
                    surface: Tones.ink,
                    on_surface: Tones.paper
                },
                light: {
                    primary: Tones.day,
                    surface: Tones.white,
                    on_surface: Tones.black
                }
            });
        return made;
    }

    WallpaperPicker {
        id: picker

        anchors.fill: parent
    }

    // A panel beside the gallery in the same window, as the frame holds them.
    Item {
        id: outsider

        activeFocusOnTab: true
    }

    // How far the picture is stepped out, each time it moves while the gallery steps out.
    property var outs: []

    Connections {
        target: picker

        function onOutChanged(): void {
            if (picker.leaving)
                suite.outs = suite.outs.concat([picker.out]);
        }
    }

    SignalSpy {
        id: leavings

        target: picker
        signalName: "leavingChanged"
    }

    Component {
        id: pickerMaker

        WallpaperPicker {
            anchors.fill: parent
        }
    }

    function find(item, test) {
        if (!item)
            return null;
        if (test(item))
            return item;
        for (const kid of item.children) {
            const hit = find(kid, test);
            if (hit)
                return hit;
        }
        return null;
    }

    function all(item, test, into) {
        const found = into ?? [];
        if (!item)
            return found;
        if (test(item))
            found.push(item);
        for (const kid of item.children)
            all(kid, test, found);
        return found;
    }

    function locks(): var {
        return all(picker, item => item.playing !== undefined && item.picturePush !== undefined);
    }

    function inside(item, under): bool {
        for (let at = item; at; at = at.parent) {
            if (at === under)
                return true;
        }
        return false;
    }

    function init() {
        K.Motion.reduced = false;
        Wallpapers.folders = [
            {
                name: "signs",
                dir: suite.dir
            },
            {
                name: "yours",
                dir: "~/Pictures/wallpapers"
            }
        ];
        Wallpapers.images = {
            signs: suite.five,
            yours: []
        };
        Wallpapers.schemes = suite.schemes;
        Wallpapers.current = suite.five[0];
        Wallpapers.preview = "";
        Wallpapers.openOn = "";
        Wallpapers.flat = {};
        Wallpapers.depthAsked = {};
        Wallpapers.holdSets = false;
        Wallpapers.holdDepth = false;
        Wallpapers.sets = [];
        Wallpapers.stops = 0;
        Wallpapers.depthCalls = [];
        Wallpapers.cut = [];
        Wallpapers.askers = [];
        // The stand-in answers only the last set, so a set left landing by a test is let go here.
        Wallpapers.landing = "";
        Stills.holders = [];
        Stills.takes = 0;
        Theme.night = false;
        Theme.nightPalette = null;
    }

    function cleanup() {
        if (picker.open && !picker.leaving)
            picker.cancel();
        tryCompare(picker, "open", false, 5000);
        picker.shown = false;
        if (Wallpapers.holdSets && picker.applying !== "")
            Wallpapers.finishSet(false);
        tryCompare(picker, "applying", "");
        Theme.room = null;
        Theme.roomOwner = null;
    }

    // Opened, its opening's move over and its first lamp struck.
    function opened(): void {
        picker.shown = true;
        tryCompare(picker, "busy", false, 5000);
        tryCompare(picker, "lit", 1, 5000);
    }

    function test_apply_keeps_the_picture_and_its_colours_until_dot_theme_has_applied_it() {
        Wallpapers.holdSets = true;
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.sets, [suite.five[1]]);
        compare(Wallpapers.preview, suite.five[1]);
        compare(Theme.room.primary, suite.schemes[suite.five[1]].dark.primary);
        Wallpapers.finishSet(true);
        compare(Wallpapers.current, suite.five[1]);
        compare(Wallpapers.preview, "");
        compare(Theme.room, null);
    }

    function test_a_failed_apply_gives_the_old_wallpaper_and_its_colours_back() {
        Wallpapers.holdSets = true;
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        Wallpapers.finishSet(false);
        compare(Wallpapers.current, suite.five[0]);
        compare(Wallpapers.preview, "");
        compare(Theme.room, null);
    }

    function test_reopened_while_a_picture_is_applied_the_wall_calls_it_current() {
        Wallpapers.holdSets = true;
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        picker.shown = false;
        opened();
        compare(picker.appliedPath, suite.five[1]);
        compare(picker.front, suite.five[1]);
        Wallpapers.finishSet(true);
        compare(picker.appliedPath, suite.five[1]);
    }

    function test_reopened_while_a_picture_fails_to_apply_the_wall_calls_the_old_one_current() {
        Wallpapers.holdSets = true;
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        picker.shown = false;
        opened();
        compare(picker.appliedPath, suite.five[1]);
        Wallpapers.finishSet(false);
        compare(picker.appliedPath, suite.five[0]);
    }

    // Applies the picture after the current one and opens again before `dot-theme set` is done.
    function reopenedWhileLanding(): void {
        Wallpapers.holdSets = true;
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        picker.shown = false;
        opened();
    }

    function test_left_before_the_picture_lands_the_desktop_holds_it() {
        reopenedWhileLanding();
        keyClick(Qt.Key_Escape);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.preview, suite.five[1]);
        Wallpapers.finishSet(true);
        compare(Wallpapers.preview, "");
        compare(Wallpapers.sets, [suite.five[1]]);
    }

    function test_the_picture_landing_applied_again_is_not_sent_twice() {
        reopenedWhileLanding();
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.sets, [suite.five[1]]);
        compare(Wallpapers.preview, suite.five[1]);
        Wallpapers.finishSet(true);
        compare(Wallpapers.preview, "");
    }

    function test_the_old_picture_applied_while_another_lands_is_sent_behind_it_and_held() {
        reopenedWhileLanding();
        keyClick(Qt.Key_Left);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.sets, [suite.five[1], suite.five[0]]);
        compare(Wallpapers.preview, suite.five[0]);
        compare(picker.applying, suite.five[0]);
    }

    // Applies the picture after the current one, then shuts and opens again inside its step out,
    // `between` run while it is shut.
    function reopenedInsideTheStepOut(between: var): void {
        Wallpapers.holdSets = true;
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        verify(picker.leaving);
        compare(Wallpapers.sets, []);
        picker.shown = false;
        between();
        picker.shown = true;
        compare(Wallpapers.sets, [suite.five[1]]);
        tryCompare(picker, "busy", false, 5000);
        compare(picker.appliedPath, suite.five[1]);
        compare(picker.front, suite.five[1]);
        keyClick(Qt.Key_Escape);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.preview, suite.five[1]);
        Wallpapers.finishSet(true);
        compare(Wallpapers.preview, "");
        compare(picker.applying, "");
        compare(Theme.room, null);
        compare(Wallpapers.sets, [suite.five[1]]);
    }

    function test_an_apply_reopened_inside_its_step_out_is_sent_once() {
        reopenedInsideTheStepOut(() => {});
    }

    function test_an_apply_reopened_inside_its_step_out_is_sent_once_with_reduced_motion() {
        K.Motion.reduced = true;
        reopenedInsideTheStepOut(() => {});
    }

    // The panel goes to the other screen's gallery and comes back: that one opens on the wallpaper
    // as it stands, and its Current follows the picture sent as this one opens again.
    function test_an_apply_reopened_inside_its_step_out_after_another_gallery_is_sent_once() {
        const other = createTemporaryObject(pickerMaker, suite);
        reopenedInsideTheStepOut(() => {
            other.shown = true;
            compare(other.appliedPath, suite.five[0]);
            other.shown = false;
            tryCompare(other, "open", false, 5000);
        });
    }

    function test_another_gallery_opened_while_a_picture_lands_calls_it_current() {
        const other = createTemporaryObject(pickerMaker, suite);
        Wallpapers.holdSets = true;
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        other.shown = true;
        tryCompare(other, "busy", false, 5000);
        compare(other.appliedPath, suite.five[1]);
        compare(other.front, suite.five[1]);
        keyClick(Qt.Key_Escape);
        tryCompare(other, "open", false, 5000);
        compare(Wallpapers.preview, suite.five[1]);
        Wallpapers.finishSet(true);
        compare(Wallpapers.preview, "");
        compare(Wallpapers.sets, [suite.five[1]]);
    }

    function test_a_listing_that_lands_while_open_keeps_the_picture_in_front() {
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        Wallpapers.images = {
            signs: [suite.pic("os")].concat(suite.five),
            yours: []
        };
        compare(picker.front, suite.five[1]);
        compare(picker.ats[0], 2);
    }

    function test_a_listing_that_drops_the_picture_in_front_still_has_one() {
        opened();
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Right);
        tryCompare(picker, "front", suite.five[4]);
        Wallpapers.images = {
            signs: suite.five.slice(0, 3),
            yours: []
        };
        compare(picker.front, suite.five[2]);
        tryCompare(picker, "busy", false);
    }

    function test_frames_made_by_a_listing_stand_in_the_view_shown() {
        opened();
        compare(picker.view, "picture");
        Wallpapers.images = {
            signs: [suite.pic("os")].concat(suite.five),
            yours: []
        };
        wait(0);
        const made = locks();
        verify(made.length > 0);
        for (const lock of made)
            compare(lock.phase, "picture");
    }

    function test_a_listing_that_drops_a_frame_mid_move_does_not_hold_the_gallery() {
        opened();
        keyClick(Qt.Key_2);
        verify(picker.busy);
        Wallpapers.images = {
            signs: [suite.pic("os")].concat(suite.five),
            yours: []
        };
        tryCompare(picker, "busy", false, 5000);
    }

    function test_reopening_during_a_cancel_s_walk_back_stays_open() {
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_Escape);
        verify(picker.cancelling);
        picker.shown = false;
        picker.shown = true;
        verify(picker.open);
        wait(K.Tokens.duration.long + K.Tokens.duration.slow);
        verify(picker.open);
        verify(!picker.leaving);
    }

    function test_esc_twice_steps_out_once() {
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        leavings.clear();
        suite.outs = [];
        keyClick(Qt.Key_Escape);
        keyClick(Qt.Key_Escape);
        verify(picker.cancelling);
        verify(!picker.leaving, "the second Esc stepped out before the walk back");
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.sets, []);
        // Once stepping out, the picture only ever moves out: true as it starts, false as it shuts.
        compare(leavings.count, 2);
        verify(suite.outs.every((out, i) => i === 0 || out >= suite.outs[i - 1]), `out fell back: ${suite.outs}`);
    }

    function test_nothing_is_taken_while_a_cancel_walks_back() {
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_2);
        // Esc while the view's move still plays, then keys once it has ended, before the walk
        // back is over.
        wait(K.Tokens.duration.long - K.Tokens.duration.short / 2);
        keyClick(Qt.Key_Escape);
        wait(K.Tokens.duration.long - K.Tokens.duration.short / 2);
        verify(picker.cancelling && !picker.leaving);
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_Return);
        compare(picker.front, suite.five[0]);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.sets, []);
    }

    function test_every_way_out_takes_the_room_away() {
        const ways = {
            "Esc on the applied picture": () => keyClick(Qt.Key_Escape),
            "Esc on another picture": () => {
                keyClick(Qt.Key_Right);
                tryCompare(picker, "lit", 1, 5000);
                keyClick(Qt.Key_Escape);
            },
            "Esc from the full screen": () => {
                keyClick(Qt.Key_F);
                tryCompare(picker, "busy", false, 5000);
                keyClick(Qt.Key_Escape);
            },
            "the panel closing": () => {
                picker.shown = false;
            },
            "Apply": () => {
                keyClick(Qt.Key_Right);
                tryCompare(picker, "lit", 1, 5000);
                keyClick(Qt.Key_Return);
            }
        };
        for (const way of Object.keys(ways)) {
            Wallpapers.current = suite.five[0];
            opened();
            verify(Theme.room !== null, way);
            ways[way]();
            tryCompare(picker, "open", false, 5000);
            picker.shown = false;
            tryCompare(picker, "applying", "");
            compare(Theme.room, null, way);
        }
    }

    function test_the_desktop_s_windows_are_taken_once_at_opening_and_let_go_on_every_way_out() {
        const ways = [() => keyClick(Qt.Key_Escape), () => picker.cancel(), () => {
                keyClick(Qt.Key_Right);
                tryCompare(picker, "lit", 1, 5000);
                keyClick(Qt.Key_Return);
            }, () => {
                picker.shown = false;
            }];
        for (const out of ways) {
            Stills.takes = 0;
            opened();
            compare(Stills.takes, 1);
            compare(Stills.holders, [picker.holding]);
            verify(picker.holding.startsWith("wallpaper-"));
            out();
            tryCompare(picker, "open", false, 5000);
            picker.shown = false;
            tryCompare(picker, "applying", "");
            compare(Stills.holders, [], "every way out lets the set go");
            compare(Stills.takes, 1, "the set is taken once an opening");
        }
    }

    function test_a_picker_shutting_under_the_lock_leaves_the_lock_s_windows() {
        opened();
        Stills.take("lock");
        keyClick(Qt.Key_Escape);
        tryCompare(picker, "open", false, 5000);
        compare(Stills.holders, ["lock"], "the lock still holds the set it has just taken");
    }

    function test_a_screen_renamed_while_open_lets_go_of_the_name_it_took() {
        const screen = createTemporaryQmlObject("import Quickshell; ShellScreen { name: \"DP-1\" }", suite);
        picker.screen = screen;
        opened();
        compare(Stills.holders, ["wallpaper-DP-1"]);
        screen.name = "DP-2";
        keyClick(Qt.Key_Escape);
        tryCompare(picker, "open", false, 5000);
        compare(Stills.holders, []);
        picker.screen = null;
    }

    function test_a_gallery_shutting_on_one_screen_leaves_the_other_s_schemes() {
        const one = createTemporaryQmlObject("import Quickshell; ShellScreen { name: \"DP-1\" }", suite);
        const two = createTemporaryQmlObject("import Quickshell; ShellScreen { name: \"DP-2\" }", suite);
        const other = createTemporaryObject(pickerMaker, suite, {
            screen: two
        });
        other.shown = true;
        tryCompare(other, "busy", false, 5000);
        picker.screen = one;
        opened();
        compare(Wallpapers.askers, ["wallpaper-DP-2", "wallpaper-DP-1"]);
        other.shown = false;
        tryCompare(other, "open", false, 5000);
        compare(Wallpapers.askers, ["wallpaper-DP-1"]);
        picker.screen = null;
    }

    function test_each_window_is_captured_once_and_drawn_by_every_desktop_frame() {
        opened();
        keyClick(Qt.Key_2);
        tryCompare(picker, "busy", false, 5000);
        compare(picker.windows.length, Stills.taken.length);
        verify(picker.windows.length > 0);

        const captures = all(picker, item => item.captureSource !== undefined);
        compare(captures.length, picker.windows.length, "a window captured more than once");
        // Every live frame lays them on its own glass, drawn from the one capture.
        const drawn = all(picker, item => item.captures !== undefined && item.bare === false && item.captures !== null);
        verify(drawn.length > 1, "only one frame draws the windows");
        for (const stills of drawn)
            tryVerify(() => all(stills, item => item.landed === true).length === picker.windows.length);
    }

    function test_a_picker_destroyed_while_open_lets_its_windows_go() {
        const made = createTemporaryObject(pickerMaker, suite);
        made.shown = true;
        tryCompare(made, "busy", false, 5000);
        compare(Stills.holders, [made.holding]);
        made.destroy();
        wait(0);
        compare(Stills.holders, []);
    }

    function test_a_picker_destroyed_inside_its_step_out_still_sends_its_apply() {
        Wallpapers.holdSets = true;
        const made = createTemporaryObject(pickerMaker, suite);
        made.shown = true;
        tryCompare(made, "busy", false, 5000);
        tryCompare(made, "lit", 1, 5000);
        keyClick(Qt.Key_Right);
        tryCompare(made, "lit", 1, 5000);
        keyClick(Qt.Key_Return);
        verify(made.leaving);
        compare(Wallpapers.sets, []);
        made.destroy();
        wait(0);
        compare(Wallpapers.sets, [suite.five[1]]);
    }

    function test_a_picker_destroyed_while_open_takes_its_room_and_preview_away() {
        const made = createTemporaryObject(pickerMaker, suite);
        made.shown = true;
        tryCompare(made, "busy", false, 5000);
        verify(Theme.room !== null);
        made.apply();
        compare(Wallpapers.preview, Wallpapers.current);
        made.destroy();
        wait(0);
        compare(Theme.room, null);
        compare(Wallpapers.preview, "");
    }

    function test_a_shutting_picker_leaves_another_s_room_alone() {
        const other = createTemporaryObject(pickerMaker, suite);
        other.shown = true;
        tryCompare(other, "busy", false, 5000);
        opened();
        verify(Theme.roomOwner === picker);
        other.shown = false;
        tryCompare(other, "open", false, 5000);
        verify(Theme.roomOwner === picker, "the other gallery shutting took this one's room");
        verify(Theme.room !== null);
    }

    function test_the_night_scheme_wins_over_the_room() {
        const night = {
            primary: Tones.slate
        };
        Theme.nightPalette = night;
        opened();
        Theme.night = true;
        compare(K.Tokens.matugen, night);
        Theme.night = false;
        compare(K.Tokens.matugen, Theme.room);
    }

    function test_the_room_is_dark_from_the_first_frame_and_never_null_while_open() {
        Wallpapers.schemes = {};
        picker.shown = true;
        verify(Theme.room !== null);
        compare(Theme.room, picker.darkRoom);
        tryCompare(picker, "busy", false, 5000);
        verify(Theme.room !== null);
    }

    function test_a_scheme_that_lands_after_the_strike_brings_the_light_up_from_none() {
        Wallpapers.schemes = {};
        opened();
        compare(Theme.room, picker.darkRoom);
        Wallpapers.schemes = suite.schemes;
        verify(picker.lit < 1);
        tryCompare(picker, "lit", 1, 5000);
        compare(Theme.room.primary, suite.schemes[suite.five[0]].dark.primary);
    }

    function test_the_hung_lock_takes_no_keyboard_and_no_pointer() {
        opened();
        keyClick(Qt.Key_3);
        tryCompare(picker, "busy", false, 5000);
        keyClick(Qt.Key_W);
        tryCompare(picker, "busy", false, 5000);
        const lock = picker.frontArt().lock;
        verify(!lock.field.enabled);
        for (let i = 0; i < 12; i += 1) {
            keyClick(Qt.Key_Tab);
            verify(!inside(suite.Window.activeFocusItem, lock));
        }
        mouseClick(lock.field);
        verify(!inside(suite.Window.activeFocusItem, lock));
    }

    function test_keys_still_work_when_the_focused_control_is_disabled_under_them() {
        opened();
        const button = find(picker, item => item.groups !== undefined && item.take !== undefined);
        button.forceActiveFocus();
        keyClick(Qt.Key_F);
        tryCompare(picker, "busy", false, 5000);
        verify(picker.full);
        keyClick(Qt.Key_Right);
        compare(picker.front, suite.five[1]);
    }

    // The frame in front, and in it the control `test` finds.
    function inFront(test: var): var {
        const art = find(picker, item => item.share !== undefined && item.front === true && item.depth !== undefined);
        return find(art, test);
    }

    function test_the_old_placard_s_hidden_switch_lets_go_of_the_keys() {
        Wallpapers.flat = suite.five.reduce((flat, path) => Object.assign(flat, {
                [path]: true
            }), {});
        opened();
        const depthSwitch = suite.inFront(item => item.checked !== undefined && item.toggled !== undefined && item.activeFocusOnTab !== undefined);
        verify(depthSwitch !== null);
        depthSwitch.forceActiveFocus();
        verify(depthSwitch.activeFocus);
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        verify(!depthSwitch.activeFocus);
        keyClick(Qt.Key_Return);
        compare(Wallpapers.depthCalls, []);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.sets, [suite.five[1]]);
    }

    function test_apply_turned_off_under_the_keys_hands_them_back() {
        Wallpapers.images = {
            signs: [suite.five[0]],
            yours: []
        };
        opened();
        const apply = find(picker, item => item.text === "Apply" && item.activated !== undefined);
        apply.forceActiveFocus();
        verify(apply.activeFocus);
        keyClick(Qt.Key_Up);
        tryCompare(picker, "busy", false, 5000);
        compare(picker.front, "");
        verify(!apply.enabled);
        keyClick(Qt.Key_Down);
        tryCompare(picker, "front", suite.five[0], 5000);
        tryCompare(picker, "busy", false, 5000);
        keyClick(Qt.Key_2);
        tryCompare(picker, "view", "desktop", 5000);
    }

    function test_a_panel_replacing_the_gallery_keeps_the_keys_through_its_way_out() {
        opened();
        picker.shown = false;
        outsider.forceActiveFocus();
        verify(outsider.activeFocus);
        tryCompare(picker, "open", false, 5000);
        verify(outsider.activeFocus, "the gallery stepping out took the keys back");
    }

    function test_wake_hidden_by_a_change_of_view_hands_the_keys_back() {
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_3);
        tryCompare(picker, "busy", false, 5000);
        const wake = find(picker, item => item.text === "Wake" && item.activated !== undefined);
        verify(wake !== null && wake.visible);
        wake.forceActiveFocus();
        keyClick(Qt.Key_2);
        tryCompare(picker, "busy", false, 5000);
        verify(!wake.visible);
        keyClick(Qt.Key_Return);
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.sets, [suite.five[1]]);
    }

    function test_the_bar_s_next_button_at_the_last_picture_hands_the_keys_back() {
        opened();
        keyClick(Qt.Key_F);
        tryCompare(picker, "busy", false, 5000);
        verify(picker.full);
        const after = find(picker, item => item.label === "The picture after" && item.activated !== undefined);
        after.forceActiveFocus();
        for (let i = 1; i < suite.five.length; i++) {
            keyClick(Qt.Key_Return);
            tryCompare(picker, "front", suite.five[i], 5000);
            tryCompare(picker, "busy", false, 5000);
        }
        verify(!after.enabled);
        keyClick(Qt.Key_Left);
        tryCompare(picker, "front", suite.five[3], 5000);
    }

    function test_the_gallery_s_keys_come_before_the_tabs() {
        opened();
        const tabs = find(picker, item => item.labels !== undefined && item.tipShown !== undefined);
        tabs.forceActiveFocus();
        keyClick(Qt.Key_Right);
        compare(picker.view, "picture");
        compare(picker.front, suite.five[1]);
    }

    function test_a_held_key_repeats_only_the_walk() {
        opened();
        const repeat = (key, text) => {
            const event = {
                key: key,
                text: text,
                isAutoRepeat: true,
                accepted: false
            };
            picker.press(event);
            return event;
        };
        verify(repeat(Qt.Key_F, "f").accepted);
        verify(!picker.full);
        repeat(Qt.Key_Right, "");
        compare(picker.front, suite.five[1]);
    }

    function test_d_waits_for_the_depth_it_asked_for() {
        Wallpapers.cut = [suite.five[0]];
        Wallpapers.holdDepth = true;
        opened();
        keyClick(Qt.Key_D);
        verify(Wallpapers.depthOf(suite.five[0]).pending);
        keyClick(Qt.Key_D);
        compare(Wallpapers.depthCalls, [{
                path: suite.five[0],
                on: false
            }]);
        Wallpapers.finishDepth();
        verify(Wallpapers.depthOf(suite.five[0]).flat);
    }

    function test_d_on_a_lock_fades_its_clock_out_and_back() {
        Wallpapers.flat = {
            [suite.five[0]]: true
        };
        opened();
        keyClick(Qt.Key_3);
        tryCompare(picker, "busy", false, 5000);
        const lock = picker.frontArt().lock;
        keyClick(Qt.Key_D);
        verify(picker.busy);
        tryVerify(() => lock.clockShown < 1);
        tryCompare(lock, "clockShown", 0, 2000);
        tryCompare(lock, "clockShown", 1, 5000);
        tryCompare(picker, "busy", false);
        verify(!Wallpapers.depthOf(suite.five[0]).flat);
    }

    function test_the_shortcuts_close_on_every_way_out_and_on_opening() {
        opened();
        const button = find(picker, item => item.groups !== undefined && item.take !== undefined);
        button.open = true;
        picker.forceActiveFocus();
        keyClick(Qt.Key_Return);
        compare(button.open, false, "applying");
        tryCompare(picker, "open", false, 5000);
        button.open = true;
        picker.shown = false;
        picker.shown = true;
        compare(button.open, false, "opening");
    }

    function test_a_view_asked_for_while_open_is_taken() {
        opened();
        Wallpapers.openOn = "lock";
        tryCompare(picker, "view", "lock", 5000);
        compare(Wallpapers.openOn, "");
    }

    function test_a_view_asked_for_as_the_gallery_opens_is_the_one_it_opens_on() {
        picker.shown = true;
        Wallpapers.openOn = "lock";
        tryCompare(picker, "busy", false, 5000);
        compare(picker.view, "lock");
        compare(Wallpapers.openOn, "");
    }

    function test_a_view_asked_for_on_the_way_out_is_not_kept_for_the_next_opening() {
        opened();
        keyClick(Qt.Key_Escape);
        verify(picker.leaving || picker.cancelling);
        Wallpapers.openOn = "lock";
        tryCompare(picker, "open", false, 5000);
        compare(Wallpapers.openOn, "");
        picker.shown = false;
        opened();
        compare(picker.view, "picture");
    }

    function test_a_view_asked_for_goes_to_the_gallery_opening_not_the_one_shutting() {
        const other = createTemporaryObject(pickerMaker, suite);
        other.shown = true;
        tryCompare(other, "busy", false, 5000);
        // The panel moves to the other screen: this one shuts, that one opens, then the view comes.
        other.shown = false;
        picker.shown = true;
        Wallpapers.openOn = "lock";
        tryCompare(picker, "busy", false, 5000);
        compare(picker.view, "lock");
        tryCompare(other, "open", false, 5000);
        verify(other.view !== "lock", "the gallery shutting took the view");
    }

    function test_a_wallpaper_on_no_floor_fades_the_room_in_rather_than_stepping_out_of_another() {
        Wallpapers.current = "/elsewhere/picture.jpg";
        picker.shown = true;
        verify(!picker.hung);
        compare(picker.out, 0);
        compare(picker.roomShown, 0);
        tryCompare(picker, "busy", false, 5000);
        compare(picker.roomShown, 1);
        keyClick(Qt.Key_Escape);
        tryCompare(picker, "open", false, 5000);
        compare(picker.out, 0);
    }

    function test_nothing_of_the_wall_is_made_while_it_is_shut() {
        opened();
        verify(locks().length > 0);
        keyClick(Qt.Key_Escape);
        tryCompare(picker, "open", false, 5000);
        compare(locks().length, 0);
    }

    function test_a_shut_gallery_asks_for_no_more_schemes() {
        opened();
        compare(Wallpapers.asked[0], suite.five[0]);
        compare(new Set(Wallpapers.asked).size, Wallpapers.asked.length);
        keyClick(Qt.Key_Escape);
        tryCompare(picker, "open", false, 5000);
        verify(Wallpapers.stops > 0);
    }

    function test_cancel_from_the_full_screen_steps_back_to_the_wall_before_walking() {
        opened();
        keyClick(Qt.Key_Right);
        tryCompare(picker, "lit", 1, 5000);
        keyClick(Qt.Key_F);
        tryCompare(picker, "busy", false, 5000);
        keyClick(Qt.Key_Escape);
        compare(picker.front, suite.five[1]);
        tryCompare(picker, "out", 0, 5000);
        tryCompare(picker, "front", suite.five[0], 5000);
    }

    function test_leaving_the_full_screen_fades_the_bar_before_covering() {
        opened();
        keyClick(Qt.Key_F);
        tryCompare(picker, "busy", false, 5000);
        keyClick(Qt.Key_Escape);
        verify(!picker.covering);
        tryCompare(picker, "covering", true, 5000);
    }

    function test_with_reduce_motion_the_bar_s_lift_jumps() {
        K.Motion.reduced = true;
        opened();
        keyClick(Qt.Key_3);
        tryCompare(picker, "busy", false, 5000);
        keyClick(Qt.Key_F);
        tryCompare(picker, "busy", false, 5000);
        keyClick(Qt.Key_W);
        const bar = find(picker, item => item.lifted !== undefined && item.lift !== undefined);
        compare(bar.lift, bar.lifted, `${bar.lift} ${bar.lifted} ${picker.reduced} ${picker.awake}`);
        verify(bar.lift > 0);
    }
}
