pragma Singleton
import QtQuick

// Stand-in for Inhibitors: nothing holds the machine, unless a shot or a test gives it the apps
// that won't quit (`blocking`, the Power menu page's Zed and kitty). A read answers at once with
// what it holds; a test may hold it (`answers: false`) and answer later (`answer`), or make it
// fail (`fails`).
QtObject {
    id: root

    property var blocking: []
    property bool known: true
    property bool reading: false
    // Whether a read answers at once.
    property bool answers: true
    // Whether a read fails: nothing known, and `blocking` kept as the last answer gave it.
    property bool fails: false
    // How many reads were asked for.
    property int reads: 0
    // What the next answer holds, `blocking` itself unless a test gives another.
    property var next: null

    signal read

    function refresh(): void {
        root.reads += 1;
        root.reading = true;
        if (root.answers)
            root.answer();
    }

    function answer(): void {
        root.known = !root.fails;
        if (root.next !== null && !root.fails)
            root.blocking = root.next;
        root.reading = false;
        root.read();
    }
}
