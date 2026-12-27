import QtQuick
import QtTest
import KubaOS.Components as K
import "../../config/quickshell/modules/bar" as Bar

// The mute pill under the bar's edge light: a circle under the pointer names the pill whole, so the
// light lies under both circles, and the bar, which names the pill as the Audio panel's item, draws
// no pointer light over the open one's; a pressed circle takes the light to full.
TestCase {
    id: suite

    name: "MuteView"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 200
    // design-allow(size): a test's fixture, not a design value.
    height: 100
    visible: true

    Component {
        id: viewOf

        Bar.MuteView {}
    }

    Component {
        id: railOf

        K.EdgeRail {
            host: suite
        }
    }

    // The pill's two circles, wherever its row puts them.
    function circles(item) {
        let found = [];
        for (let i = 0; i < item.children.length; i++) {
            const kid = item.children[i];
            found = found.concat(kid.wheels !== undefined ? [kid] : suite.circles(kid));
        }
        return found;
    }

    function test_a_hovered_circle_names_the_pill() {
        const view = createTemporaryObject(viewOf, suite);
        const found = suite.circles(view);
        compare(found.length, 2);
        compare(view.pointed, null);

        mouseMove(found[0], found[0].width / 2, found[0].height / 2);
        tryCompare(view, "pointed", view);
        mouseMove(found[1], found[1].width / 2, found[1].height / 2);
        compare(view.pointed, view);
        mouseMove(suite, suite.width - 1, suite.height - 1);
        tryCompare(view, "pointed", null);
    }

    function test_a_pressed_circle_lights_the_rail_fully() {
        const view = createTemporaryObject(viewOf, suite);
        const rail = createTemporaryObject(railOf, suite, {
            under: Qt.binding(() => view.pointed)
        });
        const mic = suite.circles(view)[1];

        mouseMove(mic, mic.width / 2, mic.height / 2);
        tryCompare(rail, "under", view);
        compare(rail.lit, 0);
        mousePress(mic, mic.width / 2, mic.height / 2);
        verify(view.held);
        tryCompare(rail, "lit", 1);
        mouseRelease(mic, mic.width / 2, mic.height / 2);
        tryCompare(rail, "lit", 0);
    }
}
