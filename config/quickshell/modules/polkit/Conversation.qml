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

    property bool reader: false
    property bool unknown: false
    // What PAM asked for last, without the colon it ends its prompt with: it clears its own prompt
    // as it is answered, while the dialog still shows the field it answered in.
    property string asked: ""
    // PAM's message. A cue says what the key waits for, so it goes once PAM asks for something else.
    readonly property string note: {
        const said = root.flow?.supplementaryMessage ?? "";
        const cue = said === root.finger || said === root.touch;
        return cue && root.flow.isResponseRequired ? "" : said;
    }

    // Whether a finger is waited for.
    property bool scanning: false

    // A key or an answer: the miss has been read.
    function typed(): void {
        root.unknown = false;
    }

    function hear(): void {
        if (root.flow?.supplementaryMessage !== root.finger)
            return;
        root.reader = true;
        root.unknown = false;
        root.scanning = true;
    }

    function ask(): void {
        if (!root.flow?.isResponseRequired)
            return;
        root.asked = root.flow.inputPrompt.replace(/:\s*$/, "");
        root.unknown = root.unknown || root.scanning;
        root.scanning = false;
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

        function onIsResponseRequiredChanged(): void {
            root.ask();
        }

        function onInputPromptChanged(): void {
            root.ask();
        }
    }
}
