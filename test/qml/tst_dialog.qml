import QtQuick
import QtTest
import KubaOS.Components as K

// A dialog takes the keyboard as its scrim opens, keeps it inside, and answers Enter and Esc with
// its buttons, once each; its scrim stays on screen until it has faded out.
TestCase {
    id: suite

    name: "Dialog"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    // design-allow(size): a test's fixture, not a design value.
    height: 600
    visible: true

    K.Scrim {
        id: scrim

        anchors.fill: parent
        open: false

        K.Dialog {
            id: dialog

            takesFocus: false
            caller: "KubaOS"
            title: "Authentication required"
            body: "Installing btop needs your password."
            bar: K.ButtonBar {
                antagonists: [
                    K.Button {
                        id: cancel

                        text: "Cancel"
                    }
                ]
                protagonists: [
                    K.Button {
                        id: authenticate

                        text: "Authenticate"
                    }
                ]
            }

            K.Labelled {
                id: labelled

                label: "Password"

                K.Field {
                    id: field
                }
            }
        }
    }

    SignalSpy {
        id: accepted

        target: authenticate
        signalName: "activated"
    }

    SignalSpy {
        id: backed

        target: cancel
        signalName: "activated"
    }

    function init() {
        scrim.open = true;
        dialog.initialFocus.forceActiveFocus();
        accepted.clear();
        backed.clear();
    }

    function test_it_starts_on_what_it_asks_for() {
        compare(dialog.tabStops(labelled).length, 1);
        verify(dialog.isInside(dialog.Window.activeFocusItem, field));
    }

    function test_enter_in_its_field_presses_the_lead_protagonist_once() {
        keyClick(Qt.Key_Return);
        compare(accepted.count, 1);
        compare(backed.count, 0);
    }

    function test_escape_presses_the_lead_antagonist_once() {
        keyClick(Qt.Key_Escape);
        compare(backed.count, 1);
        compare(accepted.count, 0);
    }

    function test_tab_goes_round_and_never_leaves() {
        keyClick(Qt.Key_Tab);
        verify(cancel.activeFocus);
        keyClick(Qt.Key_Tab);
        verify(authenticate.activeFocus);
        keyClick(Qt.Key_Tab);
        verify(dialog.isInside(dialog.Window.activeFocusItem, field));
        keyClick(Qt.Key_Backtab);
        verify(authenticate.activeFocus);
    }

    function test_it_grows_with_what_it_asks_for() {
        const before = dialog.height;
        labelled.note = "That didn't work.";
        tryVerify(() => dialog.height > before);
        labelled.note = "";
        tryCompare(dialog, "height", before);
    }

    function test_its_scrim_shows_until_it_has_faded_out() {
        tryCompare(scrim, "shown", 1);
        scrim.open = false;
        verify(scrim.showing);
        tryCompare(scrim, "showing", false);
    }

    function test_it_stands_in_the_middle_on_its_room() {
        tryCompare(scrim, "rise", 0);
        compare(dialog.width, K.Tokens.size.dialog);
        compare(dialog.x, (scrim.width - dialog.width) / 2);
        verify(dialog.height >= dialog.least);
    }
}
