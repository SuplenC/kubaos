import QtQuick
import QtTest
import KubaOS.Components as K
import qs.services
import qs.modules.powermenu
import qs.modules.overview

// The power menu asked for over an open Overview: the Overview closes as its Esc closes it, and the
// menu opens once it is shut, never both drawn; a second ask meanwhile keeps the one; reduced, the
// Overview's short closing and then the menu; the menu closed lands on the desktop.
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

    // Each time the menu was shown: whether the Overview was still drawn then.
    property var opened: []

    // As the frame holds them, its menu shown as the frame shows it.
    Loader {
        id: frame

        anchors.fill: parent
        active: false

        sourceComponent: Item {
            readonly property alias menu: menu
            readonly property alias room: room

            PowerRoom {
                id: room

                anchors.fill: parent
                screen: Stills.screen
            }

            K.Desk {
                id: desk

                anchors.fill: parent

                FocusScope {
                    anchors.fill: parent
                    focus: true
                    Keys.onEscapePressed: Panels.close()

                    PowerMenu {
                        id: menu

                        desk: desk
                        room: room
                        shown: Panels.current === "powermenu" && Overview.shut
                        onShownChanged: {
                            if (menu.shown)
                                suite.opened = suite.opened.concat([Overview.drawn]);
                        }
                    }
                }
            }
        }
    }

    // The stand-in Panels only counts a close; this one closes as Panels does.
    Connections {
        target: Panels

        function onClosesChanged(): void {
            Panels.current = "";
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
        tryVerify(() => menu.shown, K.Tokens.duration.short * 4);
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
}
