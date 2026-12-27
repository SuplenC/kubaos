import QtQuick
import KubaOS.Components as K

// The hairline between two of the bar's groups, with the room either side of it: `space.s12` from
// the ink, of which a lone symbol's own room is a part.
Item {
    id: root

    // Whether what ends the group before it, and what starts the one after, is a lone symbol.
    property bool afterLone: false
    property bool beforeLone: false
    property real before: K.Tokens.space.s12 - (root.afterLone ? K.Tokens.space.s4 : 0)
    property real after: K.Tokens.space.s12 - (root.beforeLone ? K.Tokens.space.s4 : 0)
    // Whether the line itself is drawn: workspaces that end in a hairline of their own need no other.
    property bool drawn: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    width: root.before + root.after + (root.drawn ? line.width : 0)
    height: K.Tokens.size.bar_row

    Rectangle {
        id: line

        visible: root.drawn
        x: root.before
        y: K.Look.centre(root.height - height, root.dpr)
        width: K.Look.hairline(root.dpr)
        height: K.Tokens.size.bar_divider
        color: K.Look.alpha(K.Tokens.color.on_surface, K.Tokens.opacity.bar_divider)
    }
}
