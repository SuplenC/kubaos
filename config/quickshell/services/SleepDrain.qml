pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import "sleepdrain.js" as Drain

// What the battery drains asleep, measured: the battery's energy as logind says the machine goes
// to sleep and again once it is back (`PrepareForSleep`, waited for with `busctl wait`), each sleep
// kept in `ShellState`, the last few. The power menu says from them how long the battery would
// last asleep, and nothing until a sleep has been measured; with no battery, nothing is heard.
Singleton {
    id: root

    // How many hours the battery's energy now lasts asleep, or -1 until a sleep is measured.
    readonly property real hoursAsleep: Battery.available ? Drain.hoursAsleep(ShellState.sleepDrains, Battery.device?.energy ?? 0) : -1
    // The same in words, "about 9 days asleep", or empty.
    readonly property string said: Drain.asleepFor(root.hoursAsleep)
    // The moment it went to sleep, `{ at, wh }`, until it is back and the battery read again.
    property var before: null
    // Back from a sleep: the battery's next reading ends it.
    property var waking: null

    function asleep(going: bool): void {
        const now = {
            at: Date.now(),
            wh: Battery.device?.energy ?? 0
        };
        if (going) {
            root.before = Battery.charging ? null : now;
            root.waking = null;
            return;
        }
        root.waking = root.before;
        root.before = null;
        settle.restart();
    }

    function note(): void {
        if (root.waking === null)
            return;
        const one = Battery.charging ? null : Drain.sleep(root.waking, {
            at: Date.now(),
            wh: Battery.device?.energy ?? 0
        });
        root.waking = null;
        settle.stop();
        if (one !== null)
            ShellState.sleepDrains = Drain.kept(ShellState.sleepDrains, one);
    }

    // UPower reads the battery again once the machine is back: that reading ends the sleep.
    Connections {
        target: Battery.device
        enabled: root.waking !== null

        function onEnergyChanged(): void {
            root.note();
        }
    }

    // Or, if UPower has nothing new, the reading there is a while after waking.
    Timer {
        id: settle

        // design-allow(duration): how long UPower may take to read the battery after a wake.
        interval: 60000
        onTriggered: root.note()
    }

    // logind's word that the machine goes to sleep (true) or is back (false), one at a time: the
    // wait ends with the signal, and starts again for the next. A wait that fails isn't started
    // again, so a bus that can't answer leaves the drain unmeasured.
    Process {
        id: listening

        property bool failed: false

        function listen(): void {
            if (Battery.available && !listening.failed && !listening.running)
                listening.running = true;
        }

        command: ["busctl", "--system", "wait", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "PrepareForSleep"]
        stdout: StdioCollector {
            onStreamFinished: {
                const heard = text.match(/\b(true|false)\b/);
                if (heard)
                    root.asleep(heard[1] === "true");
            }
        }
        onExited: code => {
            if (code !== 0)
                listening.failed = true;
            else
                Qt.callLater(listening.listen);
        }
    }

    Connections {
        target: Battery

        function onAvailableChanged(): void {
            listening.listen();
        }
    }

    Component.onCompleted: listening.listen()
}
