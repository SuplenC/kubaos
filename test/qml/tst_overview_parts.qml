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

    function win(address, space) {
        const area = Model.tilingArea(suite.screen.width, suite.screen.height, Overview.m);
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
            windows: [suite.win("code", 21), suite.win("pr", 22), suite.win("game", 23)],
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
        const pr = suite.windowItem("pr");
        verify(pr.visible, "its window seen with it");
        compare(pr.opacity, mini.opacity, "its window fading with it");
        compare(pr.transform[0].xScale, mini.scale, "and shrinking with it");
        const middle = pr.mapToItem(surface, pr.transform[0].origin.x, pr.transform[0].origin.y);
        const card = mini.mapToItem(surface, mini.width / 2, mini.height / 2);
        compare(Qt.point(Math.round(middle.x), Math.round(middle.y)), Qt.point(Math.round(card.x), Math.round(card.y)), "about the card's middle");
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
