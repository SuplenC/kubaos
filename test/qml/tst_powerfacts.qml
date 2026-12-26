import QtQuick
import QtTest
import "../../config/quickshell/modules/powermenu/facts.js" as Facts

// What the power menu says before it acts: the line, the facts beside it for each action, from what
// the shell knows, the blocker's words, and the window Show brings forward.
TestCase {
    name: "PowerFacts"

    readonly property var battery: ({
            percentage: 0.84,
            icon: "battery_5_bar"
        })
    readonly property var zed: ({
            who: "Zed",
            why: "2 files unsaved",
            pid: 4102,
            pids: [4102, 4110]
        })

    function known(extra) {
        return Object.assign({
            uptime: 273600,
            battery: null,
            windows: 3,
            waiting: false,
            start: -1,
            blocking: []
        }, extra);
    }

    function texts(index, extra) {
        return Facts.facts(index, known(extra)).map(each => each.text);
    }

    function test_upFor_data() {
        return [
            {
                tag: "minutes",
                seconds: 59 * 60 + 59,
                said: "Up 59 min"
            },
            {
                tag: "hours",
                seconds: 2 * 3600 + 5 * 60,
                said: "Up 2 h 5 min"
            },
            {
                tag: "days",
                seconds: 3 * 86400 + 4 * 3600 + 59 * 60,
                said: "Up 3 d 4 h"
            }
        ];
    }

    function test_upFor(data) {
        compare(Facts.upFor(data.seconds), data.said);
    }

    // Restart's line says how long a start takes only from one systemd measured, and Suspend's
    // names the battery only on a machine with one.
    function test_lead() {
        compare(Facts.lead(3, known({})), "Off and back on. The oldest fix there is.");
        compare(Facts.lead(3, known({
            waiting: true
        })), "Off, update, back on.");
        compare(Facts.lead(3, known({
            waiting: true,
            start: 38.4
        })), "Off, update, back on. Takes about 40 s.");
        compare(Facts.lead(3, known({
            waiting: true,
            start: 131
        })), "Off, update, back on. Takes about 2 min.");
        compare(Facts.lead(1, known({})), "Sleeps until you're back.");
        compare(Facts.lead(1, known({
            battery: battery
        })), "Sleeps until you're back. The battery barely notices.");
        compare(Facts.lead(9, known({})), "");
    }

    function test_facts() {
        compare(texts(0, {}), ["Up 3 d 4 h"]);
        compare(texts(0, {
            battery: battery
        }), ["Up 3 d 4 h", "84%"]);
        compare(texts(1, {}), []);
        compare(texts(1, {
            battery: battery
        }), ["84%"]);
        compare(texts(2, {}), ["3 windows close"]);
        compare(texts(2, {
            windows: 1
        }), ["1 window closes"]);
        compare(texts(2, {
            windows: 0
        }), []);
        compare(texts(3, {}), ["Up 3 d 4 h"]);
        compare(texts(1, {
            battery: Object.assign({
                asleep: "about 9 days asleep"
            }, battery)
        }), ["84%, about 9 days asleep"]);
        compare(texts(3, {
            waiting: true
        }), ["Finishes an update"]);
        compare(texts(4, {
            waiting: true
        }), ["Up 3 d 4 h", "An update waits for a restart"]);
    }

    // The apps that won't quit name themselves before Log out, Restart and Shut down, in `warning`;
    // Lock and Suspend leave them running.
    function test_blocked() {
        compare(texts(0, {
            blocking: [zed]
        }), ["Up 3 d 4 h"]);
        compare(texts(2, {
            blocking: [zed]
        }), ["1 app isn't done: Zed"]);
        compare(texts(4, {
            blocking: [zed, {
                    who: "Files",
                    why: "copying",
                    pid: 4101
                }]
        }), ["2 apps aren't done: Zed, Files", "Up 3 d 4 h"]);
        compare(texts(2, {
            blocking: ["Zed", "Files", "rsync", "kitty"].map((who, i) => ({
                        who: who,
                        why: "",
                        pid: 4100 + i
                    }))
        }), ["4 apps aren't done: Zed, Files and 2 more"]);
        compare(Facts.facts(3, known({
            blocking: [zed]
        }))[1].kind, "Warning");
    }

    function test_blocker_words() {
        compare(Facts.blockerTitle(1), "1 app won't quit");
        compare(Facts.blockerTitle(2), "2 apps won't quit");
        compare(Facts.quitTitle(1), "Quit it anyway");
        compare(Facts.quitTitle(2), "Quit them anyway");
        compare(Facts.waitingOn(1), "Waiting on 1 app. It won't quit on its own.");
        compare(Facts.waitingOn(2), "Waiting on 2 apps. They won't quit on their own.");
        compare(Facts.quitBody(1), "It closes at once; anything unsaved in it is lost.");
        compare(Facts.quitBody(2), "They close at once; anything unsaved in them is lost.");
    }

    function test_windows_that_stay() {
        verify(Facts.blocks([zed], 4102));
        verify(!Facts.blocks([zed], 4101));
        verify(!Facts.blocks([zed], 0));
        compare(Facts.whyOf([zed], 4102), "2 files unsaved");
        compare(Facts.whyOf([zed], 4101), "");
        verify(Facts.blocks([zed], 4110), "an app's second process counts too");
        compare(Facts.whyOf([zed], 4110), "2 files unsaved");
    }

    // Show brings forward the app's window used last, on any workspace.
    function test_windowOf() {
        const windows = [
            {
                address: "a1",
                pid: 4102,
                focus: 5
            },
            {
                address: "b2",
                pid: 4110,
                focus: 2
            },
            {
                address: "c3",
                pid: 4101,
                focus: 0
            }
        ];
        compare(Facts.windowOf(zed, windows), "b2");
        compare(Facts.windowOf({
            who: "Gone",
            pid: 9
        }, windows), "");
    }
}
