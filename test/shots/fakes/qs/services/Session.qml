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
    property bool secure: false
    // The reboot or power off sent and not refused, as the real one keeps it (`UnderWay`); a test
    // empties it for one whose limit passed.
    property string going: ""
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

    // Locked, then the panel closed, in the real one's order.
    function lock(): void {
        root.called("lock", false);
        root.locked = true;
        Panels.close();
    }

    function lockFrom(screen: string, look: var): void {
        root.lockedFrom = {
            screen: screen,
            look: look
        };
        root.called("lockFrom", false);
        root.locked = true;
        Panels.close();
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
        root.leave("reboot", anyway);
    }

    function poweroff(anyway: bool): void {
        root.leave("poweroff", anyway);
    }

    // A second one while one is under way is dropped, as the real one drops it.
    function leave(action: string, anyway: bool): void {
        if (root.going !== "")
            return;
        root.going = action;
        root.called(action, anyway);
    }

    // logind refused the one under way: nothing was stopped. Emptied before `refused`, as the real
    // one empties it.
    function refuse(): void {
        const action = root.going;
        root.going = "";
        root.refused(action);
    }
}
