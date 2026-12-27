import QtQuick
import QtTest
import KubaOS.Components as K

// The lock screen's template, its moves held and stepped by hand rather than by the clock: the
// first key at rest lands in the field, a wrong password and an unknown finger, idling back to
// rest, opening, a picture that never arrives, its scheme reaching the field, the picture read for
// a tint only while its clock shows, and its clock sampled smoothly only in a picture of it drawn
// scaled.
TestCase {
    id: suite

    name: "Lock"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 640
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 400

    K.Lock {
        id: lock

        anchors.fill: parent
        live: true
        held: true
        time: "21:47"
        place: "東京・月曜日"
        date: "Monday, 2 November"
        kanji: "月"
        barDate: "Mon 2 Nov"
        barDay: "Monday"
        whole: "Monday, 2 November 2026"
    }

    // A picture of a lock, as the wallpaper picker draws one.
    K.Lock {
        id: pictured

        width: lock.width
        height: lock.height
        visible: false
        scaled: true
        time: "21:47"
    }

    SignalSpy {
        id: submitted

        target: lock
        signalName: "submitted"
    }

    SignalSpy {
        id: finished

        target: lock
        signalName: "finished"
    }

    // The lock's clock: the item that cuts it with the city.
    function clockOf(item: Item): var {
        if (item.cut !== undefined && item.layer.effect)
            return item;
        for (const child of item.children) {
            const found = suite.clockOf(child);
            if (found)
                return found;
        }
        return null;
    }

    // Steps the move playing to its end.
    function playOut(): void {
        lock.seek(1e9);
        compare(lock.playing, "");
    }

    function init() {
        K.Motion.reduced = false;
        lock.opening = false;
        lock.moment = "rest";
        lock.picture = "";
        lock.phase = "rest";
        lock.given = {};
        lock.field.text = "";
        lock.forceActiveFocus();
        submitted.clear();
        finished.clear();
    }

    function cleanupTestCase() {
        K.Motion.reduced = false;
    }

    function test_rest_draws_nothing_moving() {
        compare(lock.playing, "");
        compare(lock.n.wake, 0);
        compare(lock.n.push, 1);
        compare(lock.probe.variant, "rest");
    }

    function test_the_first_key_at_rest_is_the_passwords_first_character() {
        keyClick(Qt.Key_K);

        compare(lock.playing, "waking");
        verify(lock.field.activeFocus, "the keyboard is in the field from the first key");
        compare(lock.field.text, "k");

        keyClick(Qt.Key_U);
        compare(lock.field.text, "ku");

        suite.playOut();
        compare(lock.phase, "awake");
        compare(lock.n.wake, 1);
        compare(lock.field.text, "ku");
    }

    function test_tab_and_modifiers_leave_it_at_rest() {
        keyClick(Qt.Key_Tab);
        keyClick(Qt.Key_L, Qt.ControlModifier);

        compare(lock.playing, "");
        compare(lock.phase, "rest");
    }

    function test_enter_hands_over_the_password_and_never_shows_it() {
        lock.wake("");
        suite.playOut();
        keyClick(Qt.Key_A);
        keyClick(Qt.Key_B);
        keyClick(Qt.Key_Return);

        compare(submitted.count, 1);
        compare(submitted.signalArguments[0][0], "ab");
        verify(lock.field.secret, "the field draws dots, never the password");
    }

    function test_a_wrong_password_shakes_and_empties_the_field() {
        lock.wake("x");
        suite.playOut();

        lock.moment = "error";
        lock.error = "Wrong password";
        lock.wrong();

        compare(lock.field.text, "");
        compare(lock.playing, "wrong");
        lock.seek(K.Tokens.duration.micro / 2);
        verify(lock.n.jolt > 0, "the field jolts aside");
        suite.playOut();
        compare(lock.phase, "awake");
        compare(lock.n.jolt, 0);
        compare(lock.field.status, "Invalid");
    }

    function test_an_unknown_finger_at_rest_wakes_it_with_the_miss() {
        lock.moment = "unknown";
        lock.unknownFinger();

        compare(lock.playing, "missing");
        suite.playOut();
        compare(lock.phase, "awake");
        compare(lock.n.missed, 1);
        verify(lock.field.activeFocus);
    }

    function test_an_unknown_finger_awake_shakes_the_mark_alone() {
        lock.wake("");
        suite.playOut();

        lock.moment = "unknown";
        lock.unknownFinger();

        compare(lock.playing, "missingAwake");
        suite.playOut();
        compare(lock.phase, "awake");
        compare(lock.n.jolt, 0);
    }

    function test_an_unknown_finger_while_it_locks_wakes_it_with_the_miss() {
        lock.lockIn(false);
        lock.seek(K.Tokens.duration.short / 2);

        lock.moment = "unknown";
        lock.unknownFinger();

        compare(lock.playing, "missing");
        verify(lock.field.activeFocus);
        suite.playOut();
        compare(lock.phase, "awake");
        compare(lock.n.windows, 0);
    }

    function test_a_press_while_it_wakes_keeps_what_is_typed() {
        keyClick(Qt.Key_K);
        lock.seek(50);

        mouseClick(lock);

        compare(lock.playing, "waking");
        compare(lock.field.text, "k");
    }

    function test_a_wrong_password_as_it_goes_back_to_rest_leaves_it_going() {
        lock.wake("x");
        suite.playOut();
        lock.rest();
        lock.seek(50);

        lock.wrong();

        compare(lock.playing, "resting");
        suite.playOut();
        compare(lock.phase, "rest");
        keyClick(Qt.Key_N);
        compare(lock.field.text, "n");
    }

    function test_left_alone_awake_it_goes_back_to_rest_and_empties() {
        lock.wake("q");
        suite.playOut();

        lock.rest();
        compare(lock.playing, "resting");
        suite.playOut();

        compare(lock.phase, "rest");
        compare(lock.field.text, "");
        verify(lock.activeFocus, "the next key wakes it again");
    }

    function test_escape_sends_it_back_to_rest() {
        lock.wake("");
        suite.playOut();

        keyClick(Qt.Key_Escape);

        compare(lock.playing, "resting");
    }

    function test_a_key_while_it_goes_back_to_rest_wakes_it_again() {
        lock.wake("");
        suite.playOut();
        lock.rest();
        lock.seek(50);

        keyClick(Qt.Key_M);

        compare(lock.playing, "waking");
        compare(lock.field.text, "m");
    }

    function test_unlocking_ends_on_the_desktop() {
        lock.wake("");
        suite.playOut();

        lock.unlock(false);

        compare(lock.playing, "unlocking");
        verify(lock.opening);
        suite.playOut();
        compare(lock.phase, "desktop");
        compare(finished.signalArguments[finished.count - 1][0], "unlocking");
    }

    function test_each_opening_ends_by_the_time_the_shell_lets_the_session_go_data() {
        const each = [];
        for (const reduced of [false, true]) {
            each.push({
                tag: `unlocking${reduced ? ", reduced" : ""}`,
                reduced: reduced,
                from: "awake",
                finger: false
            });
            each.push({
                tag: `knownAwake${reduced ? ", reduced" : ""}`,
                reduced: reduced,
                from: "awake",
                finger: true
            });
            each.push({
                tag: `touching${reduced ? ", reduced" : ""}`,
                reduced: reduced,
                from: "rest",
                finger: true
            });
        }
        return each;
    }

    function test_each_opening_ends_by_the_time_the_shell_lets_the_session_go(data) {
        K.Motion.reduced = data.reduced;
        lock.phase = data.from;

        lock.unlock(data.finger);
        verify(lock.playing !== "");
        lock.seek(K.LockMoves.longestOpening(K.Tokens.duration));

        compare(lock.playing, "");
        compare(lock.phase, "desktop");
    }

    function test_nothing_but_opening_plays_once_it_opens() {
        lock.wake("");
        suite.playOut();
        lock.unlock(true);

        lock.wrong();
        lock.unknownFinger();
        lock.rest();
        lock.wake("z");

        compare(lock.playing, "knownAwake");
        keyClick(Qt.Key_Return);
        compare(submitted.count, 0);
    }

    function test_a_known_finger_at_rest_opens_straight_from_rest() {
        lock.unlock(true);

        compare(lock.playing, "touching");
        suite.playOut();
        compare(lock.phase, "desktop");
    }

    function test_an_unlock_while_it_moves_opens_from_where_it_is_going_data() {
        return [
            {
                tag: "waking",
                from: () => lock.wake(""),
                plays: "knownAwake"
            },
            {
                tag: "locking",
                from: () => lock.lockIn(false),
                plays: "touching"
            }
        ];
    }

    function test_an_unlock_while_it_moves_opens_from_where_it_is_going(data) {
        data.from();
        lock.seek(50);

        lock.unlock(true);

        compare(lock.playing, data.plays);
        suite.playOut();
        compare(lock.phase, "desktop");
    }

    function test_locking_plays_from_the_desktop_to_rest() {
        lock.lockIn(false);

        compare(lock.phase, "desktop");
        compare(lock.playing, "locking");
        suite.playOut();
        compare(lock.phase, "rest");
    }

    function test_a_key_while_it_locks_wakes_it_from_where_it_stands_data() {
        return [
            {
                tag: "moving",
                reduced: false
            },
            {
                tag: "reduced",
                reduced: true
            }
        ];
    }

    function test_a_key_while_it_locks_wakes_it_from_where_it_stands(data) {
        K.Motion.reduced = data.reduced;
        lock.lockIn(false);
        lock.seek(K.Tokens.duration.short / 2);
        const windows = lock.n.windows;

        keyClick(Qt.Key_M);
        keyClick(Qt.Key_O);

        compare(lock.playing, "waking");
        compare(lock.n.windows, windows, "it wakes from where the numbers stand");
        compare(lock.field.text, "mo");
        suite.playOut();
        compare(lock.phase, "awake");
        compare(lock.n.windows, 0);
        compare(lock.n.barred, 0);
        compare(lock.n.push, 1);
        compare(lock.field.text, "mo");
    }

    function test_a_press_while_it_locks_wakes_it() {
        lock.lockIn(false);
        lock.seek(K.Tokens.duration.short / 2);

        mouseClick(lock);

        compare(lock.playing, "waking");
        suite.playOut();
        compare(lock.phase, "awake");
    }

    function test_numbers_given_stand_over_the_phase_until_a_move_plays() {
        // A move an earlier test left playing would stand in for the given numbers.
        suite.playOut();
        lock.phase = "desktop";
        lock.given = {
            windows: 0,
            wake: 1
        };

        compare(lock.n.windows, 0);
        compare(lock.n.wake, 1);
        compare(lock.n.barred, 1, "what isn't given is the phase's");

        lock.lockIn(false);

        compare(lock.given, {});
        compare(lock.n.windows, 0, "the move starts from where the given numbers stood");
    }

    function test_locked_from_the_power_menus_look_it_settles_to_rest_data() {
        return [
            {
                tag: "moving",
                reduced: false
            },
            {
                tag: "reduced",
                reduced: true
            }
        ];
    }

    function test_locked_from_the_power_menus_look_it_settles_to_rest(data) {
        K.Motion.reduced = data.reduced;
        lock.phase = "desktop";

        lock.lockFrom({
            wake: 1,
            dim: 1,
            lift: 1,
            dock: 0,
            push: 1,
            barred: 0,
            windows: 0,
            clock: 1,
            kicker: 0,
            barTime: 0,
            around: 0
        });

        compare(lock.playing, "settling");
        compare(lock.n.windows, 0);
        suite.playOut();
        compare(lock.phase, "rest");
        compare(lock.n.wake, 0);
        compare(lock.n.kicker, 1);
        compare(lock.n.windows, 0);
    }

    function test_locking_still_goes_straight_to_rest() {
        lock.lockIn(true);

        compare(lock.playing, "");
        compare(lock.phase, "rest");
    }

    function test_reduce_motion_plays_its_own_moves_to_the_same_ends() {
        K.Motion.reduced = true;

        lock.wake("r");
        suite.playOut();
        compare(lock.phase, "awake");

        lock.unlock(false);
        suite.playOut();
        compare(lock.phase, "desktop");
    }

    function test_a_picture_that_never_arrives_leaves_the_lock_whole() {
        ignoreWarning(new RegExp("Cannot open: .*no-such-picture"));
        lock.picture = Qt.resolvedUrl("no-such-picture.png");

        lock.wake("w");
        suite.playOut();

        verify(lock.field.visible);
        verify(lock.field.activeFocus);
        compare(lock.tint, "");
        keyClick(Qt.Key_Return);
        compare(submitted.count, 1);
    }

    // The roles a schemed field reads that `Look.schemed` must give it.
    function test_a_scheme_gives_every_role_the_field_reads() {
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl("../../qml/KubaOS/Components/Field.qml"), false);
        request.send();
        const read = [...new Set(request.responseText.match(/\bc\.[a-z_]+/g).map(each => each.slice(2)))];
        verify(read.length > 0);
        const schemed = K.Look.schemed({
            // design-allow(colour): a test's fixture, not a design value.
            primary: "#123456"
        });
        for (const role of read)
            verify(schemed[role] !== undefined, `${role} is missing from a scheme`);
    }

    function test_an_awake_lock_s_field_draws_in_the_lock_s_scheme() {
        const scheme = {
            // design-allow(colour): a test's fixture, not a design value.
            primary: "#123456",
            // design-allow(colour): a test's fixture, not a design value.
            on_surface: "#abcdef",
            // design-allow(colour): a test's fixture, not a design value.
            on_surface_variant: "#fedcba",
            // design-allow(colour): a test's fixture, not a design value.
            outline: "#654321"
        };
        pictured.scheme = scheme;
        pictured.phase = "awake";

        compare(pictured.field.scheme, scheme);
        verify(Qt.colorEqual(pictured.field.c.primary, scheme.primary));
        verify(Qt.colorEqual(pictured.field.c.outline, scheme.outline));
        verify(Qt.colorEqual(pictured.field.valueColor, scheme.on_surface));
        pictured.scheme = {};
        pictured.phase = "rest";
    }

    function test_the_picture_alone_reads_no_tint_until_the_clock_shows() {
        lock.picture = Qt.resolvedUrl("../../branding/png/kubaos-horizontal.png");
        lock.phase = "picture";
        wait(300);
        compare(lock.tint, "", "the picture alone read a tint for a clock it doesn't draw");

        lock.phase = "rest";
        tryVerify(() => lock.tint !== "", 5000);
    }

    function test_the_lock_draws_its_clock_pixel_for_pixel_and_a_picture_of_it_smoothly() {
        verify(suite.clockOf(lock) !== null);
        verify(!suite.clockOf(lock).layer.smooth);
        verify(suite.clockOf(pictured).layer.smooth);
    }
}
