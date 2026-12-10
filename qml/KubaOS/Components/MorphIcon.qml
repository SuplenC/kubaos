import QtQuick
import QtQuick.Shapes
import KubaOS.Components as K

// A symbol between two states that morphs from one to the other: `kubaos-ui`'s `icon::morphing`.
// Play and pause, where a press swaps one for the other: two solid shapes on the symbols' 24-unit
// grid, a stroke's width out from the outline symbols' paths so they stand as big, every corner
// moving from one state's place to the other's over `short` on `standard` as `on` changes; never a
// cross-fade, and at once with reduced motion.
Item {
    id: root

    // The pair: `play_pause`.
    property string pair: "play_pause"
    // In its second state: pause.
    property bool on: false
    property int size: Tokens.type.button.icon
    property color color: Tokens.color.on_surface
    // How far it stands from its first state to its second, 0 to 1.
    property real at: root.on ? 1 : 0

    // Each pair's two shapes in its first state and in its second, corner for corner. Play's first
    // half runs half a unit into the second, so no seam shows between them.
    readonly property var shapes: ({
            play_pause: {
                off: [[[6, 3], [6, 21], [14, 16.2], [14, 7.8]], [[13.5, 7.4], [13.5, 16.6], [21, 12], [21, 12]]],
                on: [[[5, 4], [5, 20], [11, 20], [11, 4]], [[13, 4], [13, 20], [19, 20], [19, 4]]]
            }
        })
    readonly property var probe: ({
            role: "icon",
            name: root.pair
        })

    // The `i`th shape's corners where they stand now, in the box's pixels, closed.
    function corners(i: int): var {
        const pair = root.shapes[root.pair];
        const unit = root.size / 24;
        const points = pair.off[i].map((from, c) => {
            const to = pair.on[i][c];
            return Qt.point((from[0] + (to[0] - from[0]) * root.at) * unit, (from[1] + (to[1] - from[1]) * root.at) * unit);
        });
        return points.concat([points[0]]);
    }

    implicitWidth: root.size
    implicitHeight: root.size

    Behavior on at {
        enabled: !K.Motion.reduced

        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            fillColor: root.color
            strokeColor: "transparent"
            strokeWidth: 0

            PathPolyline {
                path: root.corners(0)
            }
        }

        ShapePath {
            fillColor: root.color
            strokeColor: "transparent"
            strokeWidth: 0

            PathPolyline {
                path: root.corners(1)
            }
        }
    }
}
