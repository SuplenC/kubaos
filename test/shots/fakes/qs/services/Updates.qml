pragma Singleton
import QtQuick

// Stand-in for Updates: a KubaOS update waiting, and an installed one waiting for a restart (a
// shot clears `restartWaits` for the menu with nothing waiting).
QtObject {
    readonly property string stateFile: "/nonexistent/run/kubaos-updates.json"
    readonly property string update: "26.10.2"
    readonly property string upgrade: ""
    readonly property string upgradeCodename: ""
    readonly property int aptSecurity: 0
    readonly property bool available: true
    property bool restartWaits: true

    function readWaiting(): void {
    }

    function run(command: string): void {
    }

    function parse(text: string): var {
        return ({});
    }
}
