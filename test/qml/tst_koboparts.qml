import QtQuick
import QtTest
import KubaOS.Components as K

// Kōbō's parts made already picked or done stand settled from their first frame, and they act on
// a click: a choice card picks, a done stepper step goes back, a step that takes no press takes
// none. A set of choice cards is one Tab stop its arrows move through, picking in a set of one.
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

    Component {
        id: groupComponent

        // Four cards in two rows, the second disabled unless told otherwise, each picking itself
        // when it is told to.
        K.ChoiceGroup {
            id: group

            property string picks: "one"
            property int chosen: 2
            property int disabledCard: 1

            // design-allow(size): a test's fixture, not a design value.
            width: 720

            Repeater {
                model: 4

                K.ChoiceCard {
                    required property int index

                    title: "Card " + index
                    picks: group.picks
                    enabled: index !== group.disabledCard
                    checked: group.chosen === index
                    onPicked: group.chosen = index
                }
            }
        }
    }

    Component {
        id: growingComponent

        // Cards a Repeater makes from a model that can gain one at its top.
        K.ChoiceGroup {
            id: growing

            property alias names: names
            property string chosen: "A"

            // design-allow(size): a test's fixture, not a design value.
            width: 720

            Repeater {
                model: ListModel {
                    id: names

                    ListElement {
                        name: "A"
                    }
                    ListElement {
                        name: "B"
                    }
                }

                K.ChoiceCard {
                    required property string name

                    title: name
                    checked: growing.chosen === name
                    onPicked: growing.chosen = name
                }
            }
        }
    }

    Component {
        id: beforeComponent

        K.Button {
            text: "Before"
        }
    }

    property Item before: null

    // The group made and laid out, with a button before it to Tab from.
    function made(props) {
        const before = createTemporaryObject(beforeComponent, suite);
        suite.before = before;
        const group = createTemporaryObject(groupComponent, suite, Object.assign({
            // design-allow(size): a test's fixture, not a design value.
            y: 100
        }, props ?? {}));
        tryVerify(() => group.cards.length === 4 && group.cards[3].width > 0, 5000, "the cards laid out");
        before.forceActiveFocus();
        return group;
    }

    function test_tab_lands_on_a_set_of_ones_picked_card() {
        const group = made();

        keyClick(Qt.Key_Tab);

        verify(group.cards[2].activeFocus);
    }

    function test_tab_lands_on_the_first_enabled_card_with_nothing_picked() {
        const group = made({
            picks: "many",
            chosen: -1
        });

        keyClick(Qt.Key_Tab);

        verify(group.cards[0].activeFocus);
        keyClick(Qt.Key_Tab);
        verify(!group.cards[2].activeFocus, "the set is one stop");
    }

    function test_the_arrows_pick_as_they_go_in_a_set_of_one_past_a_disabled_card() {
        const group = made();
        keyClick(Qt.Key_Tab);

        keyClick(Qt.Key_Left);
        compare(group.chosen, 0, "← skips the disabled card a place back");
        verify(group.cards[0].activeFocus);
        keyClick(Qt.Key_J);
        compare(group.chosen, 2, "j goes down a row");
        keyClick(Qt.Key_End);
        compare(group.chosen, 3);
        keyClick(Qt.Key_Up);
        compare(group.chosen, 0, "↑ goes up a row, past the disabled card");
        keyClick(Qt.Key_End);
        keyClick(Qt.Key_Home);
        compare(group.chosen, 0);
    }

    function test_down_and_j_go_a_row_down_in_two_columns() {
        const group = made({
            chosen: 0,
            disabledCard: -1
        });
        keyClick(Qt.Key_Tab);

        keyClick(Qt.Key_J);
        compare(group.chosen, 2, "j goes down a row");
        keyClick(Qt.Key_Home);
        keyClick(Qt.Key_Down);
        compare(group.chosen, 2, "↓ goes down a row");
    }

    function test_a_card_clicked_in_a_set_of_many_is_where_tab_comes_in() {
        const group = made({
            picks: "many",
            chosen: -1
        });

        mouseClick(group.cards[2]);
        suite.before.forceActiveFocus();
        keyClick(Qt.Key_Tab);

        verify(group.cards[2].activeFocus, "the keyboard comes in on the third card");
    }

    function test_tab_comes_in_on_a_card_gained_at_the_top_with_nothing_picked() {
        const before = createTemporaryObject(beforeComponent, suite);
        const group = createTemporaryObject(growingComponent, suite, {
            chosen: "",
            // design-allow(size): a test's fixture, not a design value.
            y: 100
        });
        tryVerify(() => group.cards.length === 2);
        group.names.insert(0, {
            name: "X"
        });
        tryVerify(() => group.cards.length === 3);
        wait(0);

        before.forceActiveFocus();
        keyClick(Qt.Key_Tab);

        verify(group.cards.find(card => card.title === "X").activeFocus, "the keyboard comes in on the new first card");
    }

    function test_a_card_gained_at_the_top_is_first_for_the_keys() {
        const group = createTemporaryObject(growingComponent, suite);
        tryVerify(() => group.cards.length === 2);
        group.names.insert(0, {
            name: "X"
        });
        tryVerify(() => group.cards.length === 3);

        group.cards.find(card => card.title === "A").forceActiveFocus();
        keyClick(Qt.Key_Left);

        compare(group.chosen, "X", "← from A reaches the card above it in the order");
    }

    function test_the_arrows_only_move_in_a_set_of_many_and_space_turns_a_card() {
        const group = made({
            picks: "many",
            chosen: -1
        });
        keyClick(Qt.Key_Tab);

        keyClick(Qt.Key_Right);
        verify(group.cards[2].activeFocus, "→ skips the disabled card");
        compare(group.chosen, -1);
        keyClick(Qt.Key_Space);
        compare(group.chosen, 2);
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

    // The glow copies the card holds in its lit parts that draw nothing: those hidden, or with
    // `parentHidden`, those whose parent is hidden.
    function unseenCopies(item, parentHidden) {
        let copies = 0;
        for (const child of item.children) {
            const lit = child.kept !== undefined && child.copy !== undefined;
            if (lit && (parentHidden ? !child.parent.visible : !child.visible))
                copies += child.children.filter(made => made.ring !== undefined).length;
            copies += unseenCopies(child, parentHidden);
        }
        return copies;
    }

    function test_a_picked_md_card_holds_no_glow_copies_it_does_not_draw() {
        const card = createTemporaryObject(cardComponent, suite, {
            checked: true
        });
        waitForRendering(card);

        compare(unseenCopies(card, false), 0);
    }

    function test_a_picked_lg_card_holds_none_for_its_hidden_md_title_and_mark() {
        const card = createTemporaryObject(cardComponent, suite, {
            size: "Lg",
            checked: true
        });
        waitForRendering(card);

        compare(unseenCopies(card, true), 0);
    }

    // The icon tile `item` holds, or null.
    function iconTile(item) {
        for (const child of item.children) {
            if (child.letterStyle !== undefined)
                return child;
            const found = iconTile(child);
            if (found)
                return found;
        }
        return null;
    }

    function test_a_disabled_lg_cards_tile_symbol_is_grey() {
        const card = createTemporaryObject(cardComponent, suite, {
            size: "Lg",
            checked: true,
            enabled: false
        });
        const tile = iconTile(card);

        verify(tile);
        compare(tile.ink, card.grey, "the card's grey, as its words and foot");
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

    function test_a_rail_steps_light_its_owner_keeps_is_drawn_as_given() {
        const step = createTemporaryObject(stepComponent, suite, {
            box: "rail"
        });

        step.light = 0.4;

        compare(step.level, 0.4, "no move of its own trails the owner's");
        step.light = -1;
        compare(step.level, step.ownLight);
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
