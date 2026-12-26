import QtQuick
import QtTest
import "../../config/quickshell/modules/powermenu/facts.js" as Facts

// What the power menu says before it acts: the line, the facts beside it for each action, from what
// the shell knows, and the blocker's words.
TestCase {
    name: "PowerFacts"

    readonly property var battery: ({
            percentage: 0.84,
            icon: "battery_5_bar"
        })
    readonly property var release: ({
            version: "0.1.3",
            codename: "shinjuku"
        })
    readonly property var zed: ({
            who: "Zed",
            why: "2 files unsaved",
            pid: 4102
        })

    function known(extra) {
        return Object.assign({
            // design-allow(size): a test's fixture, not a design value.
            uptime: 273600,
            battery: null,
            windows: 3,
            waiting: null,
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

    function test_lead() {
        compare(Facts.lead(3, null), "Off and back on. The oldest fix there is.");
        compare(Facts.lead(3, release), "Off, update, back on. Takes about 40 s.");
        compare(Facts.lead(9, null), "");
    }

    function test_releaseName() {
        compare(Facts.releaseName(release), "Shinjuku 0.1.3");
        compare(Facts.releaseName({
            version: "0.1.3"
        }), "0.1.3");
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
        compare(texts(3, {
            waiting: release
        }), ["Installs Shinjuku 0.1.3"]);
        compare(texts(4, {
            waiting: release
        }), ["Up 3 d 4 h", "0.1.3 waits for a restart"]);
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
    }

    function test_windows_that_stay() {
        verify(Facts.blocks([zed], 4102));
        verify(!Facts.blocks([zed], 4101));
        verify(!Facts.blocks([zed], 0));
        compare(Facts.whyOf([zed], 4102), "2 files unsaved");
        compare(Facts.whyOf([zed], 4101), "");
    }
}
