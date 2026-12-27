pragma Singleton
import QtQuick

// Stand-in for Panels: the drivers open a panel by setting `current` and `screen`; a close is
// only logged and counted (`closes`), for a test to close what it opened.
QtObject {
    id: root

    property string current: ""
    property var screen: null
    // Opened by itself, leaving the keyboard where it was.
    property bool quiet: false
    property int closes: 0
    // Opened by a key, lighting where the keyboard lands; the drivers open by the pointer.
    property bool keyed: false

    signal closed

    function open(name: string): void {
        root.current = name;
    }

    function openQuietly(name: string): void {
        root.current = name;
        root.quiet = true;
    }

    function close(): void {
        root.closes += 1;
        console.log("panels: close");
        root.current = "";
        root.quiet = false;
    }

    function toggle(name: string): void {
        root.current = root.current === name ? "" : name;
    }
}
