import QtQuick
import QtTest
import KubaOS.Components as K
import Quickshell.Hyprland
import qs.services
import qs.modules.overview
import "../../config/quickshell/modules/overview/overview.js" as Model

// The Overview's parts as one screen's surface draws them: a window or a workspace deleted from
// the delete slot shrinks where it waited, never back at its old place in the grid.
TestCase {
    id: suite

    name: "OverviewParts"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 500

    readonly property var screen: ({
            name: "DP-2",
            x: 0,
            y: 0,
            // design-allow(size): a test's fixture, not a design value.
            width: 1600,
            // design-allow(size): a test's fixture, not a design value.
            height: 1000,
            own: 2,
            primary: true,
            dpr: 1
        })

    // A window on workspace `space`, at `rect` on its desktop, the whole room by default.
    function win(address, space, rect) {
        const area = rect ?? Model.tilingArea(suite.screen.width, suite.screen.height, Overview.m);
        return {
            address,
            space,
            x: area.x,
            y: K.Tokens.size.bar + area.y,
            w: area.w,
            h: area.h,
            floating: false,
            title: address,
            app: address
        };
    }

    function halves() {
        return Model.halves(Model.tilingArea(suite.screen.width, suite.screen.height, Overview.m), K.Tokens.size.gap);
    }

    HyprlandMonitor {
        id: monitor

        name: "DP-2"
    }

    OverviewSurface {
        id: surface

        width: suite.width
        height: suite.height
        screenName: "DP-2"
    }

    // The item drawing window `address`.
    function windowItem(address) {
        const look = item => {
            if (item.address === address && item.zoom !== undefined)
                return item;
            for (const child of item.children) {
                const found = look(child);
                if (found)
                    return found;
            }
            return null;
        };
        return look(surface);
    }

    function boxOf(item) {
        return Qt.rect(item.x, item.y, item.width, item.height);
    }

    function intoSlot() {
        const view = Model.viewOf(Overview.views, "DP-2");
        const slot = Model.slotBox(view, null, Overview.m);
        Overview.moveTo(Qt.point(slot.x + slot.w / 2, slot.y + slot.h / 2));
        Overview.drop(false);
        // Every glide into the slot landed.
        wait(K.Tokens.duration.medium + K.Tokens.duration.micro);
    }

    function init() {
        Hyprland.others = [monitor];
        Hypr.asked = [];
        Hypr.focusedScreen = {
            name: "DP-2"
        };
        Overview.given = {
            screens: [suite.screen],
            workspaces: [21, 22, 23].map(id => ({
                        id,
                        screen: "DP-2"
                    })),
            // The pull requests and the notes side by side, so neither's middle is the card's.
            windows: [suite.win("code", 21), suite.win("pr", 22, suite.halves().first), suite.win("notes", 22, suite.halves().second), suite.win("game", 23)],
            shown: {
                "DP-2": 21
            },
            focused: "DP-2",
            names: ({})
        };
        Overview.show();
        tryCompare(Overview, "open", true);
        wait(K.Tokens.duration.long + K.Tokens.duration.micro);
    }

    function cleanup() {
        K.Motion.reduced = false;
        if (Overview.open)
            Overview.hide("", "", null);
        tryCompare(Overview, "reading", null, 3000);
        Overview.given = null;
        Hypr.focusedScreen = null;
        Hyprland.others = [];
    }

    function test_a_window_deleted_from_the_slot_shrinks_where_it_waited() {
        const pr = suite.windowItem("pr");
        verify(pr !== null);
        const space = Overview.desk.windows.pr.space;
        const box = Model.worldBox(Overview.views, {
            kind: "space",
            space
        });
        Overview.liftWindow("pr", Qt.point(box.x + box.w / 2, box.y + box.h / 2));
        suite.intoSlot();
        const waited = suite.boxOf(pr);
        Overview.confirmPending();
        compare(suite.boxOf(pr), waited, "deleted, it stays in the slot");
        wait(K.Tokens.duration.short);
        compare(suite.boxOf(pr), waited, "and shrinks there");
    }

    function test_a_workspace_deleted_from_the_slot_shrinks_where_it_waited() {
        const key = Model.keyOfId(Overview.desk, 22);
        const mini = surface.miniOf(key);
        verify(mini !== null);
        const box = Model.worldBox(Overview.views, {
            kind: "space",
            space: key
        });
        Overview.liftSpace(key, Qt.point(box.x + box.w / 2, box.y + box.h / 2));
        suite.intoSlot();
        const waited = suite.boxOf(mini);
        const k = mini.k;
        Overview.confirmPending();
        compare(suite.boxOf(mini), waited, "deleted, it stays in the slot");
        compare(mini.k, k, "at the size the slot shrank it to");
        wait(K.Tokens.duration.medium / 2);
        compare(suite.boxOf(mini), waited, "and shrinks there");
        verify(mini.visible, "seen as it goes");
        verify(mini.opacity > 0 && mini.opacity < 1, `fading half-way, at ${mini.opacity}`);
        verify(mini.scale > 0 && mini.scale < 1, `shrinking half-way, at ${mini.scale}`);
        const card = mini.mapToItem(surface, mini.width / 2, mini.height / 2);
        for (const address of ["pr", "notes"]) {
            const window = suite.windowItem(address);
            verify(window.visible, `${address} seen with it`);
            compare(window.opacity, mini.opacity, `${address} fading with it`);
            compare(window.transform[0].xScale, mini.scale, `${address} shrinking with it`);
            const own = window.mapToItem(surface, window.width / 2, window.height / 2);
            verify(Math.hypot(own.x - card.x, own.y - card.y) > 1, `${address}'s own middle is off the card's`);
            const middle = window.mapToItem(surface, window.transform[0].origin.x, window.transform[0].origin.y);
            verify(Math.hypot(middle.x - card.x, middle.y - card.y) < 1, `${address} shrinks about the card's middle: ${middle} and ${card}`);
        }
    }

    function test_a_covered_workspace_deleted_by_the_next_stays_out_of_sight() {
        const key = Model.keyOfId(Overview.desk, 22);
        const mini = surface.miniOf(key);
        const box = Model.worldBox(Overview.views, {
            kind: "space",
            space: key
        });
        Overview.liftSpace(key, Qt.point(box.x + box.w / 2, box.y + box.h / 2));
        suite.intoSlot();
        const game = Model.keyOfId(Overview.desk, 23);
        const over = Model.worldBox(Overview.views, {
            kind: "space",
            space: game
        });
        Overview.liftSpace(game, Qt.point(over.x + over.w / 2, over.y + over.h / 2));
        const view = Model.viewOf(Overview.views, "DP-2");
        const slot = Model.slotBox(view, null, Overview.m);
        Overview.moveTo(Qt.point(slot.x + slot.w / 2, slot.y + slot.h / 2));
        compare(mini.opacity, 0, "covered, it is hidden");
        Overview.drop(false);
        compare(Overview.binned.id, key);
        compare(mini.opacity, 0, "deleted under the next, it stays hidden");
        wait(K.Tokens.duration.micro);
        compare(mini.opacity, 0, "as it goes");
        compare(suite.windowItem("pr").opacity, 0, "its windows with it");
    }

    function test_with_reduced_motion_a_deleted_thing_is_gone_at_once() {
        K.Motion.reduced = true;
        const key = Model.keyOfId(Overview.desk, 22);
        const mini = surface.miniOf(key);
        const box = Model.worldBox(Overview.views, {
            kind: "space",
            space: key
        });
        Overview.liftSpace(key, Qt.point(box.x + box.w / 2, box.y + box.h / 2));
        suite.intoSlot();
        Overview.confirmPending();
        compare(mini.opacity, 0, "the workspace");
        verify(!mini.visible);
        const game = suite.windowItem("game");
        const space = Overview.desk.windows.game.space;
        const at = Model.worldBox(Overview.views, {
            kind: "space",
            space
        });
        Overview.liftWindow("game", Qt.point(at.x + at.w / 2, at.y + at.h / 2));
        suite.intoSlot();
        Overview.confirmPending();
        compare(game.opacity, 0, "the window");
        compare(game.transform[0].xScale, 0);
    }

    function test_a_workspace_lifted_then_let_go_casts_the_resting_shadow_once_it_has_landed() {
        const key = Model.keyOfId(Overview.desk, 22);
        const mini = surface.miniOf(key);
        const box = Model.worldBox(Overview.views, {
            kind: "space",
            space: key
        });
        Overview.liftSpace(key, Qt.point(box.x + box.w / 2, box.y + box.h / 2));
        Overview.drop(true);
        compare(Overview.landing, {
            kind: "space",
            id: key
        }, "it lands back in its place");
        tryCompare(Overview, "landing", null, K.Tokens.duration.long + K.Tokens.duration.medium);
        verify(mini.z < 40, "and lies with the others again");
    }
}
