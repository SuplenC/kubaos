import QtQuick
import KubaOS.Components as K

// The neon focus on its parent, a control whose corners have radius `controlRadius`, lit in the
// control's own `tone`: `kubaos-ui`'s `focus::focus_ring`. One line inside the control's edge, over
// its outline and all it holds, so there is only ever one line and nothing dark between it and the
// glow: on a control without a fill, the tube, `Tokens.focus.tube` wide; on one `filled` with its
// tone, the tone's core, the thin stroke wide. The glow is bands from the control's edge out
// (`focus::rings`). Nothing takes layout space, so focus moving never moves anything. Focus is a
// state of the control, drawn as part of it: the glow is always its full size, clipped by whatever
// clips the control and covered by whatever is drawn over it.
//
// Lit has two looks, and the scene picks one (`signs`): with the signs on the line burns and the
// glow shows; with them off the line is the tone's unlit glass and nothing glows. A key held on a
// lit control (`pressed`) swells its glow `Tokens.focus.pressed_glow` times, and a `hot` tube, one
// with nothing filled under it, runs to its core.
//
// Focus coming and going fades the light over `short` on `standard`; it never strikes.
Item {
    id: root

    // Whether the keyboard is on the control.
    property bool shown: false
    // The control's corner radius.
    property int controlRadius: Tokens.radius.control
    // The tone the line and glow light in: `accent`, `cold`, `error`, `success`, `warning`,
    // `sharing`, or a burning `burn_error`, `burn_success` or `burn_warning`.
    property string tone: "accent"
    // Another tone, and how far the light has turned to it, 0 to 1: a field turning invalid.
    property string toward: "accent"
    property real turned: 0
    // The control is filled with its tone: the line is the tone's core inside the fill's edge.
    property bool filled: false
    // A key holds the control down.
    property bool pressed: false
    // A tube with nothing filled under it: a key's press runs it to the core.
    property bool hot: false
    // The line's colours on a filled control whose fill has line roles of its own, with the signs
    // on and off, `[lit, glass]`, in place of the tone's core and unlit core: `FocusRing::line`.
    property var line: null
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Its tone's colours, turned as far toward the other's as it has.
    readonly property var colours: {
        const own = root.coloursOf(root.tone);
        if (root.turned <= 0)
            return own;
        const other = root.coloursOf(root.toward);
        return own.map((color, i) => K.Look.mix(color, other[i], root.turned));
    }

    // `tone`'s tube, core, glass and unlit core: `kubaos-ui`'s `Tone::tube`, `core`, `glass` and
    // `unlit`. A burning tone's core is its line, and its glass is its unlit core too.
    function coloursOf(tone: string): var {
        const c = Tokens.color;
        switch (tone) {
        case "cold":
            return [c.cold, c.cold_core, c.cold_glass, c.cold_unlit];
        case "error":
            return [c.error, c.error_core, c.error_glass, c.error_unlit];
        case "success":
            return [c.success, c.success_core, c.success_glass, c.success_unlit];
        case "warning":
            return [c.warning, c.warning_core, c.warning_glass, c.warning_unlit];
        case "sharing":
            return [c.sharing, c.sharing_core, c.sharing_glass, c.sharing_unlit];
        case "burn_error":
            return [c.burn_error, c.burn_error_line, c.burn_error_glass, c.burn_error_glass];
        case "burn_success":
            return [c.burn_success, c.burn_success_line, c.burn_success_glass, c.burn_success_glass];
        case "burn_warning":
            return [c.burn_warning, c.burn_warning_line, c.burn_warning_glass, c.burn_warning_glass];
        default:
            return [c.primary, c.primary_core, c.primary_glass, c.primary_unlit];
        }
    }

    readonly property color tube: root.colours[0]
    readonly property color core: root.line ? root.line[0] : root.colours[1]
    readonly property color glass: root.colours[2]
    readonly property color unlit: root.line ? root.line[1] : root.colours[3]
    // The line with the signs as they are, and a hot tube run toward its core by a key's press.
    readonly property color shownLine: {
        const line = root.filled ? K.Look.mix(root.unlit, root.core, root.signs) : K.Look.mix(root.glass, root.tube, root.signs);
        return root.hot && !root.filled ? K.Look.mix(line, root.core, root.press * root.signs) : line;
    }
    // How far down a key's press is, 0 to 1.
    property real press: root.pressed && root.shown ? 1 : 0
    // How many device pixels out the glow reaches.
    readonly property int bands: Math.ceil(Tokens.focus.far * root.dpr - 1e-3)
    // How many times brighter than lit the glow is, as a key's press swells it.
    readonly property real gain: 1 + (Tokens.focus.pressed_glow - 1) * root.press

    // The glow's opacity `d` logical pixels outside the control's edge: `kubaos-ui`'s `focus::glow`.
    function glow(d: real): real {
        const fade = (reach, opacity) => d >= reach ? 0 : opacity * Math.pow(1 - d / reach, 2);
        const near = fade(Tokens.focus.near, Tokens.focus.near_opacity);
        const far = fade(Tokens.focus.far, Tokens.focus.far_opacity);
        return 1 - (1 - near) * (1 - far);
    }

    // The glow at the middle of the `i`th device pixel out, `gain` times as bright, up to opaque.
    function at(i: int): real {
        return i >= root.bands ? 0 : Math.min(1, root.glow((i + 0.5) / root.dpr) * root.gain);
    }

    x: 0
    y: 0
    width: root.parent ? root.parent.width : 0
    height: root.parent ? root.parent.height : 0
    opacity: root.shown ? 1 : 0
    visible: root.opacity > 0

    Behavior on opacity {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Behavior on press {
        NumberAnimation {
            duration: Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    // The glow as bands that all start at the control's edge, each a device pixel wider:
    // `kubaos-ui`'s `focus::rings`. Laid over one another they make `glow` at every device pixel
    // out, and no two edges meet along a curve, so the corners show no seams. Only with the signs
    // on.
    Repeater {
        model: root.visible && root.signs > 0 ? root.bands : 0

        Rectangle {
            required property int index
            // The band's reach outside the control's edge.
            readonly property real out: (index + 1) / root.dpr

            x: -out
            y: -out
            width: root.width + out * 2
            height: root.height + out * 2
            radius: K.Look.outset(root.controlRadius, out)
            color: "transparent"
            border.width: out
            border.color: K.Look.alpha(root.tube, (1 - (1 - root.at(index)) / Math.max(1e-6, 1 - root.at(index + 1))) * root.signs)
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: root.controlRadius
        color: "transparent"
        border.width: root.filled ? K.Look.thin(root.dpr) : K.Look.stroke(Tokens.focus.tube, root.dpr)
        border.color: root.shownLine
    }
}
