import QtQuick

// What it holds cut at a rounded box's edge, as CSS's `overflow: hidden` cuts it on a box with a
// `border-radius`: a WeatherSky, what falls over it and the focus glow on its card. Qt's own `clip`
// cuts at the square.
//
// What it holds is drawn into a texture of whole device pixels, so nothing in it is resampled.
Item {
    id: root

    default property alias content: held.data
    // The corner's radius, in logical pixels.
    property real corner: Tokens.radius.content
    // The largest it will be while it changes size: its texture is made once for that and never
    // again on the way.
    property size room: Qt.size(root.width, root.height)

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property size device: Qt.size(Math.max(1, Math.ceil(root.room.width * root.dpr - 1e-3)), Math.max(1, Math.ceil(root.room.height * root.dpr - 1e-3)))

    Item {
        id: held

        width: root.width
        height: root.height
    }

    ShaderEffectSource {
        id: picture

        sourceItem: held
        hideSource: true
        sourceRect: Qt.rect(0, 0, root.device.width / root.dpr, root.device.height / root.dpr)
        textureSize: root.device
        smooth: false
        visible: false
    }

    ShaderEffect {
        readonly property var source: picture
        readonly property size room: Qt.size(width, height)
        readonly property vector4d box: Qt.vector4d(root.width, root.height, root.corner, root.dpr)

        width: picture.sourceRect.width
        height: picture.sourceRect.height
        fragmentShader: "shaders/rounded.frag.qsb"
    }
}
