import QtQuick
import KubaOS.Components as K

// One press target in an audio pill: its symbol or picture centred in a circle a chip tall, flat on
// the glass, dipping as it is pressed. The bar's edge light lies under it while the pointer is on
// it (`opens`, `hovered`, `down`, as the tray's apps give them), and `hint` says where it stands in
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

        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.pressed()
        onWheel: wheel => {
            if (root.wheels)
                root.scrolled(wheel.angleDelta.y > 0 ? 1 : -1);
            else
                wheel.accepted = false;
        }
    }

    K.Hint {
        text: root.hint
        shown: root.hint !== "" && root.hovered
        above: root.hintAbove
    }
}
