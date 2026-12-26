pragma Singleton
import QtQuick

// Stand-in for Panels: the drivers open a panel by setting `current` and `screen`.
QtObject {
    id: root

    property string current: ""
    property var screen: null
    // Opened by itself, leaving the keyboard where it was.
    property bool quiet: false

    signal closed

    function open(name: string): void {
        root.current = name;
    }

    function openQuietly(name: string): void {
        root.current = name;
        root.quiet = true;
    }

    function close(): void {
        console.log("panels: close");
        root.current = "";
        root.quiet = false;
    }

    function toggle(name: string): void {
        root.current = root.current === name ? "" : name;
    }
}
