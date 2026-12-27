import QtQuick
import QtTest
import Quickshell
import qs.services
import "../../config/quickshell/modules/bar" as BarModule

// The bar's edge light under the mute pill: the pointer on it lights the pill, and with the Audio
// panel open on this screen the pill's light is the panel's, so the pointer adds none of its own.
TestCase {
    id: suite

    name: "BarLight"
    when: windowShown

    readonly property ShellScreen screen: ShellScreen {
        name: "DP-1"
    }

    property var kept: null

    Component {
        id: windowOf

        QsWindow {
            // design-allow(size): a test's fixture, not a design value.
            implicitWidth: 1600
            // design-allow(size): a test's fixture, not a design value.
            implicitHeight: 200
        }
    }

    Component {
        id: barOf

        BarModule.Bar {}
    }

    function find(item, test) {
        for (let i = 0; i < item.children.length; i++) {
            const kid = item.children[i];
            if (test(kid))
                return kid;
            const found = suite.find(kid, test);
            if (found)
                return found;
        }
        return null;
    }

    function init() {
        suite.kept = {
            current: Panels.current,
            screen: Panels.screen
        };
    }

    function cleanup() {
        Panels.current = suite.kept.current;
        Panels.screen = suite.kept.screen;
    }

    function test_the_pointer_adds_no_light_under_the_open_audio_panels_pill() {
        const window = createTemporaryObject(windowOf, suite);
        const bar = barOf.createObject(window.contentItem, {
            screen: suite.screen,
            window: window,
            // design-allow(size): a test's fixture, not a design value.
            width: 1600
        });
        verify(bar !== null);
        const pill = suite.find(bar, it => it.inputMissing !== undefined && it.held !== undefined);
        const rail = suite.find(bar, it => it.lit !== undefined && it.under !== undefined);
        verify(pill !== null);
        verify(rail !== null);
        tryVerify(() => pill.width > 0);

        mouseMove(pill, pill.width / 4, pill.height / 2);
        tryCompare(rail, "under", pill);

        Panels.screen = suite.screen;
        Panels.current = "audio";
        tryCompare(rail, "under", null);

        Panels.current = "";
        tryCompare(rail, "under", pill);
        bar.destroy();
    }
}
