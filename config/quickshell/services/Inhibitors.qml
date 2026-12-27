pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import "inhibitors.js" as Locks

// The apps that won't let the machine go: logind's inhibitor locks that block a shut down
// (`inhibitors.js`), which an app takes while it holds work it would lose (an editor's unsaved
// file, a running upgrade). Read when asked, with one bus call: as the power menu opens, as a held
// action starts, and while the menu waits on them; logind says nothing when a lock is taken or let
// go. A call that fails or doesn't answer leaves them not known, never "none", and keeps the list
// the last answer gave.
Singleton {
    id: root

    // `{ who, why, pid, pids, … }` for each app holding a blocking lock, as the last read that
    // answered gave them; empty until one has.
    property var blocking: []
    // Whether the last read answered: until it does, or when it failed, what blocks isn't known.
    property bool known: false
    // A read is under way.
    readonly property bool reading: reader.running

    // A read has ended, answered or not.
    signal read

    // Reads them again; a read under way is let finish.
    function refresh(): void {
        if (!reader.running)
            reader.running = true;
    }

    // The answer is read once both its words and its exit are in, whichever comes last.
    Process {
        id: reader

        property string answer: ""
        property bool heard: false
        property int code: -1

        function conclude(): void {
            if (!reader.heard || reader.code < 0)
                return;
            root.known = reader.code === 0 && Locks.answered(reader.answer);
            if (root.known)
                root.blocking = Locks.blocking(Locks.parse(reader.answer));
            root.read();
        }

        command: ["busctl", "--json=short", "call", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "ListInhibitors"]
        stdout: StdioCollector {
            onStreamFinished: {
                reader.answer = text;
                reader.heard = true;
                reader.conclude();
            }
        }
        onStarted: {
            reader.answer = "";
            reader.heard = false;
            reader.code = -1;
        }
        onExited: code => {
            reader.code = code;
            reader.conclude();
        }
    }
}
