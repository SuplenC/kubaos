import QtQuick
import KubaOS.Components as K

// The capsule under a pill's content, or under one thing in it: `size.bar_capsule` tall at the full
// radius, on `fill`, taking the state layer of the pill whose pointer `control` is.
Item {
    id: root

    required property K.Pressable control
    required property color fill

    height: K.Tokens.size.bar_capsule

    Rectangle {
        anchors.fill: parent
        visible: !root.control.enabled
        radius: K.Tokens.radius.full
        color: root.fill
    }

    K.ControlFace {
        visible: root.control.enabled
        control: root.control
        radius: K.Tokens.radius.full
        layerOver: 1
        fill: ({
                rest: root.fill,
                lit: root.fill,
                litOff: root.fill,
                pressed: root.fill
            })
    }
}
