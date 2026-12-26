import QtQuick
import QtQuick.Shapes
import KubaOS.Components as K

// How much of a timer is left: `kubaos-ui`'s `ring::ring`. An arc of the time left over a faint
// full track, the spinner's ring and stroke: it starts at the top and empties clockwise, as a
// clock's hand sweeps. Running, the arc is the tone, its core lit at night with the content glow
// round it; paused, it is dimmed and still; ended, the track alone is left.
Item {
    id: root

    // "pill", a symbol's place in a pill, or "lead", a tile's place at the start of a timer's row.
    property string size: "lead"
    // The share of the time left, 1 to 0.
    property real share: 1
    // "running", "paused" or "ended".
    property string phase: "running"
    // The whole timer's length in milliseconds: running, the arc glides from `share` to empty in
    // its share of it. 0 holds it still.
    property real total: 0
    // The tone it lights in, a colour role with a core.
    property string tone: "primary"

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool night: Tokens.mode === "dark"
    readonly property real across: root.size === "pill" ? Tokens.icon.s16 : Tokens.size.control_md
    readonly property color tube: Tokens.color[root.tone]
    readonly property color core: Tokens.color[`${root.tone}_core`]
    readonly property real stroke: K.Look.thin(root.dpr)
    readonly property real ring: root.across / 2 - root.stroke
    // How many times the arc is drawn per device pixel its end travels, so a long timer redraws a
    // few times a second rather than at every frame.
    readonly property int stepsPerPixel: 4
    // The share the arc shows, and the share and the time it last ran from.
    property real shown: root.share
    property real from: 1
    property real since: 0
    readonly property bool runs: root.phase === "running" && root.total > 0
    // How long the arc takes to run out, and in how many steps it is drawn doing it.
    readonly property real length: root.from * root.total
    readonly property int steps: Math.max(1, Math.ceil(K.Motion.reduced ? root.length / 1000 : 2 * Math.PI * root.ring * root.dpr * root.from * root.stepsPerPixel))
    // How lit the arc is: 1 running, 0 paused.
    property real lit: root.phase === "paused" ? 0 : 1
    readonly property var probe: ({
            role: "component",
            name: "Ring",
            variant: `${root.size} ${root.phase}`,
            fixed: {
                width: true,
                height: true
            }
        })

    implicitWidth: root.across
    implicitHeight: root.across

    // Runs the arc down from where it stands.
    function restart(): void {
        root.from = root.shown;
        root.since = Date.now();
    }

    // The arc where the time gone has taken it.
    function run(): void {
        const gone = Math.min(1, (Date.now() - root.since) / Math.max(1, root.length));
        root.shown = root.from * (1 - Math.floor(gone * root.steps) / root.steps);
    }

    Component.onCompleted: root.restart()
    onShareChanged: {
        root.shown = root.share;
        root.restart();
    }
    onRunsChanged: root.restart()
    onPhaseChanged: {
        if (root.phase === "ended")
            root.shown = root.share;
    }
    onVisibleChanged: {
        if (root.visible && root.runs)
            root.run();
    }

    Behavior on lit {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Timer {
        running: root.runs && root.visible && root.shown > 0
        repeat: true
        interval: Math.max(1, root.length / root.steps)
        onTriggered: root.run()
    }

    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            fillColor: "transparent"
            strokeColor: K.Look.alpha(root.tube, Tokens.opacity.spinner_track)
            strokeWidth: root.stroke

            PathAngleArc {
                centerX: root.across / 2
                centerY: root.across / 2
                radiusX: root.ring
                radiusY: root.ring
                startAngle: 0
                sweepAngle: 360
            }
        }
    }

    Repeater {
        model: root.night ? K.Look.arcGlow(root.stroke, root.dpr) : []

        Arc {
            required property var modelData

            dial: root
            color: K.Look.alpha(root.tube, modelData.opacity * root.lit)
            wide: root.stroke + 2 * modelData.reach
            inset: K.Look.arcGlowInset(root.ring, 360 * root.shown)
        }
    }

    Arc {
        dial: root
        color: root.night ? root.core : root.tube
        wide: root.stroke
        opacity: Tokens.opacity.disabled_content + (1 - Tokens.opacity.disabled_content) * root.lit
    }

    // The time left, from where the hand has reached round to the top.
    component Arc: Shape {
        id: arc

        property Item dial
        property color color
        property real wide
        // How far short of either end it stops, in degrees.
        property real inset: 0

        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        visible: arc.dial.phase !== "ended" && 360 * arc.dial.shown > 2 * arc.inset

        ShapePath {
            fillColor: "transparent"
            strokeColor: arc.color
            strokeWidth: arc.wide
            capStyle: ShapePath.RoundCap

            PathAngleArc {
                centerX: arc.dial.across / 2
                centerY: arc.dial.across / 2
                radiusX: arc.dial.ring
                radiusY: arc.dial.ring
                startAngle: -90 + 360 * (1 - arc.dial.shown) + arc.inset
                sweepAngle: 360 * arc.dial.shown - 2 * arc.inset
            }
        }
    }
}
