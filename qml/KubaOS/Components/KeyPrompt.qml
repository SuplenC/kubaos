import QtQuick
import KubaOS.Components as K

// The keys a surface asks to be pressed now, drawn large: `kubaos-ui`'s `keycap::key_prompt`. Each
// key 48 tall (`control_lg`) and never narrower, its name in `button_large`, 20 either side, on the
// high container at the control radius in the primary's tube, glowing at night with the focus
// family's near and far glow and not by day, as a lit control does; a `+` in `subheading` between
// each two, 12 apart. It takes no focus. While `pressed`, each key's fill lifts to the highest
// container and its glow swells `Tokens.focus.pressed_glow` times over `micro`, settling over
// `short` once let go; by day only the fill lifts. The press moves nothing, so reduce motion
// keeps it.
Item {
    id: root

    // The keys, written as a combination: `Super+Space`, each key a cap of its own.
    property string combination
    // Its keys are down, or it is clicked where a click does what the keys do.
    property bool pressed: false

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "KeyPrompt",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })
    // How far the keys are down, 0 to 1.
    property real press: root.pressed ? 1 : 0
    // How many device pixels out the glow reaches.
    readonly property int bands: Math.ceil(Tokens.focus.far * root.dpr - 1e-3)
    // How many times brighter than lit the glow is, as a press swells it.
    readonly property real gain: 1 + (Tokens.focus.pressed_glow - 1) * root.press

    // The glow's opacity `d` logical pixels outside a key's edge: `kubaos-ui`'s `focus::glow`.
    function glow(d: real): real {
        const fade = (reach, opacity) => d >= reach ? 0 : opacity * Math.pow(1 - d / reach, 2);
        const near = fade(Tokens.focus.near, Tokens.focus.near_opacity);
        const far = fade(Tokens.focus.far, Tokens.focus.far_opacity);
        return 1 - (1 - near) * (1 - far);
    }

    // The glow at the middle of the `i`th device pixel out, `gain` times as bright, up to opaque.
    function at(i: int): real {
        return i >= root.bands ? 0 : Math.min(1, root.glow((i + 0.5) / root.dpr) * root.gain);
    }

    implicitWidth: line.implicitWidth
    implicitHeight: Tokens.size.control_lg

    Behavior on press {
        NumberAnimation {
            duration: root.pressed ? Tokens.duration.micro : Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    K.Row {
        id: line

        gap: Tokens.space.s12
        align: "centre"

        Repeater {
            // Qt's JavaScript has no `flatMap`.
            model: K.Keys.split(root.combination).reduce((parts, key) => parts.length === 0 ? [key] : parts.concat(["+", key]), [])

            Item {
                id: part

                required property string modelData
                required property int index
                // Every other part is the plus between two keys.
                readonly property bool plus: part.index % 2 === 1

                implicitWidth: part.plus ? plusText.implicitWidth : Math.max(Tokens.size.control_lg, K.Look.snapUp(name.implicitWidth, root.dpr) + 2 * Tokens.space.s20)
                implicitHeight: part.plus ? plusText.implicitHeight : Tokens.size.control_lg

                K.Text {
                    id: plusText

                    visible: part.plus
                    text: "+"
                    style: Tokens.type.subheading
                    color: Tokens.color.on_surface_variant
                }

                // The glow as bands from the key's edge out, as `FocusRing` draws a lit control's.
                Repeater {
                    model: !part.plus && K.Look.signs > 0 ? root.bands : 0

                    Rectangle {
                        required property int index
                        // The band's reach outside the key's edge.
                        readonly property real out: (index + 1) / root.dpr

                        x: -out
                        y: -out
                        width: part.width + out * 2
                        height: part.height + out * 2
                        radius: K.Look.outset(Tokens.radius.control, out)
                        color: "transparent"
                        border.width: out
                        border.color: K.Look.alpha(Tokens.color.primary, (1 - (1 - root.at(index)) / Math.max(1e-6, 1 - root.at(index + 1))) * K.Look.signs)
                    }
                }

                Rectangle {
                    visible: !part.plus
                    anchors.fill: parent
                    radius: Tokens.radius.control
                    color: K.Look.mix(Tokens.color.surface_container_high, Tokens.color.surface_container_highest, root.press)
                    border.width: K.Look.stroke(Tokens.focus.tube, root.dpr)
                    border.color: Tokens.color.primary
                }

                K.Text {
                    id: name

                    visible: !part.plus
                    x: K.Look.centre(part.width - name.implicitWidth, root.dpr)
                    y: K.Look.centre(part.height - name.implicitHeight, root.dpr)
                    text: part.modelData
                    style: Tokens.type.button_large
                }
            }
        }
    }
}
