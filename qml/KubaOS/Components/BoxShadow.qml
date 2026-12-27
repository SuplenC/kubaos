import QtQuick
import KubaOS.Components as K

// The two layers of shadow its parent's box casts, as the mockups' `box-shadow` draws them: each
// the box moved down by its offset and blurred by a Gaussian whose standard deviation is half its
// blur, the box itself left out. It reaches as far past the box as its shadows do.
//
// A shader works each pixel out in closed form (shaders/boxshadow.frag), so a part casts its shadow
// at any size for the cost of the pixels it covers, with no picture made or blurred. Qt's
// RectangularShadow keeps its full strength under the box, where a Gaussian wider than the box has
// already faded; MultiEffect's shadow would blur a layer of its own for every part.
ShaderEffect {
    id: root

    property real corner: 0
    // Whether the part's fill is opaque, so it hides what lies under it: the shadow then runs on
    // under the box's edge rather than being cut there, where the fill's antialiased edge and the
    // cut's would each let a share of the background through.
    property bool opaque: false
    // Each layer by a shadow's tokens: how far down it falls, its blur and its opacity.
    property real nearY: 0
    property real nearBlur: 0
    property real nearOpacity: 0
    property real farY: 0
    property real farBlur: 0
    property real farOpacity: 0

    // Four deviations past the farther layer, beyond which a Gaussian holds no visible share.
    readonly property real reach: Math.ceil(Math.max(root.nearY + 2 * root.nearBlur, root.farY + 2 * root.farBlur))

    // The colour it casts: the shadow's, or a tone's for a glow.
    property color color: K.Tokens.color.shadow

    // The shader's uniforms, by name.
    readonly property size size: Qt.size(root.width, root.height)
    readonly property rect box: Qt.rect(root.reach, root.reach, root.width - 2 * root.reach, root.height - 2 * root.reach)
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real uncut: root.opaque ? 1 : 0
    readonly property vector4d near: Qt.vector4d(0, root.nearY, root.nearBlur / 2, root.nearOpacity)
    readonly property vector4d far: Qt.vector4d(0, root.farY, root.farBlur / 2, root.farOpacity)

    anchors.fill: parent
    anchors.margins: -root.reach
    // Resolved here: a bare path is read against the file that makes the shadow.
    fragmentShader: Qt.resolvedUrl("shaders/boxshadow.frag.qsb")
}
