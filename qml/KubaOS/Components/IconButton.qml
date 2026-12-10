import QtQuick
import QtQuick.Shapes
import KubaOS.Components as K

// A circle with a symbol, as tall as the label button of its size: `kubaos-ui`'s
// `button::icon_button`. Its `label` is required: an icon alone says nothing out loud, so the
// label is its accessible name and shows in a hint while the pointer is over it or the keyboard
// is on it. It takes a button's kinds, with their colours in each state from
// `ButtonMetrics.colours`, on the state model every control shares (`ControlFace`), and the icon of
// the label button of its size.
//
// A held one (`held`) acts only once held for `duration.hold`, with the pointer or with Enter or
// Space kept down: while it is held the Spinner's ring is drawn round its circle in place of its
// lit line and glow, its arc running clockwise from the top as the hold fills; let go early, the
// ring is gone at once and the hold runs back over `short`.
K.Pressable {
    id: root

    required property string icon
    required property string label
    // `Filled`, `Tonal`, `Text`, `Danger`, `Success` or `Warning`.
    property string kind: "Filled"
    // `Sm`, `Md` or `Lg`.
    property string size: "Md"
    // A `Tooltip` among its children explains it, so its hint stays hidden: the card says its name
    // and more, and a bubble under it as well would say the name twice.
    property bool explained: false
    // Its symbol morphs between two states in place of `icon` (`play_pause`), in the second while
    // `on`. The owner names the button for what a press does.
    property string morph: ""
    property bool on: false
    // Its hint above it whatever the room: a button in a toolbar at a container's foot.
    property bool hintAbove: false
    // Where its hint sits across it: `centre`, `start`, or `end`, held inside the window at its
    // end (a page title's reset).
    property string hintHeld: "centre"
    // Held, not pressed: `activated` once it has been held for `duration.hold`.
    property bool held: false
    // How far its hold has gone, 0 to 1. The hold moves it; a sample pins it.
    property real hold: 0
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property var metrics: K.ButtonMetrics.of(root.size)
    readonly property var colours: K.ButtonMetrics.colours(root.kind, "Accent")
    readonly property bool lit: root.focused && root.enabled
    readonly property string glow: K.ButtonMetrics.glow(root.kind)
    // Held by the pointer only while the pointer stays on it: leaving it lets go.
    readonly property bool holding: root.held && root.enabled && (root.keyDown || (root.pointerDown && root.pointerOver))
    // The ring shows while it is held, or pinned part way by a sample, never as the hold runs back.
    readonly property bool ringing: root.held && root.enabled && root.hold > 0 && !(filling.running && filling.to === 0)
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "IconButton",
            variant: `${root.kind} ${root.size}`,
            fixed: {
                width: true,
                height: true
            }
        })

    implicitWidth: root.metrics.height
    implicitHeight: root.metrics.height
    instant: !root.held
    Accessible.name: root.label
    Accessible.role: Accessible.Button

    // Pressed on, it fills on to the end over what is left of `duration.hold`; let go, it runs
    // back.
    onHoldingChanged: {
        if (root.holding)
            root.fill();
        else if (root.hold > 0)
            root.empty();
    }

    function fill(): void {
        filling.stop();
        filling.to = 1;
        filling.duration = Tokens.duration.hold * (1 - root.hold);
        filling.easing.bezierCurve = Tokens.easing.linear;
        filling.start();
    }

    function empty(): void {
        filling.stop();
        filling.to = 0;
        filling.duration = Tokens.duration.short;
        filling.easing.bezierCurve = Tokens.easing.standard;
        filling.start();
    }

    NumberAnimation {
        id: filling

        target: root
        property: "hold"
        easing.type: Easing.BezierSpline
        onFinished: {
            if (!root.holding || root.hold < 1)
                return;
            root.activated();
            root.empty();
        }
    }

    K.ControlFace {
        id: face

        control: root
        radius: Tokens.radius.full
        fill: root.colours.fill
        ink: root.colours.ink
        lit: root.lit
        signs: root.signs
    }

    Loader {
        id: glyph

        x: K.Look.snap((root.width - root.metrics.icon) / 2, root.dpr)
        y: K.Look.snap((root.height - root.metrics.icon) / 2, root.dpr)
        sourceComponent: symbol
        onLoaded: item.color = Qt.binding(() => face.shownInk)

        K.LitContent {
            shown: root.lit && root.glow !== ""
            tone: root.colours.tone
            which: root.glow
            signs: root.signs
            copy: symbol
        }
    }

    Component {
        id: symbol

        Loader {
            property color color

            sourceComponent: root.morph !== "" ? morphing : still
            onLoaded: item.color = Qt.binding(() => color)

            Component {
                id: still

                K.Icon {
                    name: root.icon
                    size: root.metrics.icon
                }
            }

            Component {
                id: morphing

                K.MorphIcon {
                    pair: root.morph
                    on: root.on
                    size: root.metrics.icon
                }
            }
        }
    }

    // The Spinner's ring round the circle, the thin stroke inside its edge: on a Text or Tonal
    // button the accent, as the tube it stands in for, its core at night; on a filled kind its
    // label's colour, which keeps its contrast on the fill. At night it glows as lit content does.
    Item {
        id: ring

        // What the ring draws, not more of the button: the geometry check leaves it out.
        readonly property bool overlay: true
        readonly property bool night: Tokens.mode === "dark"
        readonly property color ink: K.ButtonMetrics.filled(root.kind) ? root.colours.ink.rest : ring.night ? Tokens.color.primary_core : Tokens.color.primary
        readonly property real stroke: K.Look.thin(root.dpr)
        readonly property real round: root.width / 2 - ring.stroke / 2
        readonly property int bands: Math.ceil(Tokens.focus.content_near * root.dpr - 1e-3)

        // The content glow at the middle of the `i`th device pixel out: `LitContent.at`.
        function at(i: int): real {
            const d = (i + 0.5) / root.dpr;
            return i >= ring.bands || d >= Tokens.focus.content_near ? 0 : Tokens.focus.content_glow * Math.pow(1 - d / Tokens.focus.content_near, 2);
        }

        // How far past the arc the `i`th band reaches each side: `i + 1` device pixels.
        function reach(i: int): real {
            return (i + 1) / root.dpr;
        }

        // The `i`th band's opacity, one band standing for the three copies `LitContent` lays beside
        // a straight stroke.
        function band(i: int): real {
            return 1 - (1 - ring.at(i)) / Math.max(1e-6, 1 - ring.at(i + 1));
        }

        anchors.fill: parent
        visible: root.ringing

        Shape {
            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer

            ShapePath {
                fillColor: "transparent"
                strokeColor: K.Look.alpha(ring.ink, Tokens.opacity.spinner_track)
                strokeWidth: ring.stroke

                PathAngleArc {
                    centerX: root.width / 2
                    centerY: root.height / 2
                    radiusX: ring.round
                    radiusY: ring.round
                    startAngle: 0
                    sweepAngle: 360
                }
            }
        }

        Repeater {
            model: ring.night && ring.visible ? ring.bands : 0

            Shape {
                required property int index

                anchors.fill: parent
                preferredRendererType: Shape.CurveRenderer

                ShapePath {
                    fillColor: "transparent"
                    strokeColor: K.Look.alpha(ring.ink, ring.band(index))
                    strokeWidth: ring.stroke + 2 * ring.reach(index)
                    capStyle: ShapePath.RoundCap

                    PathAngleArc {
                        centerX: root.width / 2
                        centerY: root.height / 2
                        radiusX: ring.round
                        radiusY: ring.round
                        startAngle: -90
                        sweepAngle: 360 * root.hold
                    }
                }
            }
        }

        Shape {
            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer

            ShapePath {
                fillColor: "transparent"
                strokeColor: ring.ink
                strokeWidth: ring.stroke
                capStyle: ShapePath.RoundCap

                PathAngleArc {
                    centerX: root.width / 2
                    centerY: root.height / 2
                    radiusX: ring.round
                    radiusY: ring.round
                    startAngle: -90
                    sweepAngle: 360 * root.hold
                }
            }
        }
    }

    // Held, the ring takes the lit line's place on the same edge, and the line and its glow give
    // way at once.
    K.FocusRing {
        visible: !root.ringing
        shown: root.lit
        tone: root.colours.tone
        filled: K.ButtonMetrics.filled(root.kind)
        line: root.colours.line
        hot: root.kind === "Text"
        pressed: root.keyDown
        signs: root.signs
        controlRadius: Tokens.radius.full
    }

    K.Hint {
        text: root.label
        shown: !root.explained && (root.lit || root.pointerOver)
        held: root.hintHeld
        above: root.hintAbove
    }
}
