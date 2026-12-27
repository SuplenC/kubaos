import QtQuick
import QtTest
import KubaOS.Components as K
import qs.services
import "../../config/quickshell/modules/audio" as AudioModule
import "../../config/quickshell/modules/bar" as BarModule

// No mic, as the audio service gives it (no source): the bar's mic circle is missing, so a press
// opens the panel rather than muting anything, and the panel's mic slider and meter are gone.
TestCase {
    id: suite

    name: "NoMic"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 600
    // design-allow(size): a test's fixture, not a design value.
    height: 1000
    visible: true

    property var sourcesBefore: []

    K.Desk {
        id: desk

        anchors.fill: parent

        AudioModule.AudioPanel {
            id: panel

            desk: desk
        }
    }

    Component {
        id: pillOf

        BarModule.MutePill {}
    }

    function find(item, test) {
        if (!item)
            return null;
        if (test(item))
            return item;
        for (const kid of item.children) {
            const hit = suite.find(kid, test);
            if (hit)
                return hit;
        }
        return null;
    }

    function init() {
        suite.sourcesBefore = Audio.sources;
        Audio.sources = [];
    }

    function cleanup() {
        Audio.sources = suite.sourcesBefore;
    }

    function test_the_bars_mic_circle_is_missing() {
        compare(Audio.source, null);
        const pill = createTemporaryObject(pillOf, suite);
        verify(pill.inputMissing);
    }

    function test_the_panels_mic_is_gone() {
        const view = suite.find(panel, it => it.micGone !== undefined && it.hasOutput !== undefined);
        verify(view !== null);
        verify(view.micGone);
    }
}
