import QtQuick
import Quickshell
import Quickshell.Wayland

// The bar's exclusive zone: an empty, click-through window along the top edge, so tiled windows
// start under the bar. Hyprland's own gaps keep them `size.gap` from it and from the screen's
// other edges. Kept apart from Frame.qml so that window never has to be re-placed by the
// compositor, and the bar sliding away moves no window.
PanelWindow {
    id: root

    // The bar's lower edge.
    property real foot: 0

    color: "transparent"
    anchors {
        top: true
        left: true
        right: true
    }
    // design-allow(size): a layer surface can't be empty; this one only reserves its zone.
    implicitHeight: 1
    exclusiveZone: root.foot
    mask: Region {}
    WlrLayershell.namespace: "qs-exclusion"
    WlrLayershell.layer: WlrLayer.Bottom
}
