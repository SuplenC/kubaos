import QtQuick
import KubaOS.Components as K

// One `body` line saying what just happened: `kubaos-ui`'s `toast::toast`. An optional symbol 12
// before the words and the key that undoes it 16 after them, 12 inside, at the control radius,
// raised to step 2 in the inverse colours so it reads over anything. It never asks for anything.
//
// It fades in over `short` as it rises into place while `shown`, and fades out where it is over
// `leave`; with reduce motion it doesn't rise. `Toasts` shows a surface's, one at a time.
Item {
    id: root

    property string text
    property string icon: ""
    // The key that undoes what it says, and what the key does: `["⌃Z", "Undo"]`.
    property var undo: []
    property bool shown: true
    // The duration it fades out over: `medium`, or `micro` when another takes its place.
    property string leave: "medium"
    // The widest the toast may be; past it, its line wraps.
    property real room: Infinity

    // The pointer on it, which holds it.
    readonly property bool pointerOver: hover.hovered
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "Toast",
            variant: "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })
    // How far under its place it still is.
    property real rise: 0

    implicitWidth: K.Look.snapUp(line.implicitWidth + Tokens.space.s12 * 2, root.dpr)
    implicitHeight: K.Look.snapUp(line.implicitHeight + Tokens.space.s12 * 2, root.dpr)
    opacity: root.shown ? 1 : 0
    visible: root.opacity > 0
    transform: Translate {
        y: K.Look.snap(root.rise, root.dpr)
    }

    onShownChanged: {
        if (root.shown && !K.Motion.reduced)
            rising.restart();
    }

    NumberAnimation {
        id: rising

        target: root
        property: "rise"
        from: Tokens.space.s32
        to: 0
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.emphasized_decel
    }

    // HAZARD: pick the timing from where the fade is going, not from `shown`. The animation starts
    // before bindings on `shown` update, so those would fade out at the fade-in's timing.
    Behavior on opacity {
        id: fade

        NumberAnimation {
            duration: {
                if (fade.targetValue > 0)
                    return Tokens.duration.short;
                return K.Motion.reduced ? Math.min(Tokens.duration[root.leave], Tokens.duration.short) : Tokens.duration[root.leave];
            }
            easing.type: Easing.BezierSpline
            easing.bezierCurve: fade.targetValue > 0 ? Tokens.easing.emphasized_decel : Tokens.easing.standard_accel
        }
    }

    HoverHandler {
        id: hover

        enabled: root.shown
    }

    K.Raised {
        anchors.fill: parent
        step: 2
        inverse: true
        radius: Tokens.radius.control
    }

    K.Row {
        id: line

        x: Tokens.space.s12
        y: Tokens.space.s12
        room: root.room - Tokens.space.s12 * 2
        gap: Tokens.space.s16
        align: "centre"
        yields: said

        K.Row {
            id: said

            gap: Tokens.space.s12
            align: "centre"

            K.Icon {
                visible: root.icon !== ""
                name: root.icon
                size: Tokens.type.body.icon
                color: Tokens.color.surface
            }

            K.Text {
                text: root.text
                style: Tokens.type.body
                color: Tokens.color.surface
            }
        }

        K.KeyHints {
            visible: root.undo.length > 0
            hints: root.undo.length > 0 ? [root.undo] : []
            color: Tokens.color.surface
        }
    }
}
