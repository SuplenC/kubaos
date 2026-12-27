pragma Singleton

import QtQuick

// Stand-in for ShellState in the audio service's tests: the audio default and each side's own
// device, kept in memory.
QtObject {
    property string audioDefault: ""
    property string audioOutput: ""
    property string audioInput: ""
}
