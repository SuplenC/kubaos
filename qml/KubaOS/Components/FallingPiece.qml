import QtQuick

// One drop, flake or stone of what falls over a WeatherSky, or a drop of a splash:
// `shaders/falling.frag` on an item just larger than it. The WeatherSky shapes it and moves it by
// hand, so a drop on its way down only changes its place. Its lengths and places are in device
// pixels, as the mockups draw them.
ShaderEffect {
    id: root

    // How soft it is, its blur's deviation: a layer's `blur()` in the mockups.
    property real blur: 0
    // Its length from the tail's middle to the head's, and its radius at each end.
    property real length: 0
    property real tail: 0
    property real head: 0
    property real strength: 1
    // Its colour, its opacity with it: not a `color`, which Qt hands a shader premultiplied.
    property vector4d color: Qt.vector4d(1, 1, 1, 1)
    property bool streak: false
    property bool stone: false

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Past the capsule's edge the blur has faded out in three deviations.
    readonly property real margin: Math.max(root.tail, root.head) + 3 * root.blur
    readonly property vector4d shape: Qt.vector4d(root.length, root.tail, root.head, root.strength)
    readonly property vector4d room: Qt.vector4d(2 * root.margin, root.length + 2 * root.margin, root.margin + root.length, root.blur)
    readonly property vector2d kind: Qt.vector2d(root.streak ? 1 : 0, root.stone ? 1 : 0)

    width: root.room.x / root.dpr
    height: root.room.y / root.dpr
    fragmentShader: "shaders/falling.frag.qsb"

    // Points it the way (`dx`, `dy`), the tail behind the head, that vector's length long.
    function point(dx: real, dy: real): void {
        root.length = Math.hypot(dx, dy);
        root.rotation = root.length > 0 ? Math.atan2(-dx, dy) * 180 / Math.PI : 0;
    }

    // Puts the head's middle at (`hx`, `hy`).
    function place(hx: real, hy: real): void {
        const turn = root.rotation * Math.PI / 180;
        root.x = (hx + Math.sin(turn) * root.length / 2) / root.dpr - root.width / 2;
        root.y = (hy - Math.cos(turn) * root.length / 2) / root.dpr - root.height / 2;
    }
}
