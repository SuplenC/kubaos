import QtQuick
import QtTest
import KubaOS.Components as K

// What stands under the lock's clock (what rings): where it stands, its buttons' presses, which
// wake nothing, and its place beside the field for Tab, with the lock's own keys kept.
TestCase {
    id: suite

    name: "LockNotice"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 960
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 600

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
        notice: K.Row {
            id: notice

            implicitHeight: stop.implicitHeight
            gap: K.Tokens.space.s8

            K.Button {
                id: snooze

                text: "Snooze 10 min"
                kind: "Tonal"
                size: "Sm"
            }

            K.Button {
                id: stop

                text: "Stop"
                size: "Sm"
            }
        }
    }

    SignalSpy {
        id: stopped

        target: stop
        signalName: "activated"
    }

    function playOut(): void {
        lock.seek(1e9);
        compare(lock.playing, "");
    }

    function card(): Item {
        return notice.parent.parent;
    }

    function awake(): void {
        lock.wake("");
        suite.playOut();
        verify(lock.field.activeFocus);
    }

    function init() {
        lock.seek(1e9);
        lock.opening = false;
        lock.phase = "rest";
        lock.field.text = "";
        lock.notice = notice;
        lock.forceActiveFocus();
        stopped.clear();
    }

    function test_it_stands_under_the_clock_on_the_glass_the_panels_width() {
        const glass = suite.card();

        compare(glass.width, K.Tokens.size.panel);
        compare(glass.y, K.Look.snap(lock.wokenFoot + K.Tokens.space.s32, 1));
        compare(glass.height, stop.implicitHeight + 2 * K.Tokens.space.s8);
        compare(notice.width, K.Tokens.size.panel - 2 * K.Tokens.space.s8);
        verify(glass.visible);
    }

    function test_awake_it_rises_with_the_clock() {
        const rest = suite.card().y;

        suite.awake();

        verify(suite.card().y < rest, "it holds its place under the awake clock");
        compare(suite.card().y, K.Look.snap(lock.wokenFoot + K.Tokens.space.s32, 1));
    }

    function test_the_desktops_still_holds_none() {
        lock.phase = "desktop";

        verify(!suite.card().visible);
    }

    function test_a_press_on_its_button_answers_and_wakes_nothing() {
        mouseClick(stop);

        compare(stopped.count, 1);
        compare(lock.playing, "");
        compare(lock.phase, "rest");
    }

    function test_awake_tab_goes_round_its_buttons_and_the_field() {
        suite.awake();

        keyClick(Qt.Key_Tab);
        verify(snooze.activeFocus, "the field's next stop is the first button");
        keyClick(Qt.Key_Tab);
        verify(stop.activeFocus);
        keyClick(Qt.Key_Tab);
        verify(lock.field.activeFocus, "and round to the field");
        keyClick(Qt.Key_Backtab);
        verify(stop.activeFocus);
    }

    function test_enter_on_a_button_presses_it() {
        suite.awake();
        keyClick(Qt.Key_Tab);
        keyClick(Qt.Key_Tab);

        keyClick(Qt.Key_Return);

        compare(stopped.count, 1);
        compare(lock.phase, "awake");
    }

    function test_typing_on_a_button_goes_into_the_field() {
        suite.awake();
        keyClick(Qt.Key_Tab);

        keyClick(Qt.Key_K);

        verify(lock.field.activeFocus);
        compare(lock.field.text, "k");
    }

    function test_esc_on_a_button_goes_back_to_rest() {
        suite.awake();
        keyClick(Qt.Key_Tab);

        keyClick(Qt.Key_Escape);

        compare(lock.playing, "resting");
    }

    function test_with_nothing_shown_tab_stays_in_the_field() {
        lock.notice = null;
        suite.awake();

        keyClick(Qt.Key_Tab);

        verify(lock.field.activeFocus);
    }
}
