import QtQuick
import KubaOS.Components as K

// A 20 disc with an 8 dot when picked, then its label, all one press target: `kubaos-ui`'s
// `check::radio`. One of a group, exactly one picked; Space, Enter or a click picks it. Its states
// are the state model's (`CheckShape`), with the line on the disc; picking one fades its fill and dot
// in as the one it unpicks fades back.
K.Pressable {
    id: root

    signal picked

    property string text
    property bool checked: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "Radio",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitWidth: line.implicitWidth
    implicitHeight: line.implicitHeight
    onActivated: root.picked()

    K.Row {
        id: line

        gap: Tokens.space.s12
        align: "centre"

        K.CheckShape {
            id: disc

            control: root
            picked: root.checked
            radius: Tokens.radius.full
            signs: root.signs

            Rectangle {
                x: K.Look.snap((Tokens.size.check - Tokens.size.radio_dot) / 2, root.dpr)
                y: K.Look.snap((Tokens.size.check - Tokens.size.radio_dot) / 2, root.dpr)
                width: Tokens.size.radio_dot
                height: Tokens.size.radio_dot
                radius: Tokens.radius.full
                opacity: disc.shown
                color: disc.mark
            }
        }

        K.Text {
            text: root.text
            style: Tokens.type.body
            color: root.enabled ? Tokens.color.on_surface : K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
        }
    }
}
