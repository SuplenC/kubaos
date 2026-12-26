import QtQuick
import QtTest
import KubaOS.Components as K
import qs.services
import qs.modules.overview
import qs.modules.frame
import "../../config/quickshell/modules/overview/overview.js" as Model

// The Overview's keyboard, with real key events: of its surfaces, one a screen, only the one on
// the screen the keyboard is on takes a key; Escape there closes it, closing a window waiting in
// the slot at once; a panel open over it holds the keys until it closes, and the frame's keys
// round its panels (`PanelKeys`) take them back, so Escape closes that panel, and one opened
// after the Overview has closed.
TestCase {
    id: suite

    name: "OverviewKeys"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 800

    readonly property var west: ({
            name: "DP-1",
            x: 0,
            y: 0,
            // design-allow(size): a test's fixture, not a design value.
            width: 1600,
            // design-allow(size): a test's fixture, not a design value.
            height: 1000,
            own: 1,
            primary: false,
            dpr: 1
        })
    readonly property var east: ({
            name: "DP-2",
            // design-allow(size): a test's fixture, not a design value.
            x: 1600,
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
        const area = Model.tilingArea(suite.west.width, suite.west.height, Overview.m);
        return {
            address,
            space,
            x: (Model.blockOf(space) === suite.east.own ? suite.east.x : 0) + area.x,
            y: K.Tokens.size.bar + area.y,
            w: area.w,
            h: area.h,
            floating: false,
            title: address,
            app: address
        };
    }

    // The frame's keys round its panels, as each screen's frame holds them.
    PanelKeys {
        id: panelKeys

        width: suite.width
        height: suite.height
    }

    OverviewSurface {
        id: leftSurface

        width: suite.width / 2
        height: suite.height
        screenName: "DP-1"
    }

    OverviewSurface {
        id: rightSurface

        x: suite.width / 2
        width: suite.width / 2
        height: suite.height
        screenName: "DP-2"
    }

    function init() {
        Hypr.asked = [];
        Panels.current = "";
        Hypr.focusedScreen = {
            name: "DP-2"
        };
        Overview.given = {
            screens: [suite.west, suite.east],
            workspaces: [11, 12, 21, 22].map(id => ({
                        id,
                        screen: Model.blockOf(id) === suite.east.own ? "DP-2" : "DP-1"
                    })),
            windows: [suite.win("docs", 11), suite.win("code", 21), suite.win("pr", 22)],
            shown: {
                "DP-1": 11,
                "DP-2": 21
            },
            focused: "DP-2",
            names: ({})
        };
        Overview.show();
        tryCompare(Overview, "open", true);
    }

    function cleanup() {
        if (Overview.open)
            Overview.hide("", "", null);
        tryCompare(Overview, "reading", null, 3000);
        Overview.given = null;
        Hypr.focusedScreen = null;
        Panels.current = "";
    }

    function test_only_the_screen_the_keyboard_is_on_takes_a_key() {
        tryCompare(rightSurface, "holdsKeys", true);
        compare(leftSurface.holdsKeys, false);
        const was = Overview.selected;
        Hypr.focusedScreen = {
            name: "DP-1"
        };
        tryCompare(leftSurface, "holdsKeys", true);
        compare(rightSurface.holdsKeys, false);
        keyClick(Qt.Key_Right);
        verify(Overview.keyed, "the left screen's keys took the arrow");
        compare(Overview.selected, was);
    }

    function test_escape_closes_it_and_the_window_waiting_with_it() {
        tryCompare(rightSurface, "holdsKeys", true);
        const space = Overview.desk.windows.pr.space;
        const box = Model.worldBox(Overview.views, {
            kind: "space",
            space
        });
        Overview.liftWindow("pr", Qt.point(box.x + box.w / 2, box.y + box.h / 2));
        const view = Model.viewOf(Overview.views, "DP-2");
        const slot = Model.slotBox(view, null, Overview.m);
        Overview.moveTo(Qt.point(slot.x + slot.w / 2, slot.y + slot.h / 2));
        Overview.drop(false);
        compare(Overview.pending.id, "pr");
        keyClick(Qt.Key_Escape);
        compare(Overview.open, false);
        compare(Hypr.asked.filter(each => each.includes("close_window")), ['dot.workspaces.close_window("0xpr")']);
    }

    function test_a_panel_open_over_it_holds_the_keys_until_it_closes() {
        tryCompare(rightSurface, "holdsKeys", true);
        Panels.current = "powermenu";
        tryCompare(rightSurface, "holdsKeys", false);
        compare(leftSurface.holdsKeys, false);
        keyClick(Qt.Key_Escape);
        compare(Overview.open, true, "Escape is the panel's");
        Panels.current = "";
        tryCompare(rightSurface, "holdsKeys", true);
        keyClick(Qt.Key_Escape);
        compare(Overview.open, false);
    }

    function test_escape_closes_a_panel_opened_over_it() {
        tryCompare(rightSurface, "holdsKeys", true);
        Panels.current = "powermenu";
        tryVerify(() => panelKeys.activeFocus, 1000, "the frame's keys take the keyboard");
        keyClick(Qt.Key_Escape);
        compare(Panels.current, "", "Escape closed the panel");
        compare(Overview.open, true, "and left the Overview open");
        tryCompare(rightSurface, "holdsKeys", true);
    }

    function test_escape_closes_a_panel_opened_after_it_closed() {
        tryCompare(rightSurface, "holdsKeys", true);
        Overview.hide("", "", null);
        tryVerify(() => panelKeys.activeFocus, 1000, "the frame's keys have the keyboard back");
        Panels.current = "clock";
        keyClick(Qt.Key_Escape);
        compare(Panels.current, "");
    }
}
