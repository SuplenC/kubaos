pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import "inhibitors.js" as Locks

// The apps that won't let the machine go: logind's inhibitor locks that block a shut down
// (`inhibitors.js`), which an app takes while it holds work it would lose (an editor's unsaved
// file, a running upgrade). Read when asked, as the power menu opens, with one bus call: logind
// says nothing when a lock is taken or let go.
Singleton {
    id: root

    // `{ who, why, pid, … }` for each app holding a blocking lock, as last read.
    property var blocking: []

    function read(): void {
        reader.running = true;
    }

    Process {
        id: reader

        command: ["busctl", "--json=short", "call", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "ListInhibitors"]
        stdout: StdioCollector {
            onStreamFinished: root.blocking = Locks.blocking(Locks.parse(text))
        }
    }
}
