pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Shapes
import KubaOS.Components as K

// Up to three readings as rings edge to edge in a small control's circle, the first the rim: the
// system monitor on a narrow bar, CPU outside, then RAM, then temperature. Each ring is `space.s4`
// less a device hairline thick, their middles `space.s4` apart, so a hairline parts them. Their
// place says which is which, so they share one palette: `primary` at ease, `warning` near its
// limit, `error` past it. It fills a lone `Pill` with no room of its own (`padding: 0`).
Item {
    id: root

    // `[{ share, level }]`, the rim first: 0 to 1, and 0 at ease, 1 near its limit, 2 past it.
    property var loads: []

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real stroke: K.Tokens.space.s4 - K.Look.hairline(root.dpr)

    implicitWidth: K.Tokens.size.control_sm
    implicitHeight: K.Tokens.size.control_sm

    component Arc: ShapePath {
        id: arc

        required property real radius
        property real share: 1

        fillColor: "transparent"
        strokeWidth: root.stroke
        capStyle: ShapePath.RoundCap

        // From the top, clockwise.
        PathAngleArc {
            centerX: root.width / 2
            centerY: root.height / 2
            radiusX: arc.radius
            radiusY: arc.radius
            startAngle: -90
            sweepAngle: 360 * arc.share
        }
    }

    Repeater {
        // By count, not by the readings, which are new at every sample: a ring stays as it changes.
        model: root.loads.length

        Shape {
            id: ring

            required property int index
            readonly property var load: root.loads[ring.index] ?? null
            readonly property real share: Math.max(0, Math.min(1, ring.load?.share ?? 0))
            readonly property color tone: ring.load?.level === 2 ? K.Tokens.color.error : ring.load?.level === 1 ? K.Tokens.color.warning : K.Tokens.color.primary
            readonly property real reach: root.width / 2 - root.stroke / 2 - K.Tokens.space.s4 * ring.index

            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer

            Arc {
                radius: ring.reach
                strokeColor: K.Look.alpha(ring.tone, K.Tokens.opacity.spinner_track)
            }

            Arc {
                radius: ring.reach
                share: ring.share
                strokeColor: ring.share > 0 ? ring.tone : "transparent"
            }
        }
    }
}
