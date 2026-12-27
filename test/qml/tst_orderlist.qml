import QtQuick
import QtTest
import KubaOS.Components as K

// An order list keeps each thing's row while `items` holds the same things: a move echoed keeps
// the rows and the keyboard where they are, and the same things reordered or switched move their
// own rows. Other things are laid out afresh. Tab goes by place, into the list at its ends too.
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

    Component {
        id: buttonComponent

        K.Button {}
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

    function test_the_same_things_changed_keep_their_rows_and_the_keyboard() {
        const list = made(engines());
        const google = row(list, "Google");
        google.forceActiveFocus();
        list.move(0, 1);
        const items = engines();
        list.items = [items[1], items[0], items[2]];

        // The owner turns DuckDuckGo on itself, then puts Google back on top.
        list.items = [items[1], items[0], Object.assign({}, items[2], {
                on: true
            })];
        compare(list.ons, [true, true, true]);
        verify(google.activeFocus, "the keyboard stays on Google's row");
        list.items = [items[0], items[1], items[2]];

        tryVerify(() => shown(list).join() === "Google,Bing,DuckDuckGo");
        compare(list.things.map(thing => thing.name), ["Google", "Bing", "DuckDuckGo"], "the rows are the ones it had");
        verify(google.activeFocus);
        keyClick(Qt.Key_Down, Qt.AltModifier);
        tryVerify(() => shown(list).join() === "Bing,Google,DuckDuckGo", 5000, "Alt+Down moves Google");
    }

    function test_the_same_things_reordered_by_the_owner_glide_to_their_places() {
        if (K.Motion.reduced)
            skip("rows jump at once with reduce motion");
        const list = made(engines());
        const google = row(list, "Google");
        const top = google.y;
        const items = engines();

        list.items = [items[1], items[0], items[2]];

        compare(google.y, top, "Google's row sets off from where it stood");
        tryVerify(() => shown(list).join() === "Bing,Google,DuckDuckGo", 5000, "and lands a place down");
    }

    function test_tab_comes_into_a_moved_list_at_its_ends_by_place() {
        const before = createTemporaryObject(buttonComponent, suite, {
            text: "Before"
        });
        const list = made(engines());
        const after = createTemporaryObject(buttonComponent, suite, {
            text: "After"
        });
        list.move(0, 2);
        tryVerify(() => shown(list).join() === "Bing,DuckDuckGo,Google");

        before.forceActiveFocus();
        keyClick(Qt.Key_Tab);
        verify(row(list, "Bing").activeFocus, "Tab comes in at the top row");
        keyClick(Qt.Key_Tab);
        keyClick(Qt.Key_Tab);
        verify(row(list, "DuckDuckGo").activeFocus, "and goes down by place");

        after.forceActiveFocus();
        keyClick(Qt.Key_Backtab);
        verify(row(list, "Google").toggle.activeFocus, "Shift+Tab comes in at the bottom row's switch");
        keyClick(Qt.Key_Backtab);
        verify(row(list, "Google").activeFocus);
        keyClick(Qt.Key_Backtab);
        verify(row(list, "DuckDuckGo").toggle.activeFocus);

        row(list, "Google").toggle.forceActiveFocus();
        keyClick(Qt.Key_Tab);
        verify(after.activeFocus, "past the bottom, out of the list");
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
