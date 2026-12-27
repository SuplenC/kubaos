import QtQuick
import KubaOS.Components as K

// Words in the middle of their box on whole device pixels, as `kubaos-ui`'s calendar centres
// them: across as a stack centres, an odd spare device pixel after them, and down to the nearest
// one. A calendar's own: its numbers and its names.
Item {
    id: root

    property alias text: label.text
    property alias style: label.style
    property alias color: label.color

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    K.Text {
        id: label

        x: K.Look.centre(root.width - width, root.dpr)
        y: K.Look.snap((root.height - height) / 2, root.dpr)
    }
}
