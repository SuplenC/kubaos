import QtQuick

// Stand-in for a PipeWire node, with the fields the shell reads.
QtObject {
    property int id: 0
    property string name: ""
    property string description: ""
    property string nickname: ""
    property bool isSink: false
    property bool isStream: false
    // An audio device's flags by default; a node that is both, `Audio/Duplex`, sets them itself.
    property int type: PwNodeType.Audio | (isSink ? PwNodeType.Sink : PwNodeType.Source) | (isStream ? PwNodeType.Stream : 0)
    property bool ready: true
    property PwNodeAudio audio: null
    property var properties: ({})
}
