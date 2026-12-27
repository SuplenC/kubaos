import QtQuick

// Stand-in for a node's audio: its mute and volumes, set as they are written.
QtObject {
    property bool muted: false
    property real volume: 0
    property var volumes: []
    property var channels: []
}
