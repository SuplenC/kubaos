import QtQuick
import KubaOS.Components as K

// The title of a `Calendar`, which opens its year: `kubaos-ui`'s `calendar::title`. A control as
// tall as a small button at the control radius, Tonal while the year is `open`.
K.Pressable {
    id: root

    required property string words
    property bool open: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    implicitWidth: K.Look.snapUp(label.implicitWidth + Tokens.space.s12 * 2, root.dpr)
    implicitHeight: Tokens.size.control_sm

    K.ControlFace {
        control: root
        radius: Tokens.radius.control
        fill: root.open ? ({
                rest: Tokens.color.secondary_container,
                lit: Tokens.color.secondary_container,
                litOff: Tokens.color.secondary_container,
                pressed: Tokens.color.secondary_container
            }) : null
        layerOver: root.open ? 1 : 0
    }

    K.Text {
        id: label

        x: Tokens.space.s12
        y: Tokens.space.s4
        text: root.words
        style: Tokens.type.subheading
        color: root.open ? Tokens.color.on_secondary_container : Tokens.color.on_surface
    }

    K.FocusRing {
        shown: root.focused
        controlRadius: Tokens.radius.control
        hot: true
        pressed: root.keyDown
        signs: root.signs
    }
}
