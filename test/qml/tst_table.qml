import QtQuick
import QtTest
import KubaOS.Components as K

// A table is one stop for Tab: the keys move over its rows, wrapping round, and Enter picks one.
TestCase {
    id: suite

    name: "Table"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 300

    property list<int> taken: []

    K.Table {
        id: table

        // design-allow(size): a test's fixture, not a design value.
        width: 300
        columns: [
            {
                title: "Name",
                weight: 1
            }
        ]
        rows: ["one", "two", "three"].map(name => ({
                    cells: [name],
                    selected: name === "two"
                }))
        onActivated: index => suite.taken.push(index)
    }

    Item {
        id: elsewhere
    }

    function init(): void {
        elsewhere.forceActiveFocus();
        suite.taken = [];
        table.forceActiveFocus();
    }

    function test_the_keyboard_lands_on_the_picked_row(): void {
        compare(table.currentIndex, 1);
    }

    function test_the_keys_wrap_round_and_reach_the_ends(): void {
        keyClick(Qt.Key_Down);
        compare(table.currentIndex, 2);
        keyClick(Qt.Key_J);
        compare(table.currentIndex, 0);
        keyClick(Qt.Key_P, Qt.ControlModifier);
        compare(table.currentIndex, 2);
        keyClick(Qt.Key_Home);
        compare(table.currentIndex, 0);
        keyClick(Qt.Key_End);
        compare(table.currentIndex, 2);
    }

    function test_enter_picks_the_row(): void {
        keyClick(Qt.Key_Return);

        compare(suite.taken.length, 1);
        compare(suite.taken[0], 1);
        verify(!table.keyDown);
    }

    function test_leaving_takes_the_keyboard_off_its_rows(): void {
        elsewhere.forceActiveFocus();

        compare(table.currentIndex, -1);
    }
}
