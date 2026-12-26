import QtQuick
import QtTest
import Quickshell
import Quickshell.Hyprland
import qs.services
import "../../config/quickshell/modules/bar"
import "../../config/quickshell/services/occupied.js" as Occupied

// The bar's workspaces over the stand-in's: 1, 2 (shown) and 3 in the screen's own group, 11 and
// 12 in the group named Desk. The last of a group, empty and hidden, is its `+`. Entries that leave
// together all shrink out and go, and a named group's name follows its first workspace. A cell is
// clicked, carried, given up and right-clicked, each the same after the others.
TestCase {
    id: suite

    name: "Workspaces"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    // design-allow(size): a test's fixture, not a design value.
    height: 300
    visible: true

    // The stand-in's workspaces as it starts, put back after each test.
    property var start: null

    ShellScreen {
        id: headless
    }

    Workspaces {
        id: pill

        screen: headless
    }

    // A second screen, standing at desk position 1.
    HyprlandMonitor {
        id: external

        name: "DP-1"
    }

    SignalSpy {
        id: chosen

        target: pill
        signalName: "chosen"
    }

    SignalSpy {
        id: carried

        target: pill
        signalName: "carried"
    }

    SignalSpy {
        id: renamed

        target: pill
        signalName: "renamed"
    }

    // The stand-in with workspaces `ids`, the second of them shown.
    function keep(ids) {
        Hyprland.spaces = ids.map(n => ({
                    id: n,
                    name: `${n}`,
                    monitor: Hyprland.monitor,
                    active: n === 2,
                    focused: n === 2,
                    urgent: false,
                    hasFullscreen: false
                }));
    }

    function find(item, test) {
        if (test(item))
            return item;
        for (const kid of item.children) {
            const hit = find(kid, test);
            if (hit)
                return hit;
        }
        return null;
    }

    // The entries the pill draws, in order, leaving ones included.
    function slots() {
        const repeater = find(pill, it => typeof it.itemAt === "function" && it.model !== undefined);
        const items = [];
        for (let i = 0; i < repeater.count; i++)
            items.push(repeater.itemAt(i));
        return items;
    }

    function keys() {
        return slots().map(slot => slot.key);
    }

    function slot(key) {
        return slots().find(each => each.key === key);
    }

    // The middle of the entry of `key`, in the pill's pixels.
    function middle(key) {
        const item = slot(key);
        return item.mapToItem(pill, item.width / 2, item.height / 2);
    }

    // Presses the cell of `key`, carries it in steps to `to`, a point of the pill's, and lets go.
    function carry(key, to) {
        const from = middle(key);
        mousePress(pill, from.x, from.y);
        for (let step = 1; step <= 8; step++)
            mouseMove(pill, from.x + (to.x - from.x) * step / 8, from.y + (to.y - from.y) * step / 8, -1, Qt.LeftButton);
        verify(pill.carrying, "the press lifted the workspace");
        mouseRelease(pill, to.x, to.y);
    }

    // Opens the menu of the cell of `key` and gives back its words, a separator as "-".
    function menuOf(key) {
        // The `+`s and a group's name take their room only once the pointer is on the workspaces.
        mouseMove(pill, 1, pill.height / 2);
        tryCompare(pill, "extras", 1);
        const at = middle(key);
        mouseClick(pill, at.x, at.y, Qt.RightButton);
        tryVerify(() => pill.menuOn !== null);
        return pill.rows.map(row => row.entry.separator ? "-" : row.entry.heading ?? row.entry.text);
    }

    function initTestCase() {
        suite.start = Hyprland.spaces;
    }

    function cleanup() {
        pill.closeMenu();
        pill.renaming = -1;
        Panels.current = "";
        Hypr.asked = [];
        chosen.clear();
        carried.clear();
        renamed.clear();
        Hyprland.others = [];
        tryVerify(() => !pill.carrying);
        Hyprland.spaces = suite.start;
        tryVerify(() => slots().length === 8 && slots().every(slot => !slot.leaving));
    }

    function test_entries_leaving_together_all_go() {
        compare(keys(), ["1", "2", "plus0", "gap1", "label1", "11", "plus1", "end1"]);

        keep([1, 2]);

        tryVerify(() => keys().join(",") === "1,2", 5000, `still drawn: ${keys()}`);
    }

    function test_a_named_group_goes_to_its_first_workspace_after_the_old_one_is_gone() {
        keep([1, 2, 3, 12]);

        const label = slots().find(slot => slot.kind === "label");
        compare(label.workspace, 12);
    }

    function test_the_hidden_empty_last_of_a_group_is_its_plus() {
        // The stand-in's third window is on its fourth workspace.
        keep([1, 2, 3, 4, 5]);

        tryVerify(() => keys().join(",") === "1,2,3,4,plus0");
        compare(slots()[4].workspace, 5);
    }

    function test_the_room_the_bar_fits_holds_no_plus_and_no_name() {
        keep([1, 2, 3]);

        tryCompare(pill, "restWidth", 2 * pill.cell);
    }

    function test_a_click_shows_the_workspace() {
        const at = middle("1");
        mouseClick(pill, at.x, at.y);

        compare(chosen.count, 1);
        compare(chosen.signalArguments[0][0], 1);
    }

    function test_a_workspace_let_go_on_the_next_place_is_carried_there() {
        carry("1", middle("2"));

        compare(carried.count, 1);
        compare([0, 1, 2].map(at => carried.signalArguments[0][at]), [1, 0, 2]);
        compare(Hypr.asked, ['dot.workspaces.carry(1, 0, 2, "HEADLESS-1")']);
        compare(chosen.count, 0, "the release is no click");
        tryVerify(() => !pill.carrying);
    }

    function test_a_carry_let_go_off_the_bar_is_given_up() {
        carry("1", Qt.point(middle("2").x, pill.height + pill.cell * 3));

        tryVerify(() => !pill.carrying);
        compare(carried.count, 0);
        compare(Hypr.asked, []);
    }

    function test_esc_gives_a_carry_up() {
        const from = middle("1");
        const to = middle("2");
        mousePress(pill, from.x, from.y);
        for (let step = 1; step <= 8; step++)
            mouseMove(pill, from.x + (to.x - from.x) * step / 8, from.y, -1, Qt.LeftButton);
        verify(pill.carrying);
        keyClick(Qt.Key_Escape);
        mouseRelease(pill, to.x, to.y);

        tryVerify(() => !pill.carrying);
        compare(carried.count, 0);
        compare(chosen.count, 0);
    }

    function test_a_cell_carried_then_right_clicked_then_clicked_does_each() {
        carry("1", Qt.point(middle("2").x, pill.height + pill.cell * 3));
        tryVerify(() => !pill.carrying);

        compare(menuOf("1"), ["Workspace 1", "Move to group", "Close all windows", "Delete workspace", "-", "This group", "Rename", "Move to screen", "Delete group"]);
        compare(pill.marked, 1);
        compare(Panels.current, "workspaces");
        pill.closeMenu();

        const at = middle("1");
        mouseClick(pill, at.x, at.y);
        compare(chosen.count, 1);
    }

    function test_a_groups_plus_opens_the_groups_menu_alone() {
        compare(menuOf("plus1"), ["Desk", "Rename", "Move to screen", "Delete group"]);
        compare(pill.marked, 0);
        verify(pill.rows[1].entry.enabled, "a borrowed group with a name can be renamed");
    }

    function test_the_screens_own_group_cannot_be_renamed() {
        menuOf("plus0");

        compare(pill.rows[0].entry.heading, "Group 1");
        compare(pill.rows[1].entry.enabled, false);
    }

    function test_move_to_group_lists_the_others_and_moves_the_workspace_there() {
        menuOf("1");
        pill.rows[1].act();
        compare(pill.rows.map(row => row.entry.separator ? "-" : row.entry.text), ["Back", "-", "Desk"]);

        pill.rows[2].act();
        compare(Hypr.asked, ['dot.workspaces.move_to_group(1, 1, "HEADLESS-1")']);
    }

    // What the open menu's Move to screen lists, and whether it can be taken.
    function screens(key) {
        menuOf(key);
        const row = pill.rows.find(each => each.entry.text === "Move to screen");
        if (row.entry.enabled === false)
            return null;
        row.act();
        return pill.rows.slice(2).map(each => each.entry.text);
    }

    function test_the_screens_own_group_on_its_one_screen_has_nowhere_to_move() {
        compare(screens("plus0"), null);
    }

    function test_the_screens_own_group_moves_to_the_other_screen_alone() {
        Hyprland.others = [external];

        compare(screens("plus0"), ["External 1"]);
        pill.rows[2].act();
        compare(Hypr.asked, ['dot.workspaces.move_group_to_monitor(0, "DP-1")']);
    }

    function test_a_borrowed_group_moves_to_any_screen_this_one_too() {
        Hyprland.others = [external];

        compare(screens("plus1"), ["Laptop", "External 1"]);
    }

    function test_a_groups_menu_opens_under_its_name() {
        menuOf("label1");
        const name = slot("label1").mapToItem(pill.windowItem, 0, 0);

        compare(pill.menuX, name.x);
    }

    function test_a_name_typed_over_and_kept_is_renamed() {
        pill.renaming = 1;
        tryVerify(() => keys().includes("label1"));
        keyClick(Qt.Key_W);
        keyClick(Qt.Key_O);
        keyClick(Qt.Key_Return);

        compare(renamed.count, 1);
        compare(renamed.signalArguments[0][0], 1);
        compare(renamed.signalArguments[0][1], "wo");
        compare(pill.renaming, -1);
    }

    function test_a_name_typed_over_and_given_up_stays() {
        pill.renaming = 1;
        keyClick(Qt.Key_W);
        keyClick(Qt.Key_Escape);

        compare(renamed.count, 0);
        compare(pill.renaming, -1);
    }

    function test_a_pinned_window_holds_no_workspace() {
        const windows = [
            {
                workspace: {
                    id: 3
                },
                lastIpcObject: {
                    pinned: false
                }
            },
            {
                workspace: {
                    id: 5
                },
                lastIpcObject: {
                    pinned: true
                }
            },
            {
                workspace: {
                    id: 1
                },
                lastIpcObject: {}
            },
            {
                workspace: null,
                lastIpcObject: {}
            }
        ];

        compare(Occupied.ids(windows), ",1,3,");
    }
}
