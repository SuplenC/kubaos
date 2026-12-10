import QtQuick
import KubaOS.Components as K

// The state model every control shares (`docs/DESIGN.md`, "States"): `kubaos-ui`'s `control`. The
// face of `control`, a `Pressable`, under its content, at the corners it is given: rest, hovered,
// pressed, lit and disabled, each its own colours, computed from the live tone.
//
// Hovered and pressed are quiet. A control with a `fill` of its own moves it toward its pressed
// fill: `rise` of the way, `opacity.hover` / `opacity.press` of it under the pointer and all of it
// pressed, over `short` as the pointer comes and goes and `micro` as a press goes down. A control
// with no surface of its own (no `fill`) takes the state layer instead, a faint shape of
// `on_surface`, as far as the same rise; a fill that is a tint of a tone (a tinted chip's) or the
// top of the container ladder (an off switch's track) takes it over the fill, as far as
// `layerOver` says. Lit, focused from the keyboard, its fill and its label (`shownInk`, for the
// content to take) fade to their lit colours over `short`, those of the signs
// on or off as the scene has them; the line and the glow are the `FocusRing`'s.
Rectangle {
    id: root

    // The control whose pointer, press and keys it shows.
    required property K.Pressable control
    // Its own fill in each state and look, `{ rest, lit, litOff, pressed }`, or null for the state
    // layer: `control::Fill`.
    property var fill: null
    // Its label and symbols' colour, `{ rest, lit, litOff }`: `control::Ink`. Hover and press leave
    // it at rest.
    property var ink: ({
            rest: Tokens.color.on_surface,
            lit: Tokens.color.on_surface,
            litOff: Tokens.color.on_surface
        })
    // How much of the state layer lies over its fill, 0 to 1: a tinted chip's all of it, an off
    // switch's track as far as it is off. Without a fill the state layer is the face.
    property real layerOver: 0
    // Whether the keyboard has lit it.
    property bool lit: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    // How far the pointer is over it, how far down a press is, and how far lit, 0 to 1.
    property real hover: root.control.hovered ? 1 : 0
    property real press: root.control.down ? 1 : 0
    property real light: root.lit && root.control.enabled ? 1 : 0
    // How far its fill has gone toward its pressed fill: `control::rise`.
    readonly property real rise: Math.max(root.hover * Tokens.opacity.hover / Tokens.opacity.press, root.press)
    // The colour its label and symbols take: `Ink::shown`, or dimmed when disabled.
    readonly property color shownInk: root.control.enabled ? K.Look.mix(root.ink.rest, K.Look.mix(root.ink.litOff, root.ink.lit, root.signs), root.light) : K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)

    anchors.fill: parent
    color: {
        if (!root.control.enabled)
            return root.fill ? K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_container) : "transparent";
        if (!root.fill)
            return K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.press * root.rise);
        const lit = K.Look.mix(root.fill.litOff, root.fill.lit, root.signs);
        return K.Look.mix(K.Look.mix(root.fill.rest, lit, root.light), root.fill.pressed, root.rise);
    }

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        visible: root.fill !== null && root.control.enabled && root.layerOver > 0
        color: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.press * root.rise * root.layerOver)
    }

    Behavior on hover {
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

    Behavior on light {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }
}
