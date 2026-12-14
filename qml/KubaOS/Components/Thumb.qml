import QtQuick
import KubaOS.Components as K

// A scroll's thumb: a pill `size.scrollbar` wide in the outline variant, in the outline while the
// pointer is on it or drags it, floating over what scrolls. It shows only while there is more than
// the room holds.
Rectangle {
    id: root

    // Where its rail starts down its parent, and how long the rail is.
    property real start: 0
    required property real track
    // How much of the content shows, 0 to 1.
    required property real share
    // How far the content can be scrolled, and how far it is.
    required property real travel
    required property real at
    // The thumb's least length.
    property real least: 0
    // Shown as under the pointer, a sample's.
    property bool lit: false
    readonly property alias dragged: drag.pressed

    // A drag takes the content to `at`.
    signal moved(at: real)

    y: root.start + (root.travel > 0 ? Math.round((root.track - height) * root.at / root.travel) : 0)
    width: Tokens.size.scrollbar
    height: root.travel > 0 ? Math.max(root.least, Math.round(root.track * root.share)) : root.track
    radius: Tokens.radius.full
    visible: root.travel > 1
    color: root.lit || drag.containsMouse || drag.pressed ? Tokens.color.outline : Tokens.color.outline_variant

    Behavior on color {
        ColorAnimation {
            duration: Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    MouseArea {
        id: drag

        property real grabbedAt: 0
        property real from: 0

        anchors.fill: parent
        hoverEnabled: true
        preventStealing: true
        onPressed: mouse => {
            drag.grabbedAt = mapToItem(root.parent, mouse.x, mouse.y).y;
            drag.from = root.at;
        }
        onPositionChanged: mouse => {
            if (!pressed)
                return;
            const gone = mapToItem(root.parent, mouse.x, mouse.y).y - drag.grabbedAt;
            const room = Math.max(1, root.track - root.height);
            root.moved(Math.max(0, Math.min(root.travel, drag.from + gone / room * root.travel)));
        }
    }
}
