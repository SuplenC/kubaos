import QtQuick

// Stand-in for the lock's Auth: never reaches PAM. The lock driver sets the state it shows.
QtObject {
    property bool active: true
    property string message: ""
    property string keyMessage: ""
    property string keyState: ""
    property bool keyEnrolled: true
    property bool keyBroken: false
    property bool busy: false
    property bool fingerprintActive: false
    readonly property bool keyAvailable: keyEnrolled && !keyBroken
    property string pendingPassword: ""

    signal succeeded(bool byFinger)
    signal failed
    signal missed(string words)

    function submit(text: string): void {
    }

    function fail(text: string): void {
    }

    function startOthers(): void {
    }

    function startFingerprint(): void {
    }

    function startKey(): void {
    }
}
