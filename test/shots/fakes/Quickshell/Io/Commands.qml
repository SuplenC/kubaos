pragma Singleton

import QtQuick

// The stand-in Processes' answers a test gives, by command line, every command line they were asked
// to run, in order, and the command lines whose runs stay open until `release`. A stand-in of the
// stand-ins, Quickshell has no such type.
QtObject {
    id: root

    property var given: ({})
    property var asked: []
    property var held: []

    signal released(string line)

    function release(line: string): void {
        root.released(line);
    }
}
