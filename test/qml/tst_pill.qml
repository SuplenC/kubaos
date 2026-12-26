import QtQuick
import QtTest
import KubaOS.Components as K

// A pill's content coming and going: rooms that open and close with the gap beside them, words
// that change as one room, and a pill's clicks.
Item {
    id: root

    width: K.Tokens.size.menu
    height: K.Tokens.size.bar

    K.Pill {
        id: pill

        property int clicks: 0
        property int rightClicks: 0
        property int steps: 0

        interactive: true
        onClicked: pill.clicks += 1
        onRightClicked: pill.rightClicks += 1
        onScrolled: steps => pill.steps += steps

        Item {
            implicitWidth: K.Tokens.icon.s16
            implicitHeight: K.Tokens.icon.s16
        }

        K.PillRoom {
            id: room

            Item {
                implicitWidth: K.Tokens.icon.s24
                implicitHeight: K.Tokens.icon.s16
            }
        }

        K.PillWords {
            id: words

            text: "PL"
        }
    }

    TestCase {
        name: "Pill"
        when: windowShown

        function init(): void {
            room.shown = true;
            words.text = "PL";
            K.Motion.reduced = false;
            wait(K.Tokens.duration.medium + 100);
            pill.clicks = 0;
            pill.rightClicks = 0;
            pill.steps = 0;
        }

        function cleanup(): void {
            K.Motion.reduced = false;
        }

        function test_a_closed_room_takes_its_gap_with_it(): void {
            const whole = pill.implicitWidth;

            room.shown = false;

            tryCompare(pill, "implicitWidth", whole - K.Tokens.icon.s24 - K.Tokens.space.s8);
        }

        function test_a_room_closes_through_widths_between(): void {
            const whole = pill.implicitWidth;

            room.shown = false;

            tryVerify(() => pill.implicitWidth < whole && pill.implicitWidth > whole - K.Tokens.icon.s24 - K.Tokens.space.s8);
        }

        function test_changed_words_leave_as_the_new_ones_arrive(): void {
            words.text = "Polish";

            compare(words.was, "PL");
            tryCompare(words, "was", "");
            compare(words.said, "Polish");
            compare(words.open, 1);
        }

        function test_with_reduced_motion_content_changes_at_once(): void {
            K.Motion.reduced = true;

            words.text = "EN";
            room.shown = false;

            compare(words.was, "");
            compare(room.open, 0);
        }

        function test_it_hears_both_buttons_and_the_wheel(): void {
            mouseClick(pill);
            mouseClick(pill, pill.width / 2, pill.height / 2, Qt.RightButton);
            mouseWheel(pill, pill.width / 2, pill.height / 2, 0, 120);

            compare(pill.clicks, 1);
            compare(pill.rightClicks, 1);
            compare(pill.steps, 1);
        }

        function test_it_is_never_a_stop_for_tab(): void {
            verify(!pill.pointer.activeFocusOnTab);
        }
    }
}
