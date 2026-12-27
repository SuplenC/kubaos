import QtQuick
import KubaOS.Components as K

// The bar's edge light: the line that lies lit along the glass's lower edge under the bar item
// whose card is open, and the card's echo of it along its own top edge. It is the Tabs' lit rail
// with no unlit rail under it, its ends square: by night `primary_core` with the content glow, by
// day `primary`, a step thicker, with no glow. Under the pointer it is dim (`lit` 0): `primary` at
// `opacity.track_lit`, with no glow (`EdgeRail`). Its owner gives it its place and its width.
Item {
    id: root

    // How brightly it burns: 0 unlit glass, 1 lit.
    property real signs: K.Look.signs
    // How far it has gone from the pointer's dim rail to the open item's light, 0 to 1.
    property real lit: 1

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool day: K.Tokens.mode === "light"

    height: K.Look.stroke(root.day ? K.Tokens.tabs.rail_day : K.Tokens.tabs.rail, root.dpr)

    // The content glow, as round an arc's stroke: the line blurred, as the mockup's drop shadow is.
    Repeater {
        model: root.signs * root.lit > 0 ? K.Look.arcGlow(root.height, root.dpr) : []

        Rectangle {
            required property var modelData

            x: -modelData.reach
            y: -modelData.reach
            width: root.width + modelData.reach * 2
            height: root.height + modelData.reach * 2
            radius: modelData.reach
            color: "transparent"
            border.width: modelData.reach
            border.color: K.Look.alpha(K.Tokens.color.primary, modelData.opacity * root.signs * root.lit)
        }
    }

    Rectangle {
        readonly property color full: root.day ? K.Tokens.color.primary : K.Look.mix(K.Tokens.color.primary_glass, K.Tokens.color.primary_core, root.signs)

        anchors.fill: parent
        color: K.Look.mix(K.Look.alpha(K.Tokens.color.primary, K.Tokens.opacity.track_lit), full, root.lit)
    }
}
