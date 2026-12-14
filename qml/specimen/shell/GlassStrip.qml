import QtQuick
import KubaOS.Components as K

// Items on a short strip of the bar's glass as wide as they are, as the Floating layout lays them,
// with the edge light under the one at `lit`: the mockups' `onGlass`.
Item {
    id: root

    default property alias content: row.data
    // The item the light lies under, or null.
    property Item lit: null
    // Whether that item's card is open, its light at full, rather than the pointer on it.
    property bool opened: false
    readonly property real curve: root.height / 2
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    implicitWidth: row.implicitWidth + K.Tokens.space.s12 * 2
    implicitHeight: K.Tokens.size.bar_strip

    K.Glass {
        anchors.fill: parent
        radius: K.Tokens.radius.full
    }

    K.Row {
        id: row

        x: K.Tokens.space.s12
        y: K.Look.centre(root.height - row.implicitHeight, root.dpr)
        gap: K.Tokens.space.s8
        align: "centre"
        probe: null
    }

    K.EdgeRail {
        host: root
        under: root.lit

        Binding on lit {
            when: root.opened
            value: 1
        }
    }
}
