import QtQuick
import KubaOS.Components as K

// The gap under a panel's header (or the Command menu's field) and the top of the list or form
// that scrolls beneath it: content scrolled up is faded out instead of being cut flat under the
// header's text, hidden over the gap and whole again 16 under it. Over a footer band, the same at
// the foot. A mask over `view`, never a fill over it, so whatever lies behind it shows through and
// a lit control goes with the rest; at its top and its end nothing is masked, so a lit row there
// keeps its whole glow. A thumb that isn't in `view` stays whole.
//
// A `Scroll` has its own (`headFade`, `footFade`). For any other view, set this over the gap, as
// wide as the view's box: it draws nothing and takes no input.
Item {
    id: root

    // What scrolls: the item that clips it.
    property Item view: null
    // Whether it is scrolled away from its top.
    property bool scrolled: false
    // Whether more of it is below, for a fade over a footer band.
    property bool more: false
    // The room between the header and the view's first row, kept clear: a panel's step, or the
    // Command menu's padding under its field.
    property real gap: K.Tokens.space.s16
    // How far down the view its first row starts, all of it hidden: the gap, or how far past its
    // box the view reaches where that is farther.
    property real clearAbove: root.gap
    // The same from the view's foot, under its last row.
    property real clearBelow: 0
    readonly property real run: K.Tokens.space.s16
    readonly property var probe: ({
            role: "component",
            name: "HeaderFade",
            variant: "",
            fixed: {
                width: false,
                height: false
            }
        })

    // How much of each fade is on.
    property real above: root.scrolled ? 1 : 0
    property real below: root.more ? 1 : 0

    // The gap, then the fade.
    height: root.gap + root.run

    Behavior on above {
        Comes {}
    }

    Behavior on below {
        Comes {}
    }

    component Comes: NumberAnimation {
        duration: K.Tokens.duration.micro
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard
    }

    // The view is drawn apart only while it fades, so at rest it costs nothing.
    Binding {
        target: root.view ? root.view.layer : null
        property: "enabled"
        value: root.above > 0 || root.below > 0
    }

    Binding {
        target: root.view ? root.view.layer : null
        property: "effect"
        value: mask
    }

    Component {
        id: mask

        ShaderEffect {
            property var source
            readonly property real tall: Math.max(1, height)
            readonly property vector4d stops: Qt.vector4d(root.clearAbove / tall, (root.clearAbove + root.run) / tall, 1 - (root.clearBelow + root.run) / tall, 1 - root.clearBelow / tall)
            readonly property vector2d strength: Qt.vector2d(root.above, root.below)

            fragmentShader: Qt.resolvedUrl("shaders/edgefade.frag.qsb")
        }
    }
}
