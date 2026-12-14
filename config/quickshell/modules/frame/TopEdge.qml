import QtQuick
import Quickshell
import Quickshell.Wayland

// The screen's top edge over a full-screen window: a line of its own over everything, which says
// when the pointer touches it. The frame's window can't: it lies under the full-screen window
// until the bar is asked for.
PanelWindow {
    id: root

    signal touched

    color: "transparent"
    anchors {
        top: true
        left: true
        right: true
    }
    // design-allow(size): the thinnest a layer surface goes, the one row the pointer rests on when
    // it is pushed against the edge.
    implicitHeight: 1
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "qs-edge"
    WlrLayershell.layer: WlrLayer.Overlay

    HoverHandler {
        onHoveredChanged: {
            if (hovered)
                root.touched();
        }
    }
}
