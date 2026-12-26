import QtQuick
import QtTest
import KubaOS.Components as K
import Quickshell.Hyprland
import qs.services
import qs.modules.overview
import "../../config/quickshell/modules/overview/overview.js" as Model

// The Overview itself (`modules/overview/Overview.qml`) and its delete slot, on a desk given as
// Hyprland would give it: one screen, DP-2, its group's workspaces 21 to 24 and the empty 25 it
// keeps. The test answers for Hyprland by giving the desk again as Hyprland leaves it after each
// ask, a pinned window left where it was, a window opening mid-wait, a delete that shifts the
// workspaces after it down; what the Overview asks is read from the Hypr stand-in.
TestCase {
    id: suite

    name: "OverviewLive"

    readonly property var m: Overview.m
    readonly property var dp2: ({
            name: "DP-2",
            x: 0,
            y: 0,
            // design-allow(size): a test's fixture, not a design value.
            width: 2560,
            // design-allow(size): a test's fixture, not a design value.
            height: 1440,
            own: 2,
            primary: true,
            dpr: 1
        })

    HyprlandMonitor {
        id: monitor

        name: "DP-2"
    }

    function area() {
        return Model.tilingArea(suite.dp2.width, suite.dp2.height, suite.m);
    }

    // A window on workspace `space`, at `rect` on its desktop.
    function win(address, space, rect, extra) {
        return Object.assign({
            address,
            space,
            x: rect.x,
            y: K.Tokens.size.bar + rect.y,
            w: rect.w,
            h: rect.h,
            floating: false,
            title: address,
            app: address
        }, extra ?? {});
    }

    // The desk with `windows` on workspaces `ids`, 21 shown.
    function given(windows, ids) {
        return {
            screens: [suite.dp2],
            workspaces: ids.map(id => ({
                        id,
                        screen: "DP-2"
                    })),
            windows,
            shown: {
                "DP-2": 21
            },
            focused: "DP-2",
            names: ({})
        };
    }

    // The editor and the terminal on 21, the pull requests on 22, the game on 23, the files on 24,
    // and the empty 25 the group keeps; `more` windows besides.
    function everyday(more) {
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        return suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("pr", 22, suite.area()), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area())].concat(more ?? []), [21, 22, 23, 24, 25]);
    }

    function keyOf(id) {
        return Model.keyOfId(Overview.desk, id);
    }

    function middle(box) {
        return Qt.point(box.x + box.w / 2, box.y + box.h / 2);
    }

    function boxOf(key) {
        return Model.worldBox(Overview.views, {
            kind: "space",
            space: key
        });
    }

    function liftSpace(id) {
        const key = suite.keyOf(id);
        Overview.liftSpace(key, suite.middle(suite.boxOf(key)));
    }

    function liftWindow(address) {
        const window = Overview.desk.windows[address];
        const box = suite.boxOf(window.space);
        const rect = Overview.tiles[window.space][address];
        Overview.liftWindow(address, Qt.point(box.x + (rect.x + rect.w / 2) * box.s, box.y + (rect.y + rect.h / 2) * box.s));
    }

    // The pointer where `target` is proposed.
    function over(target) {
        const at = Model.pointOf(Overview.desk, Overview.views, Overview.carry, target, suite.m, "DP-2");
        Overview.moveTo(Qt.point(at.x, at.y));
    }

    // What is carried let go in the delete slot.
    function intoSlot() {
        Overview.moveTo(suite.middle(Model.slotBox(Model.viewOf(Overview.views, "DP-2"), null, suite.m)));
        Overview.drop(false);
    }

    function asked(prefix) {
        return Hypr.asked.filter(each => each.startsWith(`dot.workspaces.${prefix}`));
    }

    function open(desk) {
        Hyprland.others = [monitor];
        Hypr.asked = [];
        Hypr.went = [];
        Overview.answers = true;
        Overview.given = desk;
        Overview.show();
        tryCompare(Overview, "open", true);
    }

    function cleanup() {
        if (Overview.open)
            Overview.hide("", "", null);
        tryCompare(Overview, "reading", null, 3000);
        Overview.answers = false;
        Overview.given = null;
        Hyprland.others = [];
        Panels.current = "";
    }

    function test_a_window_that_opens_on_a_waiting_workspace_stays_open() {
        suite.open(suite.everyday());
        suite.liftSpace(22);
        suite.intoSlot();
        // An app started earlier maps its window on 22 while it waits; Hyprland's events read again.
        Overview.given = suite.everyday([suite.win("late", 22, suite.area())]);
        wait(K.Tokens.duration.medium);
        Overview.key("Escape", false);
        compare(suite.asked("delete_workspace"), [], "the workspace stays, holding the window that came");
        compare(suite.asked("close_window"), ['dot.workspaces.close_window("0xpr")'], "only what was on it when it was let go closes");
    }

    function test_a_pinned_window_and_a_hidden_tab_are_on_no_workspace() {
        // Picture in picture, pinned, is on every workspace and on none; a tab of a group not
        // shown is no window of its own. Neither is drawn, nor keeps a workspace from its delete,
        // as the Lua's count leaves them out.
        suite.open(suite.everyday([suite.win("pip", 22, suite.area(), {
                pinned: true
            }), suite.win("tab", 23, suite.area(), {
                hidden: true
            })]));
        verify(Overview.desk.windows.pip === undefined, "the pinned window is drawn nowhere");
        verify(Overview.desk.windows.tab === undefined, "the hidden tab is drawn nowhere");
        compare(Overview.desk.spaces[suite.keyOf(22)].windows, ["pr"]);
        compare(Overview.desk.spaces[suite.keyOf(23)].windows, ["game"]);
        suite.liftSpace(22);
        suite.intoSlot();
        compare(Overview.pending.taken.windows, ["pr"], "what the delete closes is the pull requests alone");
        Overview.key("Escape", false);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")']);
        compare(suite.asked("close_window"), []);
    }

    function test_a_drop_after_a_delete_waits_for_hyprland_and_goes_where_it_numbers_it() {
        suite.open(suite.everyday());
        const files = suite.keyOf(24);
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        suite.over({
            kind: "space",
            space: files
        });
        Overview.drop(false);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")'], "the waiting workspace goes first");
        compare(suite.asked("move_window_to"), [], "nothing is moved on a guess of how Hyprland numbers the rest");
        // Hyprland closes the pull requests and moves the game and the files down a place.
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 22, suite.area()), suite.win("files", 23, suite.area())], [21, 22, 23, 24]);
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        verify(suite.asked("move_window_to")[0].startsWith('dot.workspaces.move_window_to("0xcode", 23'), suite.asked("move_window_to")[0]);
    }

    function test_a_workspace_whose_app_quit_by_itself_leaves_the_others_where_they_are() {
        suite.open(suite.everyday());
        const files = suite.keyOf(24);
        suite.liftSpace(22);
        suite.intoSlot();
        // Its app quits while it waits: Hyprland drops 22 and shifts nothing.
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area())], [21, 23, 24, 25]);
        wait(K.Tokens.duration.medium);
        suite.liftWindow("code");
        suite.over({
            kind: "space",
            space: files
        });
        Overview.drop(false);
        compare(suite.asked("delete_workspace"), [], "nothing is left to delete");
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        verify(suite.asked("move_window_to")[0].startsWith('dot.workspaces.move_window_to("0xcode", 24'), suite.asked("move_window_to")[0]);
    }

    function test_a_new_workspace_after_a_delete_is_the_place_after_the_last_hyprland_leaves() {
        suite.open(suite.everyday());
        suite.liftSpace(23);
        suite.intoSlot();
        Overview.newSpace(2);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(23, "DP-2")']);
        wait(K.Tokens.duration.short);
        compare(Hypr.went, [], "no workspace is shown before Hyprland has answered the delete");
        // The game closes and the files move down to 23; Hyprland keeps 24 empty after them.
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("pr", 22, suite.area()), suite.win("files", 23, suite.area())], [21, 22, 23, 24]);
        tryVerify(() => Hypr.went.length === 1, 2000);
        compare(Hypr.went[0], {
            monitor: "DP-2",
            id: 24
        });
    }

    function test_an_app_that_refuses_to_close_comes_back_as_hyprland_has_it() {
        suite.open(suite.everyday());
        suite.liftWindow("pr");
        suite.intoSlot();
        Overview.confirmPending();
        compare(suite.asked("close_window"), ['dot.workspaces.close_window("0xpr")']);
        // It asks to save its work inside its own window: Hyprland changes nothing.
        tryCompare(Overview, "reading", null, 3000);
        verify(Overview.desk.windows.pr !== undefined, "the window still open is still drawn");
        compare(Overview.desk.windows.pr.space, suite.keyOf(22));
        verify(Overview.desk.spaces[suite.keyOf(22)].windows.includes("pr"));
    }

    function test_a_deleted_workspace_s_key_goes_to_no_live_one() {
        suite.open(suite.everyday());
        const game = suite.keyOf(23);
        suite.liftSpace(22);
        suite.intoSlot();
        Overview.confirmPending();
        // Hyprland moves the game onto 22 at once; the pull requests unmap a little later.
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        const rest = [suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 22, suite.area()), suite.win("files", 23, suite.area())];
        Overview.given = suite.given([suite.win("pr", 22, suite.area())].concat(rest), [21, 22, 23, 24]);
        wait(K.Tokens.duration.medium + K.Tokens.duration.micro);
        verify(Overview.desk.windows.game !== undefined, "the game is still drawn once the deleted one has shrunk away");
        verify(Model.groupOfKey(Overview.desk, Overview.desk.windows.game.space) !== null);
        Overview.given = suite.given(rest, [21, 22, 23, 24]);
        tryCompare(Overview, "reading", null, 3000);
        compare(suite.keyOf(22), game, "the game's workspace keeps its key");
        verify(Overview.desk.spaces[game].windows.includes("game"));
    }

    function test_an_empty_waiting_workspace_keeps_its_place_out_of_the_grid() {
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        suite.open(suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 23, suite.area())], [21, 22, 23, 24]));
        suite.liftSpace(22);
        suite.intoSlot();
        const waiting = Overview.pending.id;
        // A window closes elsewhere and Hyprland is read again.
        Overview.given = suite.given([suite.win("code", 21, suite.area()), suite.win("game", 23, suite.area())], [21, 22, 23, 24]);
        wait(K.Tokens.duration.medium);
        verify(Overview.pending !== null);
        compare(Overview.pending.id, waiting);
        compare(suite.keyOf(22), null, "the empty 22 is not drawn in the grid while it waits");
    }

    function test_taking_the_shown_workspace_back_out_shows_it_again() {
        suite.open(suite.everyday());
        const shown = suite.keyOf(21);
        suite.liftSpace(21);
        suite.intoSlot();
        verify(Overview.desk.shown["DP-2"] !== shown);
        Overview.pickUp(suite.middle(Model.slotBox(Model.viewOf(Overview.views, "DP-2"), Overview.pendingShape(), suite.m)));
        Overview.drop(true);
        compare(Overview.desk.shown["DP-2"], shown);
    }

    function test_the_selection_leaves_a_workspace_gone_into_the_slot() {
        suite.open(suite.everyday());
        compare(Overview.selected, suite.keyOf(21));
        suite.liftSpace(21);
        suite.intoSlot();
        verify(Model.groupOfKey(Overview.desk, Overview.selected) !== null, "the selection is on the grid");
        Overview.key("Right", false);
        Overview.key("Right", false);
        verify(Model.groupOfKey(Overview.desk, Overview.selected) !== null);
    }

    function test_opening_it_closes_an_open_panel() {
        Panels.current = "powermenu";
        suite.open(suite.everyday());
        compare(Panels.current, "");
    }
}
