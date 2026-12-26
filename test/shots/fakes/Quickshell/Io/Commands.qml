pragma Singleton

import QtQuick

// The stand-in Processes' answers a test gives, by command line, and every command line they were
// asked to run, in order. A stand-in of the stand-ins, Quickshell has no such type.
QtObject {
    property var given: ({})
    property var asked: []
}
