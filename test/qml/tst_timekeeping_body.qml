import QtQuick
import QtTest
import KubaOS.Components as K
import "../../config/quickshell/modules/timekeeping" as TK
import "../../config/quickshell/modules/timekeeping/keeping.js" as Keeping

// The time-keeping sheet's inside, laid out from what it is given: the row whose menu is open
// stays lit however the menu was opened, only that row; Space does a row's main thing; and a
// countdown's menu offers to pin it or to unpin it as it stands. The clock is passed in and held
// still; nothing rings.
Item {
    id: page

    width: K.Tokens.size.column
    height: K.Tokens.size.column * 2

    TestCase {
        id: suite

        name: "TimeKeepingBody"
        when: windowShown

        readonly property var formats: ({
                time: "H:mm",
                date: "ddd d MMM"
            })
        // Wednesday 9 December 2026, 14:32.
        readonly property real now: new Date(2026, 11, 9, 14, 32).getTime()
        readonly property var things: [
            {
                key: "timer:1",
                kind: "timer",
                name: "Pasta",
                total: 600000,
                state: "running",
                ends: suite.now + 300000
            },
            {
                key: "countdown:Release",
                kind: "countdown",
                name: "Release",
                end: suite.now + 2 * 86400000,
                date: "2026-12-11",
                timed: false,
                pinned: false
            },
            {
                key: "countdown:Vacation",
                kind: "countdown",
                name: "Vacation",
                end: suite.now + 52 * 86400000,
                date: "2027-01-30",
                timed: false,
                pinned: true
            },
            {
                key: "timer:2",
                kind: "timer",
                name: "Tea",
                total: 180000,
                state: "paused",
                left: 60000
            },
            {
                key: "stopwatch",
                kind: "stopwatch",
                running: false,
                elapsed: 5000,
                laps: []
            },
            {
                key: "alarm:3",
                kind: "alarm",
                name: "",
                at: 7 * 60,
                days: [],
                repeat: "",
                day: "",
                on: false,
                next: null,
                snoozed: null,
                missed: null
            }
        ]

        Component {
            id: body

            TK.TimeKeepingBody {
                width: page.width
                things: suite.things
                formats: suite.formats
                now: suite.now
                live: false
            }
        }

        function made(): Item {
            const made = createTemporaryObject(body, page);
            verify(made);
            tryVerify(() => made.rowFor(suite.things[1]) !== null);
            return made;
        }

        function test_the_row_whose_menu_is_open_is_lit_alone() {
            const sheet = made();
            const release = sheet.rowFor(suite.things[1]);
            verify(!release.lit);

            sheet.menuFor = suite.things[1];

            verify(release.lit);
            verify(!sheet.rowFor(suite.things[0]).lit);
            verify(!sheet.rowFor(suite.things[2]).lit);

            sheet.menuFor = null;

            verify(!release.lit);
        }

        function test_a_right_click_asks_for_the_rows_menu_and_makes_it_the_current_row() {
            const sheet = made();
            const asked = createTemporaryObject(signalSpy, suite, {
                target: sheet,
                signalName: "menuAsked"
            });
            const release = sheet.rowFor(suite.things[1]);

            // Drawn first, as a person sees it before they click: before, the press finds nothing.
            waitForRendering(sheet);
            mouseClick(release, release.width / 2, release.height / 2, Qt.RightButton);

            compare(asked.count, 1);
            compare(asked.signalArguments[0][0].key, "countdown:Release");
            compare(sheet.list.currentItem.item, release);
        }

        function test_space_does_a_rows_main_thing_and_nothing_on_a_countdown() {
            const sheet = made();
            const kept = createTemporaryObject(signalSpy, suite, {
                target: sheet,
                signalName: "kept"
            });
            sheet.list.forceActiveFocus();

            const pressed = thing => {
                sheet.list.currentIndex = sheet.rows.findIndex(entry => entry.key === thing.key);
                keyClick(Qt.Key_Space);
            };
            suite.things.forEach(pressed);

            compare(kept.signalArguments.map(args => [args[0], args[1]]), [["pause", "timer:1"], ["resume", "timer:2"], ["toggle", "stopwatch"], ["on", "alarm:3"]]);
        }

        function test_a_countdowns_menu_pins_it_or_unpins_it_as_it_stands() {
            const pin = Keeping.menuEntries(suite.things[1]).find(entry => entry.take === "pin");
            const unpin = Keeping.menuEntries(suite.things[2]).find(entry => entry.take === "unpin");

            compare(pin.text, "Pin to the bar");
            compare(unpin.text, "Unpin from the bar");
            verify(!Keeping.menuEntries(suite.things[1]).some(entry => entry.take === "unpin"));
            verify(!Keeping.menuEntries(suite.things[2]).some(entry => entry.take === "pin"));
        }

        Component {
            id: signalSpy

            SignalSpy {}
        }
    }
}
