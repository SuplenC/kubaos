import QtQuick

// What PAM has said while it answers a polkit request, beyond what the request's `AuthFlow` still
// holds: whether a security key with a fingerprint sensor answers too, and whether the last finger
// on it was one it doesn't know. It keeps its answers once the request has gone, while the prompt
// fades out, and starts again with the next one.
//
// Both come from `pam_u2f`'s cue, as PAM tells nothing else of the key: the line that takes a finger
// sends its cue only once it has found a key with one enrolled, and PAM goes on to ask for a PIN or
// a password only once that line has failed. A scan that ran out of time fails the same way.
QtObject {
    id: root

    // The request's `AuthFlow`, or null between requests.
    property QtObject flow: null

    // The cues `system/70-bitwarden.sh` writes on `pam_u2f`'s lines: for a finger, and for a touch
    // after the key's PIN.
    readonly property string finger: "Touch the fingerprint sensor"
    readonly property string touch: "Touch the key to confirm the PIN"
    // What `pam_u2f` asks for the key's PIN with, less the colon; the prompt says PIN.
    readonly property string pin: "Please enter the PIN"

    property bool reader: false
    property bool unknown: false
    // What PAM asked for last, in the prompt's own word where it knows the question, else as PAM
    // wrote it without the colon it ends with: PAM clears its own prompt as it is answered, while
    // the dialog still shows the field it answered in.
    property string asked: ""
    // PAM's cue while the key waits for what it says, gone once PAM asks for something: the flow
    // keeps the message, and would show it again while PAM checks the answer.
    property string cue: ""
    // PAM's message: its cue, or anything else it says.
    readonly property string note: root.cued ? root.cue : root.said

    readonly property string said: root.flow?.supplementaryMessage ?? ""
    readonly property bool cued: root.said === root.finger || root.said === root.touch
    // Whether a finger is waited for.
    property bool scanning: false

    // A key or an answer: the miss has been read.
    function typed(): void {
        root.unknown = false;
    }

    function hear(): void {
        const said = root.flow?.supplementaryMessage ?? "";
        root.cue = said === root.finger || said === root.touch ? said : "";
        if (said !== root.finger)
            return;
        root.reader = true;
        root.unknown = false;
        root.scanning = true;
    }

    function ask(): void {
        if (!root.flow?.isResponseRequired)
            return;
        const prompt = root.flow.inputPrompt.replace(/:\s*$/, "");
        root.asked = prompt === root.pin ? "PIN" : prompt;
        root.unknown = root.unknown || root.scanning;
        root.scanning = false;
        root.cue = "";
    }

    onFlowChanged: {
        if (!root.flow)
            return;
        root.reader = false;
        root.unknown = false;
        root.scanning = false;
        root.asked = "";
        root.hear();
        root.ask();
    }

    property Connections heard: Connections {
        target: root.flow

        function onSupplementaryMessageChanged(): void {
            root.hear();
        }

        // PAM starts over with the finger, and the flow says nothing of a cue that reads as its last.
        function onAuthenticationFailed(): void {
            if (root.said === root.finger)
                root.hear();
        }

        function onIsResponseRequiredChanged(): void {
            root.ask();
        }

        function onInputPromptChanged(): void {
            root.ask();
        }
    }
}
