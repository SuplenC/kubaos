import QtQuick
import KubaOS.Components as K

// A light cast on what lies under it, falling off from the middle of its box to the box's edge
// in the box's own shape (a wide box casts a wide light): whole `strength` in the middle, a quarter
// at `falloff` of the way out, nothing at the edge. Dithered under one 8-bit step, so a faint light
// on a dark wall falls off smoothly, where a gradient's levels would show as rings
// (shaders/radiallight.frag).
ShaderEffect {
    id: root

    property color color: K.Tokens.color.primary
    // How strong it is in the middle, 0 to 1.
    property real strength: 1
    // Where it has fallen to a quarter, a share of the way to the edge.
    property real falloff: 0.5

    visible: root.strength > 0
    // Resolved here: a bare path is read against the file that makes the light.
    fragmentShader: Qt.resolvedUrl("shaders/radiallight.frag.qsb")
}
