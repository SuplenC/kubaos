import QtQuick
import QtTest
import "../../config/quickshell/modules/bar" as Bar

// A circle of the mute pill and now playing under the wheel: a notch up or down steps once, a
// touchpad's small turns step once they make a notch, and a mostly sideways swipe not at all.
TestCase {
    id: suite

    name: "PillCircle"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 200
    // design-allow(size): a test's fixture, not a design value.
    height: 200
    visible: true

    Component {
        id: circleOf

        Bar.PillCircle {
            wheels: true
        }
    }

    SignalSpy {
        id: scrolls

        signalName: "scrolled"
    }

    function test_the_wheel_steps_up_or_down_and_a_sideways_swipe_not_at_all() {
        const circle = createTemporaryObject(circleOf, suite);
        scrolls.target = circle;
        scrolls.clear();

        mouseWheel(circle, circle.width / 2, circle.height / 2, 120, 0);
        compare(scrolls.count, 0);

        mouseWheel(circle, circle.width / 2, circle.height / 2, 0, 120);
        mouseWheel(circle, circle.width / 2, circle.height / 2, 0, -120);
        compare(scrolls.count, 2);
        compare(scrolls.signalArguments[0][0], 1);
        compare(scrolls.signalArguments[1][0], -1);
    }

    function test_small_turns_step_once_they_make_a_notch() {
        const circle = createTemporaryObject(circleOf, suite);
        scrolls.target = circle;
        scrolls.clear();

        for (let i = 0; i < 3; i++)
            mouseWheel(circle, circle.width / 2, circle.height / 2, 0, 30);
        compare(scrolls.count, 0);
        mouseWheel(circle, circle.width / 2, circle.height / 2, 0, 30);
        compare(scrolls.count, 1);
        compare(scrolls.signalArguments[0][0], 1);
    }

    function test_a_swipe_more_sideways_than_up_steps_nothing() {
        const circle = createTemporaryObject(circleOf, suite);
        scrolls.target = circle;
        scrolls.clear();

        for (let i = 0; i < 4; i++)
            mouseWheel(circle, circle.width / 2, circle.height / 2, 40, -38);
        compare(scrolls.count, 0);
    }
}
