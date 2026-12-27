import QtQuick
import KubaOS.Components as K

// A square, 20, at the small radius, then its label, all one press target: `kubaos-ui`'s
// `check::checkbox`. Empty, partial (a dash, for some of a group) or full. For several
// independent picks that apply together; Space, Enter or a click toggles it. Its states are the
// state model's (`CheckShape`), with the line on the box.
K.Pressable {
    id: root

    signal toggled

    property string text
    // `Empty`, `Partial` or `Full`.
    property string tick: "Empty"
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "Checkbox",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitWidth: line.implicitWidth
    implicitHeight: line.implicitHeight
    onActivated: root.toggled()

    K.Row {
        id: line

        gap: Tokens.space.s12
        align: "centre"

        K.CheckShape {
            id: box

            control: root
            picked: root.tick !== "Empty"
            radius: Tokens.radius.small
            signs: root.signs

            K.Icon {
                visible: root.tick === "Full"
                x: K.Look.snap((Tokens.size.check - Tokens.icon.s16) / 2, root.dpr)
                y: K.Look.snap((Tokens.size.check - Tokens.icon.s16) / 2, root.dpr)
                opacity: box.shown
                name: "check"
                size: Tokens.icon.s16
                color: box.mark
            }

            // A partial tick: the box less `space.s4` at each side wide, a thin stroke tall, on
            // whole device pixels.
            Rectangle {
                visible: root.tick === "Partial"
                width: Tokens.size.check - Tokens.space.s4 * 2
                height: K.Look.thin(root.dpr)
                x: Tokens.space.s4
                y: K.Look.snap((Tokens.size.check - height) / 2, root.dpr)
                opacity: box.shown
                color: box.mark
            }
        }

        K.Text {
            text: root.text
            style: Tokens.type.body
            color: root.enabled ? Tokens.color.on_surface : K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
        }
    }
}
