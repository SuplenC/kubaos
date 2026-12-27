import QtQuick
import KubaOS.Components as K

// One day of a `Calendar`: `kubaos-ui`'s `calendar::day`. A control as tall as a regular button,
// its disc a small one `space.s4` inside it, its number in the middle. Today's disc is filled with
// the accent, the `picked` day's ringed with it, a holiday's dotted, its name in a hint while the
// day is lit or under the pointer; a day of the months around is dimmed. The calendar says when
// the keyboard is on it (`focused`) and holds it down (`keyDown`).
K.Pressable {
    id: root

    // `{ date, day, inMonth, today, weekend, holiday }`, as `Calendar.month` has it.
    required property var day
    property bool picked: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property string holiday: root.day.holiday ?? ""
    readonly property color ink: root.day.today ? Tokens.color.on_primary : root.holiday !== "" ? Tokens.color.tertiary : root.day.weekend ? Tokens.color.on_surface_variant : Tokens.color.on_surface
    readonly property real dim: root.day.inMonth ? 1 : Tokens.opacity.disabled_content

    implicitWidth: Tokens.size.control_md
    implicitHeight: Tokens.size.control_md
    focused: false
    activeFocusOnTab: false

    Item {
        id: disc

        x: Tokens.space.s4
        y: Tokens.space.s4
        width: Tokens.size.control_sm
        height: Tokens.size.control_sm

        Rectangle {
            anchors.fill: parent
            visible: root.day.today
            radius: Tokens.radius.full
            color: Tokens.color.primary
        }

        K.ControlFace {
            visible: !root.day.today
            control: root
            radius: Tokens.radius.full
        }

        Rectangle {
            anchors.fill: parent
            radius: Tokens.radius.full
            color: "transparent"
            border.width: K.Look.thin(root.dpr)
            border.color: Tokens.color.primary
            opacity: root.picked && !root.day.today ? 1 : 0
            visible: opacity > 0

            Behavior on opacity {
                NumberAnimation {
                    duration: Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.standard
                }
            }
        }

        K.CalendarText {
            anchors.fill: parent
            text: String(root.day.day)
            style: root.day.today ? Tokens.type.body_strong : Tokens.type.body
            color: K.Look.alpha(root.ink, root.dim)
        }

        Rectangle {
            visible: root.holiday !== ""
            x: K.Look.centre(disc.width - width, root.dpr)
            y: disc.height - 2 * Tokens.space.s4
            width: Tokens.space.s4
            height: Tokens.space.s4
            radius: Tokens.radius.full
            color: K.Look.alpha(root.day.today ? Tokens.color.on_primary : Tokens.color.tertiary, root.dim)
        }

        K.FocusRing {
            shown: root.focused
            controlRadius: Tokens.radius.full
            filled: root.day.today
            hot: true
            pressed: root.keyDown
            signs: root.signs
        }
    }

    Loader {
        anchors.fill: parent
        active: root.holiday !== ""

        sourceComponent: K.Hint {
            text: root.holiday
            shown: root.pointerOver || root.focused
        }
    }
}
