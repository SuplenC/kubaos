import QtQuick
import Quickshell.Wayland
import Quickshell.Widgets

// One window's still: a frozen capture of `toplevel` (a handle from a set `services/Stills.qml`
// took), cut to `radius` over its `color` until the capture lands. The capture is one frame the
// compositor copies into this window's texture as the still is made and never again, so nothing
// is copied while it shows; the handle follows its window wherever it goes.
ClippingRectangle {
    id: root

    property var toplevel: null
    readonly property bool landed: capture.hasContent

    color: "transparent"

    ScreencopyView {
        id: capture

        anchors.fill: parent
        live: false
        paintCursor: false
        captureSource: root.toplevel
    }
}
