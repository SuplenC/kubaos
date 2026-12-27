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

    readonly property var dp1: ({
            name: "DP-1",
            // design-allow(size): a test's fixture, not a design value.
            x: 2560,
            y: 0,
            // design-allow(size): a test's fixture, not a design value.
            width: 2560,
            // design-allow(size): a test's fixture, not a design value.
            height: 1440,
            own: 1,
            primary: false,
            dpr: 1
        })

    HyprlandMonitor {
        id: monitor

        name: "DP-2"
    }

    HyprlandMonitor {
        id: other

        name: "DP-1"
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

    // The pointer over the middle of workspace `id`'s miniature.
    function overSpace(id) {
        Overview.moveTo(suite.middle(suite.boxOf(suite.keyOf(id))));
    }

    function open(desk) {
        Hyprland.others = [monitor, other];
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
        Session.locked = true;
        Overview.answers = false;
        Overview.given = null;
        Hyprland.others = [];
        Panels.current = "";
    }

    // Under the dark of a restart or shut down under way it doesn't open, as its keys would move
    // windows nobody sees.
    function test_it_doesnt_open_while_a_restart_or_shut_down_is_under_way() {
        Session.going = "poweroff";
        Overview.given = suite.everyday();

        Overview.show();
        Session.going = "";

        verify(!Overview.arriving);
        verify(!Overview.open);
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

    function test_opening_it_does_to_a_ringing_sheet_what_another_panel_does() {
        // The time-keeping sheet opened by itself for a ringing alarm: a panel opening over it
        // takes its place, so the sheet is no longer shown, which stops the ring.
        Panels.openQuietly("timekeeping");
        Panels.open("clock");
        verify(Panels.current !== "timekeeping", "another panel opening hides the sheet");
        Panels.close();
        Panels.openQuietly("timekeeping");
        suite.open(suite.everyday());
        verify(Panels.current !== "timekeeping", "so does the Overview opening");
        compare(Panels.quiet, false);
    }

    function test_opening_it_closes_an_open_panel() {
        Panels.current = "powermenu";
        suite.open(suite.everyday());
        compare(Panels.current, "");
    }

    function test_a_window_a_held_drop_drew_on_a_workspace_is_not_closed_with_it() {
        // The pointer drops "solo", alone on 21, on the game while the pull requests' delete is
        // unanswered; the game goes into the slot before Hyprland answers. Hyprland never moved
        // "solo", so the game's delete closes the game alone.
        suite.open(suite.given([suite.win("solo", 21, suite.area()), suite.win("pr", 22, suite.area()), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area())], [21, 22, 23, 24, 25]));
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("solo");
        suite.overSpace(23);
        Overview.drop(false);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")']);
        const game = Overview.desk.windows.game.space;
        Overview.liftSpace(game, suite.middle(suite.boxOf(game)));
        suite.intoSlot();
        compare(Overview.pending.taken.windows, ["game"], "what the game's delete closes is what Hyprland has on it");
        // Hyprland closes the pull requests and moves the game and the files down a place.
        Overview.given = suite.given([suite.win("solo", 21, suite.area()), suite.win("game", 22, suite.area()), suite.win("files", 23, suite.area())], [21, 22, 23, 24]);
        tryCompare(Overview, "reading", null, 3000);
        Overview.key("Escape", false);
        compare(suite.asked("close_window"), [], "solo stays open");
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")', 'dot.workspaces.delete_workspace(22, "DP-2")'], "the game's workspace goes, where Hyprland has it");
    }

    function test_a_drop_after_an_empty_workspace_s_delete_waits_for_hyprland() {
        // The shown 22 is empty; its delete closes nothing, so only Hyprland's answer ends the wait.
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        const desk = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area())], [21, 22, 23, 24, 25]);
        desk.shown = {
            "DP-2": 22
        };
        suite.open(desk);
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        suite.overSpace(24);
        Overview.drop(false);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")']);
        wait(K.Tokens.duration.short);
        compare(suite.asked("move_window_to"), [], "nothing is moved before Hyprland has answered");
        const after = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 22, suite.area()), suite.win("files", 23, suite.area())], [21, 22, 23, 24]);
        after.shown = {
            "DP-2": 22
        };
        Overview.given = after;
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        verify(suite.asked("move_window_to")[0].startsWith('dot.workspaces.move_window_to("0xcode", 23'), suite.asked("move_window_to")[0]);
    }

    function test_a_drop_on_the_empty_workspace_a_delete_renumbers_lands_there() {
        // 23, empty and shown, is the place after 22; 22's delete makes it 22.
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        const desk = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("pr", 22, suite.area())], [21, 22, 23]);
        desk.shown = {
            "DP-2": 23
        };
        suite.open(desk);
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("term");
        suite.overSpace(23);
        Overview.drop(false);
        compare(suite.asked("move_window_to"), []);
        const after = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second)], [21, 22]);
        after.shown = {
            "DP-2": 22
        };
        Overview.given = after;
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        verify(suite.asked("move_window_to")[0].startsWith('dot.workspaces.move_window_to("0xterm", 22'), suite.asked("move_window_to")[0]);
    }

    function test_a_drop_on_a_group_s_stand_in_lands_on_the_workspace_hyprland_keeps() {
        // DP-1's group has the docs alone on 11; in the slot, an empty stand-in takes its place,
        // and Hyprland keeps 11, emptied.
        const desk = suite.everyday([suite.win("docs", 11, suite.area())]);
        desk.windows[desk.windows.length - 1].x += suite.dp1.x;
        desk.screens = [suite.dp2, suite.dp1];
        desk.workspaces = desk.workspaces.concat([{
                id: 11,
                screen: "DP-1"
            }]);
        desk.shown["DP-1"] = 11;
        suite.open(desk);
        suite.liftSpace(11);
        Overview.moveTo(suite.middle(Model.slotBox(Model.viewOf(Overview.views, "DP-1"), null, suite.m)));
        Overview.drop(false);
        const standIn = Model.groupOfBlock(Overview.desk, 1).keys[0];
        suite.liftWindow("files");
        Overview.moveTo(suite.middle(suite.boxOf(standIn)));
        Overview.drop(false);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(11, "DP-1")']);
        const after = suite.everyday();
        after.screens = [suite.dp2, suite.dp1];
        after.workspaces = after.workspaces.concat([{
                id: 11,
                screen: "DP-1"
            }]);
        after.shown["DP-1"] = 11;
        Overview.given = after;
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        verify(suite.asked("move_window_to")[0].startsWith('dot.workspaces.move_window_to("0xfiles", 11'), suite.asked("move_window_to")[0]);
        compare(suite.keyOf(11), standIn, "the stand-in's key goes to the workspace Hyprland kept");
    }

    function test_a_drop_on_a_group_s_slot_after_a_delete_waits_and_goes_after_its_last() {
        suite.open(suite.everyday());
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        suite.over({
            kind: "plus",
            group: 2
        });
        Overview.drop(false);
        compare(suite.asked("move_window_after"), [], "nothing is asked before Hyprland has answered");
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 22, suite.area()), suite.win("files", 23, suite.area())], [21, 22, 23, 24]);
        tryVerify(() => suite.asked("move_window_after").length === 1, 2000);
        compare(suite.asked("move_window_after"), ['dot.workspaces.move_window_after("0xcode", 2, "DP-2")']);
    }

    function test_a_held_drop_with_nothing_under_it_any_more_goes_home() {
        // The files are the last of four; the pull requests' delete and the game's and the files'
        // apps quitting leave the editor's workspace and an empty one, so the files' workspace is
        // gone and nothing is under the place it was drawn.
        suite.open(suite.everyday());
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        suite.overSpace(24);
        Overview.drop(false);
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second)], [21, 22]);
        tryCompare(Overview, "reading", null, 3000);
        wait(K.Tokens.duration.micro);
        compare(suite.asked("move_window_to"), [], "nothing is asked");
        compare(Overview.desk.windows.code.space, suite.keyOf(21), "the window is back where Hyprland has it");
        compare(Overview.landing, {
            kind: "window",
            id: "code"
        }, "and glides there");
    }

    // The everyday desk with the pull requests' window put in the slot and its time run out while
    // the editor is carried: the emptied 22 stays drawn, and Hyprland, closing the window, drops
    // it without renumbering the rest.
    function closeTheLoneWindowMidCarry(desk) {
        suite.open(desk ?? suite.everyday());
        suite.liftWindow("pr");
        suite.intoSlot();
        verify(suite.keyOf(22) !== null, "the emptied workspace stays in the grid");
        suite.liftWindow("code");
        Overview.confirmPending();
        compare(suite.asked("close_window"), ['dot.workspaces.close_window("0xpr")']);
    }

    function hyprlandDropsTheEmptied22() {
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area())], [21, 23, 24, 25]);
    }

    function test_a_held_drop_lands_on_the_workspace_that_was_lit_when_one_emptied_goes() {
        suite.closeTheLoneWindowMidCarry();
        suite.overSpace(23);
        compare(Overview.carry.target.space, suite.keyOf(23), "the game's workspace is lit");
        Overview.drop(false);
        compare(suite.asked("move_window_to"), []);
        suite.hyprlandDropsTheEmptied22();
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        verify(suite.asked("move_window_to")[0].startsWith('dot.workspaces.move_window_to("0xcode", 23'), suite.asked("move_window_to")[0]);
    }

    function test_a_held_drop_in_a_gap_lands_between_the_same_two_when_one_emptied_goes() {
        suite.closeTheLoneWindowMidCarry();
        // Just past the game's right edge, the last in its row: the gap before the files.
        const box = suite.boxOf(suite.keyOf(23));
        Overview.moveTo(Qt.point(box.x + box.w + suite.m.gutter / 4, box.y + box.h / 2));
        compare(Overview.carry.target, {
            kind: "between",
            group: 2,
            index: 3
        });
        Overview.drop(false);
        suite.hyprlandDropsTheEmptied22();
        tryVerify(() => suite.asked("move_window_between").length === 1, 2000);
        compare(suite.asked("move_window_between"), ['dot.workspaces.move_window_between("0xcode", 2, 3, "DP-2")'], "a new workspace after the game, before the files");
    }

    function test_a_held_drop_on_the_plus_lands_after_the_group_s_last_when_one_emptied_goes() {
        // Six drawn and the "+" fill two rows of three; five and the "+" leave the "+" in the
        // middle of the second.
        suite.closeTheLoneWindowMidCarry(suite.sixOf());
        suite.over({
            kind: "plus",
            group: 2
        });
        Overview.drop(false);
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area()), suite.win("docs", 25, suite.area())], [21, 23, 24, 25, 26]);
        tryVerify(() => suite.asked("move_window_after").length === 1, 2000);
        compare(suite.asked("move_window_after"), ['dot.workspaces.move_window_after("0xcode", 2, "DP-2")']);
    }

    // Workspaces 21 to 26: the editor and the terminal, the pull requests, the game, the files,
    // the docs and the empty 26 the group keeps.
    function sixOf() {
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        return suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("pr", 22, suite.area()), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area()), suite.win("docs", 25, suite.area())], [21, 22, 23, 24, 25, 26]);
    }

    // Hyprland's answer to the pull requests' delete: the rest down a place.
    function hyprlandDeletes22() {
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 22, suite.area()), suite.win("files", 23, suite.area()), suite.win("docs", 24, suite.area())], [21, 22, 23, 24, 25]);
    }

    function test_a_held_drop_on_what_then_goes_into_the_slot_sends_nothing() {
        suite.open(suite.sixOf());
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        suite.overSpace(25);
        Overview.drop(false);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")']);
        // While the pull requests close, the docs' workspace goes into the slot.
        const docs = suite.keyOf(25);
        Overview.liftSpace(docs, suite.middle(suite.boxOf(docs)));
        suite.intoSlot();
        compare(Overview.pending.id, docs);
        // The terminal is picked up and put back over the files, which now stand where the docs
        // were drawn, before Hyprland answers.
        suite.liftWindow("term");
        suite.overSpace(24);
        Overview.drop(true);
        suite.hyprlandDeletes22();
        tryCompare(Overview, "reading", null, 3000);
        wait(K.Tokens.duration.micro);
        compare(suite.asked("move_window_to"), [], "nothing goes to the files, under the place the docs were");
        compare(Overview.landing, {
            kind: "window",
            id: "code"
        }, "the editor glides home");
        compare(Overview.desk.windows.code.space, suite.keyOf(21));
        compare(Overview.pending.id, docs, "the docs still wait in the slot");
    }

    function test_a_held_drop_in_a_gap_counts_the_places_as_hyprland_does_with_one_waiting() {
        suite.open(suite.sixOf());
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        // The gap between the files and the docs, the third and fourth drawn.
        suite.over({
            kind: "between",
            group: 2,
            index: 3
        });
        compare(Overview.carry.target, {
            kind: "between",
            group: 2,
            index: 3
        });
        Overview.drop(false);
        // While the pull requests close, the game's workspace goes into the slot; Hyprland still
        // has it, before the files, when the drop is sent.
        const game = suite.keyOf(23);
        Overview.liftSpace(game, suite.middle(suite.boxOf(game)));
        suite.intoSlot();
        suite.hyprlandDeletes22();
        tryVerify(() => suite.asked("move_window_between").length === 1, 2000);
        compare(suite.asked("move_window_between"), ['dot.workspaces.move_window_between("0xcode", 2, 4, "DP-2")'], "a new workspace before the docs, Hyprland's fourth place");
        compare(Overview.pending.id, game, "the game still waits in the slot");
    }

    function test_a_held_drop_on_an_emptied_workspace_hyprland_drops_goes_home() {
        // The emptied 22 is lit; once Hyprland drops it the game's workspace stands where it was.
        suite.closeTheLoneWindowMidCarry(suite.sixOf());
        suite.overSpace(22);
        compare(Overview.carry.target.space, suite.keyOf(22));
        Overview.drop(false);
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 23, suite.area()), suite.win("files", 24, suite.area()), suite.win("docs", 25, suite.area())], [21, 23, 24, 25, 26]);
        tryCompare(Overview, "reading", null, 3000);
        wait(K.Tokens.duration.micro);
        compare(suite.asked("move_window_to"), [], "nothing goes to the game's workspace");
        compare(Overview.landing, {
            kind: "window",
            id: "code"
        }, "the editor glides home");
        compare(Overview.desk.windows.code.space, suite.keyOf(21));
    }

    function test_a_held_drop_on_a_workspace_deleted_from_the_slot_before_the_read_goes_home() {
        suite.open(suite.sixOf());
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        suite.overSpace(24);
        Overview.drop(false);
        // The files' workspace goes into the slot and is deleted at once, as a move made elsewhere
        // or closing the Overview deletes what waits.
        const files = suite.keyOf(24);
        Overview.liftSpace(files, suite.middle(suite.boxOf(files)));
        suite.intoSlot();
        Overview.confirmPending();
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")', 'dot.workspaces.delete_workspace(24, "DP-2")']);
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 22, suite.area()), suite.win("docs", 23, suite.area())], [21, 22, 23, 24]);
        tryCompare(Overview, "reading", null, 3000);
        wait(K.Tokens.duration.micro);
        compare(suite.asked("move_window_to"), [], "nothing goes to the docs, now in the files' place");
        compare(Overview.desk.windows.code.space, suite.keyOf(21));
    }

    function test_a_held_window_sent_by_the_keys_goes_beside_no_window() {
        suite.open(suite.sixOf());
        suite.liftSpace(24);
        suite.intoSlot();
        compare(Overview.selected, suite.keyOf(21));
        compare(Overview.desk.spaces[suite.keyOf(21)].focused, "code");
        // Shift and Right send the editor to the pull requests' workspace; the files' delete goes
        // first, so the drop is held.
        Overview.key("Right", true);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(24, "DP-2")']);
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("pr", 22, suite.area()), suite.win("game", 23, suite.area()), suite.win("docs", 24, suite.area())], [21, 22, 23, 24, 25]);
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        compare(suite.asked("move_window_to"), ['dot.workspaces.move_window_to("0xcode", 22, nil, nil)'], "as the same keys send it with nothing waiting");
    }

    function test_a_held_drop_lands_though_its_window_s_workspace_went_into_the_slot() {
        suite.open(suite.sixOf());
        suite.liftSpace(22);
        suite.intoSlot();
        suite.liftWindow("code");
        suite.overSpace(24);
        Overview.drop(false);
        // While the pull requests close, the editor's own workspace, drawn with the terminal
        // alone, goes into the slot.
        suite.liftSpace(21);
        suite.intoSlot();
        compare(Overview.pending.taken.windows, ["term"]);
        suite.hyprlandDeletes22();
        tryVerify(() => suite.asked("move_window_to").length === 1, 2000);
        verify(suite.asked("move_window_to")[0].startsWith('dot.workspaces.move_window_to("0xcode", 23'), suite.asked("move_window_to")[0]);
    }

    function test_a_held_workspace_move_is_dropped_once_that_workspace_goes_into_the_slot() {
        suite.open(suite.sixOf());
        suite.liftSpace(22);
        suite.intoSlot();
        // The docs' workspace carried into the gap after the editor's: 22's delete goes first.
        const docs = suite.keyOf(25);
        suite.liftSpace(25);
        suite.over({
            kind: "between",
            group: 2,
            index: 1
        });
        Overview.drop(false);
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")']);
        // Before Hyprland answers, the docs' workspace goes into the slot, drawn in its new place.
        Overview.liftSpace(docs, suite.middle(suite.boxOf(docs)));
        suite.intoSlot();
        compare(Overview.pending.id, docs);
        suite.hyprlandDeletes22();
        tryCompare(Overview, "reading", null, 3000);
        wait(K.Tokens.duration.micro);
        compare(suite.asked("carry"), [], "a workspace waiting to be deleted is not moved");
        compare(Overview.pending.id, docs, "and still waits in the slot");
    }

    function test_a_workspace_whose_app_refuses_its_delete_comes_back() {
        suite.open(suite.everyday());
        suite.liftSpace(22);
        suite.intoSlot();
        Overview.confirmPending();
        compare(suite.asked("delete_workspace"), ['dot.workspaces.delete_workspace(22, "DP-2")']);
        // The pull requests ask to save their work: Hyprland changes nothing.
        tryCompare(Overview, "reading", null, 3000);
        wait(K.Tokens.duration.medium + K.Tokens.duration.micro);
        const key = suite.keyOf(22);
        verify(key !== null, "22 is back in the grid");
        compare(Overview.desk.spaces[key].windows, ["pr"]);
    }

    function test_closing_into_a_workspace_while_a_delete_waits_flies_out_that_one() {
        suite.open(suite.everyday());
        const game = suite.keyOf(23);
        suite.liftWindow("pr");
        suite.intoSlot();
        Overview.hide(game, "", null);
        compare(Overview.desk.shown["DP-2"], game);
        // The pull requests close; Hyprland still shows 21 until the focus it is asked for lands.
        Overview.given = suite.given(suite.everyday().windows.filter(each => each.address !== "pr"), [21, 22, 23, 24, 25]);
        tryCompare(Overview, "reading", null, 3000);
        compare(Overview.desk.shown["DP-2"], game, "the miniature flying out is still the game's");
        tryVerify(() => Hypr.went.length === 1, 2000);
        compare(Hypr.went[0], {
            monitor: "DP-2",
            id: 23
        });
    }

    function test_reopening_during_a_delete_drops_what_the_last_session_asked() {
        suite.open(suite.everyday());
        suite.liftSpace(22);
        suite.intoSlot();
        Overview.hide(suite.keyOf(23), "", null);
        wait(K.Tokens.duration.swap_lag + K.Tokens.duration.micro);
        verify(Overview.reading !== null, "the delete is still under way");
        Overview.show();
        tryCompare(Overview, "open", true);
        const halves = Model.halves(suite.area(), K.Tokens.size.gap);
        Overview.given = suite.given([suite.win("code", 21, halves.first), suite.win("term", 21, halves.second), suite.win("game", 22, suite.area()), suite.win("files", 23, suite.area())], [21, 22, 23, 24]);
        tryCompare(Overview, "reading", null, 3000);
        wait(K.Tokens.duration.micro);
        compare(Hypr.went, [], "the closed session's focus never reaches the reopened one");
        verify(Overview.open);
        compare(Overview.desk.spaces[suite.keyOf(22)].windows, ["game"], "the desk is Hyprland's");
    }

    function test_a_cancelled_carry_over_a_waiting_thing_runs_its_time_again() {
        suite.open(suite.everyday());
        suite.liftWindow("pr");
        suite.intoSlot();
        suite.liftWindow("code");
        Overview.moveTo(suite.middle(Model.slotBox(Model.viewOf(Overview.views, "DP-2"), null, suite.m)));
        verify(Overview.pending.covered, "covered, its time stands still");
        Overview.drop(true);
        compare(Overview.pending.covered, false);
        tryCompare(Overview, "pending", null, K.Tokens.duration.undo + K.Tokens.duration.slow);
        compare(suite.asked("close_window"), ['dot.workspaces.close_window("0xpr")'], "its time ran out again");
    }

    function test_locking_closes_it_and_deletes_what_waits() {
        suite.open(suite.everyday());
        suite.liftWindow("pr");
        suite.intoSlot();
        Session.locked = false;
        Session.locked = true;
        compare(Overview.open, false);
        compare(suite.asked("close_window"), ['dot.workspaces.close_window("0xpr")']);
    }

    function test_the_other_button_changes_nothing_of_a_press() {
        suite.open(suite.everyday());
        const box = suite.boxOf(suite.keyOf(22));
        const at = suite.middle(box);
        Overview.pressAt(at, false);
        Overview.pressAt(at, true);
        compare(Overview.press.right, false, "a second button pressed leaves the first press");
        Overview.releaseAt(at, true);
        verify(Overview.press !== null, "the other button let go leaves the press going");
        Overview.dragTo(Qt.point(at.x + K.Tokens.space.s48, at.y));
        compare(Overview.carry?.kind, "window", "the left press drags the window under it");
        Overview.releaseAt(Qt.point(at.x + K.Tokens.space.s48, at.y), false);
    }

    function test_reopening_as_a_deleted_thing_shrinks_leaves_the_new_desk_whole() {
        suite.open(suite.everyday());
        suite.liftSpace(22);
        suite.intoSlot();
        Overview.confirmPending();
        verify(Overview.binned !== null);
        Overview.hide("", "", null);
        Overview.show();
        tryCompare(Overview, "open", true);
        compare(Overview.binned, null, "nothing of the new desk is drawn shrinking");
        const keys = Overview.keys.slice();
        wait(K.Tokens.duration.medium + K.Tokens.duration.micro);
        compare(Overview.keys, keys, "and nothing leaves it when the old one would have shrunk away");
    }
}
