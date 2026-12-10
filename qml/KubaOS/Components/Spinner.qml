import QtQuick
import QtQuick.Shapes
import KubaOS.Components as K

// Work that doesn't know how far it is: `kubaos-ui`'s `progress::spinner`. An icon size across, a
// lit stretch of neon running round an unlit ring. The ring is the tone at
// `opacity.spinner_track`; the arc, `spinner.arc` of the ring with round ends, is the tone's core
// at night with the content glow round it, and the tone by day with none, as any lit line. It
// turns once every `spinner.turn` on `linear` while `running`, at one length, never breathing, and
// keeps turning with reduce motion: a spinner standing still reads as a hang.
Item {
    id: root

    // An icon size: 16, 20 or 24 beside text; 32 and 48 for a page's one spinner.
    property int size: Tokens.icon.s24
    // The tone it lights in: `accent`, or `error` for work that destroys something.
    property string tone: "accent"
    property bool running: true
    // Seconds into the turn: the clock the arc follows.
    property real seconds: 0

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool night: Tokens.mode === "dark"
    readonly property color tube: root.tone === "error" ? Tokens.color.error : Tokens.color.primary
    readonly property color core: root.tone === "error" ? Tokens.color.error_core : Tokens.color.primary_core
    readonly property real stroke: K.Look.thin(root.dpr)
    readonly property real ring: root.size / 2 - root.stroke
    // How far round the arc has run, in degrees.
    readonly property real turned: root.seconds * 1000 / Tokens.spinner.turn * 360
    // The content glow at night as bands out from the arc's stroke, a device pixel further each,
    // as `kubaos-ui`'s `focus::stroke_glow`: each band adds what takes the glow from the next pixel
    // out's to its own, so laid over one another they give the glow at every device pixel.
    readonly property var glow: {
        if (!root.night)
            return [];
        const reach = Tokens.focus.content_near;
        const count = Math.ceil(reach * root.dpr - 1e-3);
        const hairline = 1 / root.dpr;
        const at = i => {
            if (i >= count)
                return 0;
            const d = hairline * (i + 0.5);
            return d >= reach ? 0 : Tokens.focus.content_glow * Math.pow(1 - d / reach, 2);
        };
        const bands = [];
        for (let i = 0; i < count; i++)
            bands.push({
                reach: hairline * (i + 1),
                opacity: 1 - (1 - at(i)) / Math.max(1 - at(i + 1), Number.EPSILON)
            });
        return bands;
    }
    readonly property var probe: ({
            role: "component",
            name: "Spinner",
            variant: `${root.size}`,
            fixed: {
                width: true,
                height: true
            }
        })

    implicitWidth: root.size
    implicitHeight: root.size

    NumberAnimation on seconds {
        running: root.running && root.visible
        from: 0
        to: Tokens.spinner.turn / 1000
        loops: Animation.Infinite
        // The clock runs in real time: a second of it is a second.
        duration: Tokens.spinner.turn
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.linear
    }

    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            fillColor: "transparent"
            strokeColor: K.Look.alpha(root.tube, Tokens.opacity.spinner_track)
            strokeWidth: root.stroke

            PathAngleArc {
                centerX: root.size / 2
                centerY: root.size / 2
                radiusX: root.ring
                radiusY: root.ring
                startAngle: 0
                sweepAngle: 360
            }
        }
    }

    Repeater {
        model: root.glow

        Shape {
            required property var modelData

            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer

            ShapePath {
                fillColor: "transparent"
                strokeColor: K.Look.alpha(root.tube, modelData.opacity)
                strokeWidth: root.stroke + 2 * modelData.reach
                capStyle: ShapePath.RoundCap

                PathAngleArc {
                    centerX: root.size / 2
                    centerY: root.size / 2
                    radiusX: root.ring
                    radiusY: root.ring
                    startAngle: root.turned
                    sweepAngle: 360 * Tokens.spinner.arc
                }
            }
        }
    }

    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            fillColor: "transparent"
            strokeColor: root.night ? root.core : root.tube
            strokeWidth: root.stroke
            capStyle: ShapePath.RoundCap

            PathAngleArc {
                centerX: root.size / 2
                centerY: root.size / 2
                radiusX: root.ring
                radiusY: root.ring
                startAngle: root.turned
                sweepAngle: 360 * Tokens.spinner.arc
            }
        }
    }
}
