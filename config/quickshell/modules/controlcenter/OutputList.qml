import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services

// The Output tab: every output, each row's icon and subtitle naming how it is attached, the one
// playing checked. Enter sends the sound there, the output's own device over the Audio panel's
// default; the default's own output puts it back on the default. The mic and the rest live in the
// Audio panel.
K.ScrollingList {
    id: root

    function pick(device): void {
        Audio.setOwnOutput(device.name === (Audio.chosen?.output?.node ?? "") ? "" : device.name);
    }

    focused: list.activeFocus

    K.ListRows {
        id: list

        anchors.fill: parent
        // The well's padding above the first row and below the last, scrolled with them.
        topMargin: K.Tokens.space.s12
        bottomMargin: K.Tokens.space.s12
        model: ScriptModel {
            values: Audio.sinks
        }
        highlightShown: activeFocus
        onActivated: index => root.pick(Audio.sinks[index])

        delegate: K.ListRow {
            id: entry

            required property var modelData
            required property int index

            readonly property bool isDefault: entry.modelData === Audio.sink
            readonly property string connection: Audio.connectionName(entry.modelData)

            width: ListView.view.width
            icon: Audio.connectionIcon(entry.modelData)
            title: Audio.label(entry.modelData)
            // The connection, then the default's note; one message each, so a translation can
            // order them.
            subtitle: !entry.isDefault ? entry.connection : entry.connection === "" ? qsTr("Default output") : qsTr("%1 · Default output").arg(entry.connection)
            checkable: true
            checked: entry.isDefault
            selected: entry.ListView.isCurrentItem && entry.ListView.view.highlightShown
            onActivated: root.pick(entry.modelData)
        }
    }
}
