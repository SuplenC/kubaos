import QtQuick
import KubaOS.Components as K

// On or off, 44 by 24, the knob 12 off and 16 on: `kubaos-ui`'s `switch::switch`. It takes effect
// at once; Space, Enter or a click toggles it, and the knob moves and grows and the colours fade
// over `short`. Its states are the state model's (`ControlFace`). Off, the track is the highest
// container with an `outline` hairline and knob, and its line is the tube; on, the track is filled
// with the accent, unlit at night, its knob the fill's label, and its line is the core inside the
// fill's edge.
K.Pressable {
    id: root

    signal toggled

    property bool checked: false
    // How far the knob is, 0 off to 1 on: follows `checked` over `short`, or is pinned.
    property real position: root.checked ? 1 : 0
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool lit: root.focused && root.enabled
    readonly property var probe: ({
            role: "component",
            name: "Switch",
            variant: "",
            fixed: {
                width: true,
                height: true
            }
        })

    implicitWidth: Tokens.size.switch_width
    implicitHeight: Tokens.size.switch_height
    onActivated: root.toggled()

    Behavior on position {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    // The track: the highest container off, the unlit fill on, the state layer over it as far as
    // it is off, since the top of the container ladder has no step above it.
    K.ControlFace {
        id: face

        readonly property var c: Tokens.color

        control: root
        radius: Tokens.radius.full
        fill: ({
                rest: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill, root.position),
                lit: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill, root.position),
                litOff: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill, root.position),
                pressed: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill_pressed, root.position)
            })
        // The knob: `outline` off, brightening to `on_surface_variant` lit; the fill's label on.
        ink: ({
                rest: K.Look.mix(face.c.outline, face.c.on_primary_fill, root.position),
                lit: K.Look.mix(face.c.on_surface_variant, face.c.on_primary_fill_lit, root.position),
                litOff: K.Look.mix(face.c.outline, face.c.on_primary_fill, root.position)
            })
        layerOver: 1 - root.position
        lit: root.lit
        signs: root.signs
    }

    Rectangle {
        anchors.fill: parent
        visible: root.enabled && root.position < 1
        radius: Tokens.radius.full
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.alpha(Tokens.color.outline, 1 - root.position)
    }

    Rectangle {
        readonly property real diameter: Tokens.size.switch_knob_off + (Tokens.size.switch_knob_on - Tokens.size.switch_knob_off) * root.position

        x: root.height / 2 + (root.width - root.height) * root.position - diameter / 2
        y: (root.height - diameter) / 2
        width: diameter
        height: diameter
        radius: Tokens.radius.full
        color: face.shownInk
    }

    K.FocusRing {
        shown: root.lit
        // On, the track is filled with the accent, so its line is the core inside the fill's edge.
        filled: root.checked
        line: root.checked ? [Tokens.color.primary_fill_line, Tokens.color.primary_fill_glass] : null
        hot: !root.checked
        pressed: root.keyDown
        signs: root.signs
        controlRadius: Tokens.radius.full
    }
}
