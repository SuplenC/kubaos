import QtQuick
import KubaOS.Components as K

// A quick toggle: `kubaos-ui`'s `tile::tile`. A symbol, a title and a status line, as tall as a
// two-line row and with a control's corners, since it is clicked; without a status line the title
// is centred alone. It is a control in the state model (`ControlFace`): off on its container, on
// filled with the accent, fading between the two over `short`. Enter, Space or a click toggles it
// (`activated`). With `expandable`, a detail arrow at its end opens what is behind it (`expanded`),
// and Right does too, from the keyboard. The arrow is a small control that stays quiet: no fill, in
// the colour of the tile's symbol, its state layer showing under the pointer.
K.Pressable {
    id: root

    property string icon
    property string title
    property string subtitle
    property bool checked: false
    property bool expandable: false
    // Whether the keyboard is on the detail arrow, and a state it shows whatever the pointer does,
    // `hovered` or `pressed`: the specimen's view of them.
    property alias detailFocused: arrow.focused
    property alias detailPreview: arrow.preview
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    signal expanded

    readonly property bool fillWidth: true
    readonly property bool lit: root.focused && root.enabled
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // How far on it is, 0 to 1, over `short`.
    property real on: root.checked ? 1 : 0
    // What it holds, off and on: the title, and the quieter symbol, status line and arrow.
    readonly property color onInk: K.Look.mix(Tokens.color.on_primary_fill, Tokens.color.on_primary_fill_lit, face.light * root.signs)
    readonly property color dim: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    readonly property color content: root.enabled ? K.Look.mix(Tokens.color.on_surface, root.onInk, root.on) : root.dim
    readonly property color muted: root.enabled ? K.Look.mix(Tokens.color.on_surface_variant, root.onInk, root.on) : root.dim
    // Where the words end: before the arrow and its inset, or at the tile's own inset.
    readonly property real end: root.expandable ? Tokens.space.s12 * 2 + Tokens.size.control_sm : Tokens.space.s12
    readonly property var probe: ({
            role: "component",
            name: "Tile",
            variant: [root.expandable ? "detail" : "", root.subtitle === "" ? "alone" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: true
            }
        })

    implicitHeight: Tokens.size.row_two_line
    Accessible.name: root.title
    Accessible.role: Accessible.CheckBox
    Accessible.checked: root.checked
    Keys.onRightPressed: event => {
        event.accepted = root.expandable;
        if (root.expandable)
            root.expanded();
    }

    Behavior on on {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    K.ControlFace {
        id: face

        readonly property color off: Tokens.color.surface_container_high
        readonly property color offLit: Tokens.color.surface_container_highest

        control: root
        radius: Tokens.radius.control
        fill: ({
                rest: K.Look.mix(face.off, Tokens.color.primary_fill, root.on),
                lit: K.Look.mix(face.offLit, Tokens.color.primary_fill, root.on),
                litOff: K.Look.mix(face.offLit, Tokens.color.primary_fill, root.on),
                pressed: K.Look.mix(face.offLit, Tokens.color.primary_fill_pressed, root.on)
            })
        lit: root.lit
        signs: root.signs
        // The detail arrow takes the pointer from the tile: under it, the tile rests.
        hover: root.hovered && !arrow.hovered ? 1 : 0
        press: root.down && !arrow.down ? 1 : 0
    }

    K.Row {
        id: line

        x: Tokens.space.s12
        y: K.Look.centre(root.height - line.implicitHeight, root.dpr)
        width: root.width - Tokens.space.s12 - root.end
        gap: Tokens.space.s12
        align: "centre"

        K.Icon {
            name: root.icon
            size: Tokens.type.body_strong.icon
            color: root.muted
        }

        K.Stack {
            fill: true
            gap: Tokens.space.s4

            K.Text {
                text: root.title
                style: Tokens.type.body_strong
                color: root.content
                maximumLines: 1
            }

            K.Text {
                visible: root.subtitle !== ""
                text: root.subtitle
                style: Tokens.type.small
                color: root.muted
                maximumLines: 1
            }
        }
    }

    K.Pressable {
        id: arrow

        readonly property bool lit: arrow.focused && arrow.enabled
        readonly property var probe: ({
                role: "component",
                name: "IconButton",
                variant: "Text Sm",
                fixed: {
                    width: true,
                    height: true
                }
            })

        x: root.width - Tokens.space.s12 - width
        y: K.Look.centre(root.height - height, root.dpr)
        width: Tokens.size.control_sm
        height: Tokens.size.control_sm
        visible: root.expandable
        activeFocusOnTab: false
        Accessible.name: `${root.title} settings`
        onActivated: root.expanded()

        K.ControlFace {
            control: arrow
            radius: Tokens.radius.full
            lit: arrow.lit
            signs: root.signs
        }

        K.Icon {
            x: K.Look.centre(arrow.width - width, root.dpr)
            y: K.Look.centre(arrow.height - height, root.dpr)
            name: "chevron_right"
            size: Tokens.type.button_small.icon
            color: root.muted
        }

        K.FocusRing {
            shown: arrow.lit
            hot: true
            pressed: arrow.keyDown
            signs: root.signs
            controlRadius: Tokens.radius.full
        }
    }

    K.FocusRing {
        shown: root.lit
        filled: root.checked
        line: [Tokens.color.primary_fill_line, Tokens.color.primary_fill_glass]
        pressed: root.keyDown
        signs: root.signs
        controlRadius: Tokens.radius.control
    }
}
