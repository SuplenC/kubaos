pragma Singleton
import QtQuick

// Stand-in for Updates: a KubaOS update waiting, and Shinjuku 0.1.3 installed, waiting for a
// restart (a shot clears `restartWaits` for the menu with nothing waiting).
QtObject {
    readonly property string stateFile: "/nonexistent/run/kubaos-updates.json"
    readonly property string update: "26.10.2"
    readonly property string upgrade: ""
    readonly property string upgradeCodename: ""
    readonly property int aptSecurity: 0
    readonly property bool available: true
    property bool restartWaits: true
    readonly property var release: ({
            version: "0.1.3",
            codename: "shinjuku"
        })

    function readWaiting(): void {
    }

    function run(command: string): void {
    }

    function parse(text: string): var {
        return ({});
    }
}
