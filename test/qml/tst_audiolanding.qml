import QtQuick
import QtTest
import "../../config/quickshell/modules/audio" as Module

// Where the keyboard lands as the Audio panel opens: opened by a key, on the output's slider, its
// ring and number lit; opened by the pointer, on the panel itself with nothing lit, until the first
// Tab or arrow takes it to the slider without moving the level.
TestCase {
    id: suite

    name: "AudioLanding"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 500
    // design-allow(size): a test's fixture, not a design value.
    height: 900
    visible: true

    Component {
        id: viewOf

        Module.AudioView {
            hasOutput: true
            level: 0.62
            subtitle: "One ear here, one mouth there"
        }
    }

    // The output's slider, the one that reaches past 100%.
    function output(item) {
        for (let i = 0; i < item.children.length; i++) {
            const kid = item.children[i];
            if (kid.widest === "150%" && kid.labelShown !== undefined)
                return kid;
            const found = suite.output(kid);
            if (found)
                return found;
        }
        return null;
    }

    function opened(byKey) {
        const view = createTemporaryObject(viewOf, suite, {
            width: suite.width
        });
        const slider = suite.output(view);
        verify(slider !== null);
        view.land(byKey);
        return [view, slider];
    }

    function test_opened_by_key_it_lands_on_the_output_slider_lit() {
        const [view, slider] = suite.opened(true);
        verify(slider.activeFocus);
        verify(slider.focused);
        verify(slider.labelShown, "its number shows");
    }

    function test_opened_by_the_pointer_nothing_is_lit() {
        const [view, slider] = suite.opened(false);
        verify(view.activeFocus, "the keyboard waits on the panel");
        verify(!slider.focused);
        verify(!slider.labelShown, "no number");
    }

    function test_after_a_pointer_opening_the_first_tab_lands_on_the_output_slider() {
        const [view, slider] = suite.opened(false);
        keyClick(Qt.Key_Tab);
        verify(slider.activeFocus);
        verify(slider.labelShown);
    }

    SignalSpy {
        id: moves

        signalName: "outputMoved"
    }

    function test_after_a_pointer_opening_the_first_arrow_lands_without_moving_the_level() {
        const [view, slider] = suite.opened(false);
        moves.clear();
        moves.target = view;
        keyClick(Qt.Key_Right);
        verify(slider.activeFocus);
        compare(moves.count, 0);
        keyClick(Qt.Key_Right);
        compare(moves.count, 1, "the next arrow moves it");
    }
}
