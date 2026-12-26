import QtQuick

// Stand-in for a PipeWire node, with the fields the shell reads.
QtObject {
    property int id: 0
    property string name: ""
    property string description: ""
    property string nickname: ""
    property bool isSink: false
    property bool isStream: false
    property bool ready: true
    property PwNodeAudio audio: null
    property var properties: ({})
}
