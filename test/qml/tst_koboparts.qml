import QtQuick
import QtTest
import KubaOS.Components as K

// Kōbō's parts made already picked or done stand settled from their first frame, and they act on
// a click: a choice card picks, a done stepper step goes back, a step that takes no press takes
// none.
TestCase {
    id: suite

    name: "KoboParts"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    visible: true
    // design-allow(size): a test's fixture, not a design value.
    height: 800

    Component {
        id: cardComponent

        K.ChoiceCard {
            // design-allow(size): a test's fixture, not a design value.
            width: 360
            title: "Developer tools"
            subtitle: "Compilers, Git and the language servers."
        }
    }

    Component {
        id: taskComponent

        K.Task {
            // design-allow(size): a test's fixture, not a design value.
            width: 360
            before: "Touch the key"
            line: "Unlock the disk with it."
        }
    }

    Component {
        id: stepperComponent

        K.Stepper {
            steps: ["Disk", "Account", "Install"]
            current: 1
        }
    }

    Component {
        id: stepComponent

        K.Step {
            // design-allow(size): a test's fixture, not a design value.
            width: 360
            title: "Network"
        }
    }

    function test_a_card_made_picked_is_lit_from_its_first_frame() {
        const card = createTemporaryObject(cardComponent, suite, {
            size: "Lg",
            picks: "many",
            checked: true
        });

        compare(card.pickedness, 1);
        compare(card.burn, 1);
        compare(card.lightness, 1);
    }

    function test_a_task_made_done_is_lit_from_its_first_frame() {
        const task = createTemporaryObject(taskComponent, suite, {
            done: true
        });

        compare(task.lit, 1);
        compare(task.popped, 1);
    }

    function test_a_click_on_a_card_picks_it() {
        const card = createTemporaryObject(cardComponent, suite);
        let picked = 0;
        card.picked.connect(() => picked += 1);

        mouseClick(card);

        compare(picked, 1);
    }

    function test_a_click_on_a_done_step_goes_back_to_it() {
        const stepper = createTemporaryObject(stepperComponent, suite);
        tryVerify(() => stepper.width > 0);
        let back = -1;
        stepper.back.connect(index => back = index);
        const done = stepper.childAt(1, stepper.height / 2);

        mousePress(stepper, 1, stepper.height / 2);
        compare(back, -1, "a press alone goes nowhere");
        mouseRelease(stepper, 1, stepper.height / 2);

        verify(done);
        compare(back, 0);
    }

    function test_a_step_that_takes_no_press_takes_no_click() {
        const step = createTemporaryObject(stepComponent, suite, {
            takesPress: false
        });
        let activated = 0;
        step.activated.connect(() => activated += 1);

        mouseClick(step);
        step.forceActiveFocus();
        keyClick(Qt.Key_Space);

        compare(activated, 0);
        verify(!step.hovered);
    }
}
