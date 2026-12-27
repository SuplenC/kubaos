import QtQuick
import KubaOS.Components as K

// A page's own few steps on one line under its title: `kubaos-ui`'s `stepper::stepper`. Each step
// is a bead `type.body`'s symbol wide holding its number, then its label in `label`, `space.s8`
// after it; the steps stand `space.s24` apart, centred down their line, and wrap onto a line
// `space.s8` under where the room ends. A step not reached is a ring in `outline`, its number and
// label in `on_surface_variant`; the current one's ring and number are `primary`, glowing near at
// night, its label `primary_lit`; one done is filled `primary_fill`, its number `on_primary_fill`,
// its label `on_surface`, and takes a press back to it while `backs` says so. Moving on or back,
// every bead and label fades to its new look over `short` on `standard`, at once with reduce
// motion. The beads take no keyboard focus: the page's Back, Esc and Enter move between the steps.
K.Layout {
    id: root

    // The steps' labels, two to five.
    property var steps: []
    // The step shown, by its index; the ones before it are done.
    property int current: 0
    // Whether a done step takes a press: not while the page's work runs.
    property bool backs: true

    // A done step pressed: going back to it.
    signal back(int index)

    probe: ({
            role: "component",
            name: "Stepper",
            variant: root.steps.length >= 2 && root.steps.length <= 5 ? `${root.steps.length}-steps` : "",
            fixed: {
                width: false,
                height: true
            }
        })

    function arrange(kids: list<Item>): void {
        const snapUp = v => K.Look.snapUp(v, root.dpr);
        const room = Math.max((root.fillWidth ? root.width : root.room) - root.leftPadding - root.rightPadding, 0);
        const across = Tokens.space.s24;
        const down = Tokens.space.s8;
        const lines = [];
        let line = [];
        let x = 0;
        for (const kid of kids) {
            root.fit(kid, room, NaN);
            kid.width = Math.min(kid.width, room);
            kid.height = snapUp(kid.implicitHeight);
            if (line.length > 0 && x + kid.width > room) {
                lines.push(line);
                line = [];
                x = 0;
            }
            line.push(kid);
            x += kid.width + across;
        }
        if (line.length > 0)
            lines.push(line);
        let y = root.topPadding;
        let widest = 0;
        for (const each of lines) {
            const tall = Math.max(...each.map(kid => kid.height));
            let at = root.leftPadding;
            for (const kid of each) {
                kid.x = at;
                kid.y = y + K.Look.centre(tall - kid.height, root.dpr);
                at += kid.width + across;
            }
            widest = Math.max(widest, at - across - root.leftPadding);
            y += tall + down;
        }
        root.implicitWidth = snapUp(root.leftPadding + widest + root.rightPadding);
        root.implicitHeight = snapUp((lines.length > 0 ? y - down : y) + root.bottomPadding);
    }

    Repeater {
        model: root.steps

        Item {
            id: step

            required property string modelData
            required property int index

            // `todo`, `current` or `done`.
            readonly property string place: step.index < root.current ? "done" : step.index === root.current ? "current" : "todo"
            readonly property bool pressable: step.place === "done" && root.backs
            readonly property color ring: step.place === "done" ? Tokens.color.primary_fill : step.place === "current" ? Tokens.color.primary : Tokens.color.outline
            // Unfilled is the done fill with no alpha, so the fill fades in its own hue, not
            // through black.
            readonly property color fill: step.place === "done" ? Tokens.color.primary_fill : K.Look.alpha(Tokens.color.primary_fill, 0)
            readonly property color number: step.place === "done" ? Tokens.color.on_primary_fill : step.place === "current" ? Tokens.color.primary : Tokens.color.on_surface_variant
            readonly property color ink: step.place === "done" ? Tokens.color.on_surface : step.place === "current" ? Tokens.color.primary_lit : Tokens.color.on_surface_variant
            // The current bead glows near at night, as the rail's lit symbols do; never by day.
            readonly property real glow: step.place === "current" && Tokens.mode === "dark" ? 1 : 0
            readonly property real side: Tokens.type.body.icon

            implicitWidth: step.side + Tokens.space.s8 + label.implicitWidth
            implicitHeight: Math.max(step.side, label.implicitHeight)

            Item {
                id: bead

                y: K.Look.centre(step.height - step.side, root.dpr)
                width: step.side
                height: step.side

                property color ring: step.ring
                property color fill: step.fill
                property color number: step.number
                property real glow: step.glow

                Behavior on ring {
                    enabled: !K.Motion.reduced

                    ColorAnimation {
                        duration: Tokens.duration.short
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }

                Behavior on fill {
                    enabled: !K.Motion.reduced

                    ColorAnimation {
                        duration: Tokens.duration.short
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }

                Behavior on number {
                    enabled: !K.Motion.reduced

                    ColorAnimation {
                        duration: Tokens.duration.short
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }

                Behavior on glow {
                    enabled: !K.Motion.reduced

                    NumberAnimation {
                        duration: Tokens.duration.short
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }

                // The near glow: bands that all start at the bead's edge and reach a device pixel
                // further out each, as `kubaos-ui`'s are drawn.
                Repeater {
                    model: bead.glow > 0 ? Math.ceil(Tokens.focus.near * root.dpr - 1e-3) : 0

                    Rectangle {
                        required property int index
                        readonly property real out: (index + 1) / root.dpr
                        readonly property real here: K.Look.nearBand(index, root.dpr)

                        x: -out
                        y: -out
                        width: bead.width + out * 2
                        height: bead.height + out * 2
                        radius: width / 2
                        color: "transparent"
                        border.width: out
                        border.color: K.Look.alpha(Tokens.color.primary, here * bead.glow)
                    }
                }

                Rectangle {
                    anchors.fill: parent
                    radius: width / 2
                    color: bead.fill
                    border.width: K.Look.thin(root.dpr)
                    border.color: bead.ring
                }

                QtObject {
                    id: face

                    readonly property string family: Tokens.type.label.family
                    readonly property int weight: Tokens.type.label.weight
                    readonly property int size: Tokens.type.label.size
                    readonly property int line: Tokens.type.label.line
                    readonly property bool tabular: false
                }

                // The number, its ink centred in the bead on whole device pixels, as an app's
                // initial is on its tile. No probed text: the bead claims nothing.
                Text {
                    readonly property string figure: String(step.index + 1)
                    readonly property real advance: K.Advances.of(face, false, figure)
                    readonly property int wide: Math.ceil(advance * root.dpr - 1e-3)
                    readonly property real middle: K.Ink.middle(face, figure)
                    readonly property int inkline: Math.floor(Math.round(bead.height * root.dpr) / 2 + middle * face.size * root.dpr + 0.5)

                    x: Math.round((Math.round(bead.width * root.dpr) - wide) / 2) / root.dpr
                    y: inkline / root.dpr - baselineOffset
                    text: figure
                    color: bead.number
                    font.family: face.family
                    font.weight: face.weight
                    font.pixelSize: face.size
                    font.hintingPreference: Font.PreferNoHinting
                    renderType: Text.NativeRendering
                }
            }

            K.Text {
                id: label

                x: step.side + Tokens.space.s8
                y: K.Look.centre(step.height - label.implicitHeight, root.dpr)
                text: step.modelData
                style: Tokens.type.label
                maximumLines: 1
                color: step.ink

                Behavior on color {
                    enabled: !K.Motion.reduced

                    ColorAnimation {
                        duration: Tokens.duration.short
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }
            }

            MouseArea {
                anchors.fill: parent
                enabled: step.pressable
                cursorShape: step.pressable ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: root.back(step.index)
            }
        }
    }
}
