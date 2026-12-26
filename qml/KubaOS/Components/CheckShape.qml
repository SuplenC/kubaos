import QtQuick
import KubaOS.Components as K

// The box of a `Checkbox` or the disc of a `Radio`, `size.check` across at `radius`, in the state
// model of the `control` it starts (`ControlFace`): `kubaos-ui`'s `check` draws it as its face.
// Unpicked, it is the highest container with an `outline` hairline, the state layer over it under
// the pointer, and its line is the tube; picked, it is filled with the accent, unlit at night, and
// its line is the core inside the fill's edge. The fill and the mark fade in as the outline fades
// out over `short`. Its mark is its children, drawn in `mark` at `shown`.
Item {
    id: root

    // The checkbox or radio whose pointer, press and keys it shows.
    required property K.Pressable control
    property bool picked: false
    property real radius: Tokens.radius.small
    // How brightly the signs burn, 0 to 1: the control's.
    property real signs: K.Look.signs

    // Whether it draws its own focus line: not as a choice card's mark, whose card has the line.
    property bool ringed: true
    // How far picked it is, 0 to 1, over `short`.
    property real checked: root.picked ? 1 : 0
    // The mark's colour: the fill's label, brightening lit with the signs on; grey when disabled.
    readonly property color mark: face.shownInk
    // How much of the mark shows: as far as it is picked.
    readonly property real shown: root.checked
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    implicitWidth: Tokens.size.check
    implicitHeight: Tokens.size.check

    Behavior on checked {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    K.ControlFace {
        id: face

        readonly property var c: Tokens.color

        control: root.control
        radius: root.radius
        fill: ({
                rest: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill, root.checked),
                lit: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill, root.checked),
                litOff: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill, root.checked),
                pressed: K.Look.mix(face.c.surface_container_highest, face.c.primary_fill_pressed, root.checked)
            })
        ink: ({
                rest: face.c.on_primary_fill,
                lit: face.c.on_primary_fill_lit,
                litOff: face.c.on_primary_fill
            })
        layerOver: 1 - root.checked
        lit: root.control.focused && root.control.enabled
        signs: root.signs
    }

    Rectangle {
        anchors.fill: parent
        visible: root.control.enabled && root.checked < 1
        radius: root.radius
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.alpha(Tokens.color.outline, 1 - root.checked)
    }

    K.FocusRing {
        z: 1
        shown: root.ringed && root.control.focused && root.control.enabled
        filled: root.picked
        line: [Tokens.color.primary_fill_line, Tokens.color.primary_fill_glass]
        hot: true
        pressed: root.control.keyDown
        signs: root.signs
        controlRadius: root.radius
    }
}
