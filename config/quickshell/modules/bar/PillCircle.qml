import QtQuick
import KubaOS.Components as K

// One press target in an audio pill: its symbol or picture centred in a circle a chip tall, flat on
// the glass, dipping as it is pressed. It says `opens`, `hovered` and `down`, as the tray's apps
// do, for the bar's edge light, which lies under it or under the pill it is in, whichever the pill
// names (`pointed`); `hint` says where it stands in
// a Hint under it. A left press sends `pressed`, the wheel over it `scrolled(steps)`; a right press
// goes to the pill it is in.
Item {
    id: root

    default property alias content: dipped.data
    property string hint: ""
    property string label: ""
    property bool opens: false
    // Its hint above it whatever the room.
    property bool hintAbove: false
    // A sample's: the circle held hovered or pressed ("hover", "pressed").
    property string preview: ""
    readonly property bool hovered: mouse.containsMouse || root.preview !== ""
    readonly property bool down: mouse.pressed || root.preview === "pressed"
    // Whether the wheel over it does anything; else the wheel goes to the pill.
    property bool wheels: false

    signal pressed
    signal scrolled(int steps)

    implicitWidth: K.Tokens.size.chip
    implicitHeight: K.Tokens.size.chip
    Accessible.role: Accessible.Button
    Accessible.name: root.label

    Item {
        id: dipped

        anchors.fill: parent
        scale: root.down ? K.Tokens.scale.press_dip : 1

        Behavior on scale {
            NumberAnimation {
                duration: K.Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }
    }

    MouseArea {
        id: mouse

        // The wheel's turn not yet a whole notch: a touchpad sends it in pieces.
        property real wheelTurn: 0

        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.pressed()
        onWheel: wheel => {
            wheel.accepted = root.wheels;
            // A swipe more sideways than up or down has no step in it.
            if (!root.wheels || Math.abs(wheel.angleDelta.y) <= Math.abs(wheel.angleDelta.x))
                return;
            // A wheel's notch is 120 (Qt's QWheelEvent::angleDelta), up positive.
            mouse.wheelTurn += wheel.angleDelta.y;
            const notches = Math.trunc(mouse.wheelTurn / 120);
            if (notches === 0)
                return;
            mouse.wheelTurn -= notches * 120;
            root.scrolled(notches);
        }
    }

    K.Hint {
        text: root.hint
        shown: root.hint !== "" && root.hovered
        above: root.hintAbove
    }
}
