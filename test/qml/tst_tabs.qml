import QtQuick
import QtTest
import KubaOS.Components as K

// Tabs say a pick only when it is a new one: pressing the tab already picked says nothing, so an
// owner never redoes what the pick did (a headset's mode switched again).
TestCase {
    id: suite

    name: "Tabs"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 400
    // design-allow(size): a test's fixture, not a design value.
    height: 100
    visible: true

    Component {
        id: tabsOf

        K.Tabs {
            labels: ["Calls", "Music"]
            currentIndex: 1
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
}
