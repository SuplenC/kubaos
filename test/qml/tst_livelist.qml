import QtQuick
import QtTest
import KubaOS.Components as K

// A live list's rows as a scan changes them: a leaving row stays, unpressable, until it has
// faded and given its room back; an arriving one opens its room.
TestCase {
    id: suite

    name: "LiveList"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 300
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 400

    // What a row's press does at once, if anything.
    property var taken: key => undefined

    function rows(keys) {
        return keys.map(key => ({
                    key: key,
                    kind: "row"
                }));
    }

    function delegateFor(key) {
        for (const item of list.contentItem.children) {
            if (item.key === key)
                return item;
        }
        return null;
    }

    K.LiveList {
        id: list

        anchors.fill: parent
        // Room beside the list for the pointer to leave it.
        // design-allow(space): a test's fixture, not a design value.
        anchors.rightMargin: 20
        rows: suite.rows(["a", "b", "c"])

        delegate: K.LiveRow {
            required property string key
            required property string kind
            // design-allow(size): a test's fixture, not a design value.
            rowHeight: 40

            MouseArea {
                anchors.fill: parent
                onClicked: suite.taken(parent.key)
            }
        }
    }

    function init() {
        suite.taken = key => undefined;
        list.pressedKey = undefined;
        suite.away();
        list.anchors.bottomMargin = 0;
        list.currentIndex = 0;
        list.rows = suite.rows(["a", "b", "c"]);
        tryVerify(() => list.contentItem.children.filter(item => item.key !== undefined && item.visible).length === 3, 1000);
        wait(600);
    }

    function test_a_leaving_row_stays_unpressable_until_it_has_gone() {
        list.rows = suite.rows(["a", "c"]);

        tryVerify(() => delegateFor("b")?.leaving ?? false, 200, "the row is still in the view, leaving");
        const leaving = delegateFor("b");
        verify(!leaving.enabled, "a press can't land on it");
        tryVerify(() => delegateFor("b") === null || !delegateFor("b").visible, 1000);
    }

    function test_an_arriving_row_opens_its_room() {
        list.rows = suite.rows(["a", "d", "b", "c"]);

        tryVerify(() => (delegateFor("d")?.grow ?? 1) < 1, 200, "the row arrives with no room yet");
        const arriving = delegateFor("d");
        tryCompare(arriving, "grow", 1, 1000);
        tryCompare(arriving, "opacity", 1, 1500);
    }

    // The pointer off the list, which lets go of the row it was on.
    function away() {
        mouseMove(suite, suite.width - 1, 1);
        tryVerify(() => list.held() === null, 1000);
    }

    function point(key) {
        const item = delegateFor(key);
        mouseMove(item, item.width / 2, item.height / 4);
        tryVerify(() => list.held() === item, 1000, "the pointer is on the row");
    }

    // Where the row shows in the view.
    function shownAt(key) {
        return delegateFor(key).mapToItem(list, 0, 0).y;
    }

    function test_an_update_waits_while_the_pointer_is_on_a_row_it_would_move() {
        suite.point("b");
        const at = shownAt("b");

        list.rows = suite.rows(["a", "new", "b", "c"]);
        wait(600);

        verify(list.waiting);
        compare(delegateFor("new"), null, "the update hasn't shown");
        compare(shownAt("b"), at, "the row stays where it is");

        suite.away();

        tryVerify(() => delegateFor("new") !== null, 1000, "it shows once the pointer leaves");
        verify(!list.waiting);
    }

    function test_a_pressed_row_that_goes_to_the_top_moves_at_once_under_the_pointer() {
        suite.taken = key => list.rows = suite.rows([key, "a", "b"]);
        suite.point("c");

        mouseClick(delegateFor("c"));

        verify(!list.waiting);
        tryVerify(() => shownAt("c") < 40, 1000, "the row went to the top");
    }

    function test_a_pressed_row_goes_to_the_top_though_the_answer_comes_later() {
        suite.point("c");
        mouseClick(delegateFor("c"));
        suite.point("a");

        list.rows = suite.rows(["c", "a", "b"]);

        verify(!list.waiting);
    }

    function test_a_row_forgotten_with_delete_leaves_at_once() {
        suite.point("c");
        list.forceActiveFocus();
        list.currentIndex = 0;
        keyClick(Qt.Key_Delete);

        list.rows = suite.rows(["b", "c"]);

        verify(!list.waiting);
    }

    function test_a_change_from_elsewhere_still_waits_after_a_press() {
        suite.point("b");
        mouseClick(delegateFor("b"));

        list.rows = suite.rows(["a", "new", "b", "c"]);

        verify(list.waiting);
    }

    function test_an_update_shows_while_only_the_keyboard_is_on_a_row() {
        list.forceActiveFocus();
        list.currentIndex = 1;
        const at = shownAt("b");

        list.rows = suite.rows(["a", "new", "b", "c"]);

        verify(!list.waiting);
        tryVerify(() => shownAt("b") > at, 1000, "the row made room for the one above it");
        compare(list.currentIndex, 2, "the keyboard is on it still");
    }

    function test_the_row_under_the_pointer_stays_as_the_list_scrolls_with_the_rooms_above_it() {
        list.anchors.bottomMargin = 300;
        wait(50);
        list.contentY = list.originY - list.topMargin + 20;
        suite.point("b");
        const at = shownAt("b");
        let strayed = 0;

        list.rows = suite.rows(["a", "new", "b", "c", "d", "e"]);

        verify(!list.waiting);
        for (let i = 0; i < 40; i++) {
            wait(16);
            strayed = Math.max(strayed, Math.abs(shownAt("b") - at));
        }
        tryVerify(() => delegateFor("new")?.grow === 1, 1000);
        verify(strayed <= 1, `the row strayed ${strayed}`);
        list.positionViewAtBeginning();
    }

    function test_an_update_that_moves_nothing_under_the_pointer_shows() {
        suite.point("b");

        list.rows = suite.rows(["a", "b", "c", "new"]);

        tryVerify(() => delegateFor("new") !== null, 1000);
    }

    function test_the_keyboard_skips_what_isnt_a_row() {
        list.rows = [
            {
                key: "label",
                kind: "label"
            },
            ...suite.rows(["a", "b"])
        ];
        list.currentIndex = 1;

        list.step(1);
        list.step(1);

        compare(list.currentIndex, 1, "from the last row past the label, round to the first row");
    }

    function test_the_keyboard_reaches_a_disclosure_line() {
        list.rows = [
            ...suite.rows(["a"]),
            {
                key: "note",
                kind: "note"
            },
            {
                key: "show",
                kind: "disclosure"
            }
        ];
        list.currentIndex = 0;

        list.step(1);

        compare(list.currentIndex, 2, "past the note, onto the disclosure line");
    }
}
