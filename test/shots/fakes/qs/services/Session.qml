pragma Singleton
import QtQuick

// Stand-in for Session: locked, up 3 days and 4 hours, its last start 38 s, and every action only
// logged and kept in `calls`, `[name, anyway]` each, for a test to read. A test may unlock and
// lock it again.
QtObject {
    id: root

    property bool locked: true
    readonly property real uptime: 274000
    property real startSeconds: 38
    property bool asksAtStart: false
    property var lockedFrom: null
    property var calls: []

    signal refused(string action)

    function called(name: string, anyway: bool): void {
        root.calls = root.calls.concat([[name, anyway]]);
        console.log(`session: ${name}${anyway ? " anyway" : ""}`);
    }

    function readUptime(): void {
    }

    function readStart(): void {
    }

    function lock(): void {
        root.called("lock", false);
    }

    function lockFrom(screen: string, look: var): void {
        root.lockedFrom = {
            screen: screen,
            look: look
        };
        root.called("lockFrom", false);
    }

    function unlock(): void {
        root.called("unlock", false);
    }

    function suspend(): void {
        root.called("suspend", false);
    }

    function logout(): void {
        root.called("logout", false);
    }

    function reboot(anyway: bool): void {
        root.called("reboot", anyway);
    }

    function poweroff(anyway: bool): void {
        root.called("poweroff", anyway);
    }
}
