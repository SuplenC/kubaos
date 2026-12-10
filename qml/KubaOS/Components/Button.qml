import QtQuick
import KubaOS.Components as K

// A button with a label: `kubaos-ui`'s `button::button`. Six kinds by what it is for, three sizes;
// an optional icon leads the label, or trails it on a button that goes forward, or a chevron
// trails it on one that discloses something. Its states are the state model's (`ControlFace`):
// each kind names its fill, its label and its line in each state and look, from
// `ButtonMetrics.colours`. The control radius; the label's line fills the control's content
// height, so it centres on the grid. Every kind with a box is at least its size's least width,
// its content centred in it.
K.Pressable {
    id: root

    property string text
    // `Filled`, `Tonal`, `Text`, `Danger`, `Success` or `Warning`.
    property string kind: "Filled"
    // The colours it wears: `Accent`, or `Sharing` on a Tonal or Text button, `Error` on a Text
    // one; any other kind keeps the accent's.
    property string wears: "Accent"
    // `Sm`, `Md` or `Lg`.
    property string size: "Md"
    // A symbol beside the label, or none.
    property string icon: ""
    // The icon after the label: a button that goes forward.
    property bool trailing: false
    // It discloses something: an `expand_more` chevron after the label, turned a half while what it
    // discloses is `open`, turning with it over `medium`.
    property bool disclosure: false
    property bool open: false
    // The labels it changes between (Show and Hide): it holds the widest one's width whichever it
    // says, its label centred, so it keeps its place and size as it flips.
    property var alternatives: []
    // Held, not pressed: `activated` once it has been held for `duration.hold`, with the pointer or
    // with Enter or Space kept down, never on a press. Held, its body fills from its start in its
    // kind's hold fill; let go early it runs back over `short`, and once it has acted it empties
    // the same way.
    property bool held: false
    // How far it has filled, 0 to 1. The hold moves it; a sample pins it.
    property real hold: 0
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property var metrics: K.ButtonMetrics.of(root.size)
    readonly property bool boxed: root.kind !== "Text"
    // The space at its sides where a button bar sets it in as one box (`ButtonBar.inset`), or 0 for
    // its size's own.
    property real barPadding: 0
    readonly property real padding: root.barPadding > 0 ? root.barPadding : root.boxed ? root.metrics.padding : root.metrics.textPadding
    readonly property var colours: K.ButtonMetrics.colours(root.kind, root.wears)
    readonly property bool lit: root.focused && root.enabled
    readonly property string glow: K.ButtonMetrics.glow(root.kind)
    // Held by the pointer only while the pointer stays on it: leaving it lets go.
    readonly property bool holding: root.held && root.enabled && (root.keyDown || (root.pointerDown && root.pointerOver))
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real least: root.boxed ? root.metrics.least : 0
    readonly property var probe: ({
            role: "component",
            name: "Button",
            variant: [root.kind, root.size, root.disclosure ? "disclosure" : root.icon === "" ? "" : root.trailing ? "trailing-icon" : "leading-icon"].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: true
            }
        })

    implicitWidth: Math.max(K.Look.snapUp(content.implicitWidth + root.padding * 2, root.dpr), root.least)
    implicitHeight: root.metrics.height
    instant: !root.held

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
        radius: Tokens.radius.control
        fill: root.colours.fill
        ink: root.colours.ink
        lit: root.lit
        signs: root.signs
    }

    Loader {
        id: content

        // Centred where it is held wider than it needs: a box's least width, or the full width of
        // a stacked button bar.
        x: root.padding + K.Look.centre(root.width - root.padding * 2 - content.implicitWidth, root.dpr)
        y: (root.metrics.height - root.metrics.label.line) / 2
        sourceComponent: inside
        onLoaded: {
            item.ink = Qt.binding(() => face.shownInk);
            item.glows = true;
        }
    }

    // The fill as it is held and a copy of the content in the fill's own label colour, cut at how
    // far it has gone, so the words read on either side of its edge; the cut is a straight edge.
    Item {
        // A picture of the content, not more of it: the geometry check leaves it out.
        readonly property bool overlay: true

        width: root.width * root.hold
        height: root.height
        clip: true
        visible: root.enabled && root.hold > 0

        Rectangle {
            width: root.width
            height: root.height
            radius: Tokens.radius.control
            color: root.colours.hold[0]
        }

        Loader {
            x: content.x
            y: content.y
            active: parent.visible
            sourceComponent: inside
            onLoaded: item.ink = Qt.binding(() => root.colours.hold[1])
        }
    }

    Component {
        id: inside

        K.Row {
            property color ink
            property bool glows: false

            gap: root.metrics.gap

            K.IconInLine {
                visible: root.icon !== "" && !root.trailing && !root.disclosure
                name: root.icon
                size: root.metrics.icon
                line: root.metrics.label.line
                color: parent.ink

                K.LitContent {
                    shown: root.lit && parent.parent.glows && root.glow !== ""
                    tone: root.colours.tone
                    which: root.glow
                    signs: root.signs
                    copy: symbol
                }
            }

            K.Text {
                text: root.text
                style: root.metrics.label
                color: parent.ink
                alternatives: root.alternatives
                horizontalAlignment: Text.AlignHCenter

                K.LitContent {
                    shown: root.lit && parent.parent.glows && root.glow !== ""
                    tone: root.colours.tone
                    which: root.glow
                    signs: root.signs
                    copy: words
                }
            }

            K.IconInLine {
                visible: root.icon !== "" && root.trailing && !root.disclosure
                name: root.icon
                size: root.metrics.icon
                line: root.metrics.label.line
                color: parent.ink

                K.LitContent {
                    shown: root.lit && parent.parent.glows && root.glow !== ""
                    tone: root.colours.tone
                    which: root.glow
                    signs: root.signs
                    copy: symbol
                }
            }

            K.IconInLine {
                visible: root.disclosure
                name: "expand_more"
                size: root.metrics.icon
                line: root.metrics.label.line
                color: parent.ink
                turned: root.open ? 180 : 0

                Behavior on turned {
                    NumberAnimation {
                        duration: Tokens.duration.medium
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }
            }
        }
    }

    Component {
        id: words

        K.Text {
            text: root.text
            style: root.metrics.label
            alternatives: root.alternatives
            horizontalAlignment: Text.AlignHCenter
        }
    }

    Component {
        id: symbol

        K.IconInLine {
            name: root.icon
            size: root.metrics.icon
            line: root.metrics.label.line
        }
    }

    K.FocusRing {
        shown: root.lit
        tone: root.colours.tone
        filled: K.ButtonMetrics.filled(root.kind)
        line: root.colours.line
        hot: root.kind === "Text"
        pressed: root.keyDown
        signs: root.signs
        controlRadius: Tokens.radius.control
    }
}
