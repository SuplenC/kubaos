import QtQuick
import QtTest
import KubaOS.Components as K

// An order list keeps the order it was moved to while its owner hands it back, and lays out any
// other `items` afresh: a move echoed keeps the rows and the keyboard where they are, and items
// changed after a move or a toggle are shown in their own order and with their own switches.
TestCase {
    id: suite

    name: "OrderList"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 600
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 600

    Component {
        id: listComponent

        K.OrderList {
            width: suite.width
        }
    }

    function engines() {
        return [
            {
                name: "Google",
                on: true
            },
            {
                name: "Bing",
                on: true
            },
            {
                name: "DuckDuckGo",
                on: false
            }
        ];
    }

    // The rows' names top to bottom, as laid out.
    function shown(list) {
        const rows = [];
        for (const child of list.children)
            if (child.place !== undefined)
                rows.push({
                    y: child.y,
                    name: list.things[child.index].name
                });
        return rows.sort((a, b) => a.y - b.y).map(row => row.name);
    }

    // The row showing `name`.
    function row(list, name) {
        for (const child of list.children)
            if (child.place !== undefined && list.things[child.index].name === name)
                return child;
        return null;
    }

    function made(items) {
        const list = createTemporaryObject(listComponent, suite, {
            items: items
        });
        verify(list);
        tryVerify(() => list.implicitHeight > 0 && shown(list).length === items.length);
        return list;
    }

    function test_a_move_handed_back_keeps_the_rows_and_the_keyboard() {
        const list = made(engines());
        const google = row(list, "Google");
        google.forceActiveFocus();
        let told = null;
        list.moved.connect((from, to) => told = [from, to]);

        keyClick(Qt.Key_Down, Qt.AltModifier);
        compare(told, [0, 1]);
        const things = list.things;
        const items = engines();
        list.items = [items[1], items[0], items[2]];

        compare(list.things, things, "the rows are the ones it had");
        tryVerify(() => shown(list).join() === "Bing,Google,DuckDuckGo");
        verify(row(list, "Google").activeFocus, "the keyboard stays on the moved row");
    }

    function test_items_changed_after_a_move_are_laid_out_in_their_own_order() {
        const list = made(engines());
        list.move(0, 1);
        tryVerify(() => shown(list).join() === "Bing,Google,DuckDuckGo");

        list.items = engines().concat([
            {
                name: "Brave",
                on: true
            }
        ]);

        tryVerify(() => shown(list).join() === "Google,Bing,DuckDuckGo,Brave");
        compare(list.places, [0, 1, 2, 3]);
    }

    function test_items_changed_after_a_toggle_take_their_own_switches() {
        const list = made(engines());
        list.ons = list.ons.map((on, i) => i === 2 ? true : on);

        const items = engines();
        items[0].on = false;
        list.items = items;

        compare(list.ons, [false, true, false]);
    }

    function test_tab_goes_top_to_bottom_by_place_after_a_move() {
        const list = made(engines());
        list.move(0, 1);
        tryVerify(() => shown(list).join() === "Bing,Google,DuckDuckGo");
        const bing = row(list, "Bing");
        bing.forceActiveFocus();

        keyClick(Qt.Key_Tab);
        verify(bing.toggle.activeFocus, "the top row's switch comes after it");
        keyClick(Qt.Key_Tab);
        verify(row(list, "Google").activeFocus, "then the row under it");
        keyClick(Qt.Key_Backtab);
        verify(bing.toggle.activeFocus, "and back");
    }
}
