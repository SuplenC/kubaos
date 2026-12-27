import QtQuick
import QtTest
import KubaOS.Components as K

// Tabs say a pick only when it is a new one: pressing the tab already picked says nothing, so an
// owner never redoes what the pick did (a headset's mode switched again). Made already on a pick
// other than the first, their choices bound to a list of their owner's, they lay out in one go,
// with no binding run again while it runs, and the lit stretch is under the pick from the start.
// Qt reports that loop only on a screen whose ratio isn't 1, so the QML check runs this file at
// 1.5 too.
TestCase {
    id: suite

    name: "Tabs"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    // design-allow(size): a test's fixture, not a design value.
    height: 200
    visible: true

    readonly property list<string> motion: ["Always", "On AC", "Never"]

    Component {
        id: tabsOf

        K.Tabs {
            labels: ["Calls", "Music"]
            currentIndex: 1
        }
    }

    Component {
        id: filling

        Item {
            property alias tabs: tabs

            width: suite.width
            height: K.Tokens.size.control_sm

            K.Tabs {
                id: tabs

                width: parent.width
                labels: suite.motion
                currentIndex: 1
            }
        }
    }

    Component {
        id: hugging

        K.Flow {
            property alias tabs: tabs

            width: suite.width

            K.Tabs {
                id: tabs

                hugs: true
                labels: suite.motion
                currentIndex: 2
            }
        }
    }

    SignalSpy {
        id: picks

        signalName: "picked"
    }

    function test_the_tab_already_picked_says_nothing() {
        const tabs = createTemporaryObject(tabsOf, suite);
        waitForRendering(tabs);
        picks.target = tabs;
        picks.clear();

        mouseClick(tabs, tabs.width * 3 / 4, tabs.height / 2);
        compare(picks.count, 0);

        mouseClick(tabs, tabs.width / 4, tabs.height / 2);
        compare(picks.count, 1);
        compare(picks.signalArguments[0][0], 0);
    }

    function test_made_on_a_pick_in_one_go_data(): var {
        return [
            {
                tag: "filling its room",
                made: filling,
                pick: 1
            },
            {
                tag: "hugging its words",
                made: hugging,
                pick: 2
            }
        ];
    }

    function test_made_on_a_pick_in_one_go(data: var): void {
        failOnWarning(/Binding loop/);
        const tabs = createTemporaryObject(data.made, suite).tabs;
        waitForRendering(tabs);
        compare(tabs.landing, data.pick, "the stretch lands on the pick");
        const share = tabs.shares[data.pick];
        tryVerify(() => tabs.stretchLeft > share.x && tabs.stretchRight < share.x + share.width, 5000, "the stretch is under the pick");
    }
}
