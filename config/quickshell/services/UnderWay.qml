import QtQuick

// The reboot or power off under way, for Session: sent, it stays under way until `dot-session`
// refuses it or `limit` passes. A `dot-session` that exits 0 has only handed the request to
// logind, which may still wait on the apps' delay locks before anything stops, so it stays under
// way then too.
QtObject {
    id: root

    // "reboot", "poweroff", or empty.
    property string action: ""
    // `dot-session` has exited since `action` was sent.
    property bool exited: false
    // How long a restart or shut down that logind took stays under way: logind waits on the apps'
    // delay locks for up to its `InhibitDelayMaxSec` (30 s with the drop-in Ubuntu ships, 5 s by
    // default), then stops the session and the shell with it. One still here after this has hung,
    // and the dark it keeps may go. A test shortens it.
    property int limit: 60000

    // Refused, or `dot-session` never started: nothing was stopped.
    signal refused(string action)

    // Takes `action` as the one under way, unless one already is.
    function send(action: string): bool {
        if (root.action !== "")
            return false;
        root.action = action;
        root.exited = false;
        return true;
    }

    // `dot-session` exited with `code`. Quickshell's Process says so before it says it stopped
    // (`stopped`).
    function ended(code: int): void {
        root.exited = true;
        if (code === 0)
            hung.restart();
        else
            root.drop();
    }

    // The process stopped: with no exit before, it never started.
    function stopped(): void {
        if (root.action !== "" && !root.exited)
            root.drop();
    }

    // Cleared before `refused`, so whoever hears it finds nothing under way.
    function drop(): void {
        const action = root.action;
        root.action = "";
        root.refused(action);
    }

    readonly property Timer hung: Timer {
        interval: root.limit
        onTriggered: root.action = ""
    }
}
