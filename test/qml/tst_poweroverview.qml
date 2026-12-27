import QtQuick
import QtTest
import KubaOS.Components as K
import qs.services
import qs.modules.powermenu
import qs.modules.overview
import qs.modules.frame

// The power menu asked for over an open Overview: the Overview closes as its Esc closes it, and the
// menu opens once it is shut, never both drawn; a second ask meanwhile keeps the one; reduced, the
// Overview's short closing and then the menu; the menu closed lands on the desktop. While it waits,
// no key reaches the panel used last, held round the frame's panel keys as the frame holds it.
TestCase {
    id: suite

    name: "PowerOverOverview"
    when: windowShown
    width: Stills.screen.width
    height: Stills.screen.height
    visible: true

    // Long enough for the Overview's closing and any of the room's moves.
    readonly property real moveEnds: K.Tokens.duration.scene * 8

    readonly property PowerMenu menu: frame.item?.menu ?? null
    readonly property PowerRoom room: frame.item?.room ?? null
    readonly property Item lastPanel: frame.item?.lastPanel ?? null

    // Each time the menu was shown: whether the Overview was still drawn then.
    property var opened: []
    // The keys the panel used last took.
    property var lastHeard: []

    // As the frame holds them, its menu shown as the frame shows it.
    Loader {
        id: frame

        anchors.fill: parent
        active: false

        sourceComponent: Item {
            readonly property alias menu: menu
            readonly property alias room: room
            readonly property alias lastPanel: lastPanel

            PowerRoom {
                id: room

                anchors.fill: parent
                screen: Stills.screen
            }

            K.Desk {
                id: desk

                anchors.fill: parent

                PanelKeys {
                    anchors.fill: parent

                    // A panel used last and closed, its control still focused, hidden.
                    Item {
                        id: lastPanel

                        Keys.onPressed: event => {
                            suite.lastHeard = suite.lastHeard.concat([event.key]);
                            event.accepted = event.key !== Qt.Key_Escape;
                        }
                    }

                    PowerMenu {
                        id: menu

                        desk: desk
                        room: room
                        shown: Overview.powerMenuShown
                        onShownChanged: {
                            if (menu.shown)
                                suite.opened = suite.opened.concat([Overview.drawn]);
                        }
                    }
                }
            }
        }
    }

    function initTestCase() {
        Wallpapers.current = "";
        frame.active = true;
    }

    function init() {
        Session.locked = false;
        Session.going = "";
        Session.calls = [];
        Panels.current = "";
        suite.opened = [];
        suite.lastHeard = [];
        K.Motion.reduced = false;
        Overview.show();
        tryCompare(Overview, "open", true);
    }

    function cleanup() {
        Panels.current = "";
        if (Overview.open)
            Overview.hide("", "", null);
        tryVerify(() => Overview.shut && !menu.active && !room.active, moveEnds);
        K.Motion.reduced = false;
        Session.locked = true;
    }

    function test_over_the_overview_it_closes_first_then_the_menu_opens() {
        Overview.togglePowerMenu();

        verify(!Overview.open, "the Overview closes, as its Esc closes it");
        verify(!Overview.shut, "its closing plays");
        verify(!menu.shown && !room.active, "nothing of the menu drawn over it");
        tryVerify(() => menu.shown, moveEnds);
        compare(suite.opened, [false], "the menu shown only once the Overview was shut");
        verify(room.active, "the room plays over the desktop");
    }

    function test_a_second_press_while_it_closes_keeps_the_one_menu() {
        Overview.togglePowerMenu();
        Overview.togglePowerMenu();

        compare(Panels.current, "powermenu", "still asked");
        tryVerify(() => menu.shown, moveEnds);
        wait(K.Tokens.duration.long);
        compare(suite.opened, [false], "one menu");
    }

    function test_reduced_the_menu_follows_the_overviews_short_closing() {
        K.Motion.reduced = true;

        Overview.togglePowerMenu();

        verify(!menu.shown);
        // Shown well before the full closing, a `long`, would have ended.
        tryVerify(() => menu.shown, K.Tokens.duration.short * 2);
        compare(suite.opened, [false]);
    }

    function test_the_menu_closed_lands_on_the_desktop() {
        Overview.togglePowerMenu();
        tryVerify(() => menu.shown && menu.progress === 1, moveEnds);

        keyClick(Qt.Key_Escape);

        verify(!menu.shown);
        tryVerify(() => !room.active, moveEnds);
        verify(!Overview.open && Overview.shut, "not back in the Overview");
    }

    function test_asked_from_another_way_in_it_closes_the_overview_too() {
        Panels.open("powermenu");

        verify(!Overview.open);
        tryVerify(() => menu.shown, moveEnds);
        compare(suite.opened, [false]);
    }

    function test_asked_as_it_arrives_it_closes_again_and_the_menu_opens_once() {
        Overview.hide("", "", null);
        tryVerify(() => Overview.shut, moveEnds);

        Overview.show();
        Overview.togglePowerMenu();

        tryVerify(() => menu.shown, moveEnds);
        verify(Overview.shut, "the Overview shut");
        wait(K.Tokens.duration.long);
        compare(suite.opened, [false], "once");
    }

    function test_while_it_waits_no_key_reaches_the_panel_used_last() {
        lastPanel.forceActiveFocus();
        Overview.togglePowerMenu();
        verify(Overview.powerMenuWaits);

        keyClick(Qt.Key_Return);
        keyClick(Qt.Key_Space);
        keyClick(Qt.Key_Right);
        keyClick(Qt.Key_L);

        compare(suite.lastHeard, [], "nothing reached the hidden panel");
        compare(Session.calls, [], "nor the menu");
        tryVerify(() => menu.shown, moveEnds);
        keyClick(Qt.Key_Right);
        compare(menu.current, 1, "shown, the menu's own keys work");
        compare(suite.lastHeard, []);
    }

    function test_escape_while_it_waits_drops_the_menu() {
        lastPanel.forceActiveFocus();
        Overview.togglePowerMenu();

        keyClick(Qt.Key_Escape);

        compare(Panels.current, "", "the menu asked for is dropped");
        tryVerify(() => Overview.shut, moveEnds);
        wait(K.Tokens.duration.short);
        compare(suite.opened, [], "and never shows");
    }
}
