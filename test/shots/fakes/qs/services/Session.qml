pragma Singleton
import QtQuick

// Stand-in for Session: locked, up 3 days and 4 hours, and every action only logged. A test may
// unlock and lock it again.
QtObject {
    property bool locked: true
    readonly property real uptime: 274000
    property var lockedFrom: null

    function readUptime(): void {
    }

    function lock(): void {
        console.log("session: lock");
    }

    function lockFrom(screen: string, look: var): void {
        console.log(`session: lock from the power menu's look on ${screen}`);
    }

    function unlock(): void {
        console.log("session: unlock");
    }

    function suspend(): void {
        console.log("session: suspend");
    }

    function logout(): void {
        console.log("session: logout");
    }

    function reboot(): void {
        console.log("session: reboot");
    }

    function poweroff(): void {
        console.log("session: poweroff");
    }
}
