import QtQuick
import QtTest
import "../../config/quickshell/modules/polkit"

// What the prompt learns of the security key from PAM's messages: that one with a fingerprint
// sensor answers too, that a finger wasn't one it knows, and what to say meanwhile.
TestCase {
    id: suite

    name: "Polkit"

    component Flow: QtObject {
        property string inputPrompt: ""
        property bool isResponseRequired: false
        property string supplementaryMessage: ""

        function says(words: string): void {
            isResponseRequired = false;
            inputPrompt = "";
            supplementaryMessage = words;
        }

        function asks(prompt: string): void {
            inputPrompt = prompt;
            isResponseRequired = true;
        }
    }

    Component {
        id: flows

        Flow {}
    }

    Conversation {
        id: conversation
    }

    function init() {
        conversation.flow = createTemporaryObject(flows, suite);
    }

    function cleanup() {
        conversation.flow = null;
    }

    function test_with_no_key_there_is_no_reader() {
        conversation.flow.asks("Password: ");

        compare(conversation.asked, "Password");
        verify(!conversation.reader);
        verify(!conversation.unknown);
    }

    function test_the_cue_says_a_reader_waits_for_a_finger() {
        conversation.flow.says(conversation.finger);

        verify(conversation.reader);
        verify(!conversation.unknown);
        compare(conversation.note, conversation.finger);
    }

    function test_asking_after_the_cue_is_a_finger_not_recognised() {
        conversation.flow.says(conversation.finger);
        conversation.flow.asks("Please enter the PIN: ");

        verify(conversation.unknown);
        compare(conversation.note, "");
        compare(conversation.asked, "Please enter the PIN");
    }

    function test_a_key_typed_clears_the_miss_and_keeps_the_reader() {
        conversation.flow.says(conversation.finger);
        conversation.flow.asks("Please enter the PIN: ");
        conversation.typed();
        conversation.flow.says(conversation.touch);

        verify(conversation.reader);
        verify(!conversation.unknown);
        compare(conversation.note, conversation.touch);
        compare(conversation.asked, "Please enter the PIN");

        conversation.flow.asks("Password: ");

        verify(!conversation.unknown);
    }

    function test_a_key_that_only_takes_a_pin_is_no_reader() {
        conversation.flow.asks("Please enter the PIN: ");
        conversation.flow.says(conversation.touch);

        verify(!conversation.reader);
        compare(conversation.note, conversation.touch);
    }

    function test_pam_s_other_messages_stay_while_it_asks() {
        conversation.flow.says("Your password expires in 3 days");
        conversation.flow.asks("Password: ");

        compare(conversation.note, "Your password expires in 3 days");
    }

    function test_the_next_request_starts_again() {
        conversation.flow.says(conversation.finger);
        conversation.flow.asks("Password: ");
        conversation.flow = null;
        verify(conversation.reader);
        verify(conversation.unknown);

        conversation.flow = createTemporaryObject(flows, suite);

        verify(!conversation.reader);
        verify(!conversation.unknown);
        compare(conversation.asked, "");
    }
}
