pragma Singleton

import QtQuick

// Stand-in for Quickshell's PipeWire: the nodes, links and defaults a test sets, and nothing that
// reaches PipeWire. A preferred default is only kept: WirePlumber, not the shell, makes a node the
// default, a moment later, so a test moves the default itself.
QtObject {
    property PwNode defaultAudioSink: null
    property PwNode defaultAudioSource: null
    property PwNode preferredDefaultAudioSink: null
    property PwNode preferredDefaultAudioSource: null
    // Each `{ values }`, as Quickshell's object models are.
    readonly property QtObject nodes: QtObject {
        property var values: []
    }
    readonly property QtObject linkGroups: QtObject {
        property var values: []
    }
}
