import QtQuick
import QtTest
import KubaOS.Components as K
import "../../config/quickshell/modules/controlcenter"

// The Keyboard tab's layouts taken with the pointer alone: a pressed row is the one the toolbar
// acts on, and the tab opens with nothing lit.
TestCase {
    id: suite

    name: "KeyboardList"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    // design-allow(size): a test's fixture, not a design value.
    height: 500
    visible: true

    Loader {
        id: loader

        anchors.fill: parent
        active: false
        sourceComponent: KeyboardList {}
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

    function rows() {
        return find(loader.item, it => typeof it.itemAtIndex === "function" && it.model !== undefined);
    }

    function button(label) {
        return find(loader.item, it => it.label === label && it.icon !== undefined);
    }

    // The well round the rows, whose edge lights for the keyboard.
    function well() {
        let item = rows().parent;
        while (item && item.focused === undefined)
            item = item.parent;
        return item;
    }

    function lit(row) {
        return row.selected || row.pointed;
    }

    function init() {
        loader.active = true;
        tryCompare(loader.item, "layouts", ["us", "de"]);
        tryCompare(rows(), "count", 2);
        tryCompare(loader.item, "settling", false);
    }

    function cleanup() {
        loader.active = false;
    }

    function test_the_tab_opens_with_nothing_lit() {
        const list = rows();

        compare(loader.item.selected, -1);
        for (let i = 0; i < list.count; i++)
            verify(!lit(list.itemAtIndex(i)), `row ${i} is lit`);
        verify(!button("Remove").enabled);
        verify(!button("Move up").enabled);
        verify(!well().focused);
    }

    function test_a_pressed_row_is_the_one_the_toolbar_removes() {
        const list = rows();
        const german = list.itemAtIndex(1);

        mouseClick(german);

        compare(loader.item.selected, 1);
        verify(lit(german));
        verify(!lit(list.itemAtIndex(0)));
        verify(button("Remove").enabled);
        verify(button("Move up").enabled);
        // A press lights the row, not the well's edge: that is the keyboard's.
        verify(list.activeFocus);
        verify(!well().focused);
        tryCompare(loader.item, "settling", false);

        mouseClick(button("Remove"));

        const change = findChild(loader.item, "change");
        verify(change, "no change was asked for");
        compare(change.command, ["kubaos", "keyboard", "remove", "de"]);
    }

    function test_a_key_after_a_press_lights_the_well_s_edge() {
        const list = rows();

        mouseClick(list.itemAtIndex(1));
        compare(list.currentIndex, 1);
        verify(!well().focused);

        keyClick(Qt.Key_Up);

        compare(loader.item.selected, 0);
        verify(list.itemAtIndex(0).selected);
        verify(well().focused);
    }
}
