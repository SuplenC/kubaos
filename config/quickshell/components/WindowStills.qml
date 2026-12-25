import QtQuick
import Quickshell.Wayland
import Quickshell.Widgets
import KubaOS.Components as K

// A screen's windows as stills: each window of a set `services/Stills.qml` took, where Hyprland
// laid it out, a frozen capture of it on the shell's glass, cut to a window's corner. Each capture
// is one frame the compositor copies into this window's texture, asked for as the window is made
// here and never again, so nothing is copied while it shows. A window shows once its capture has
// landed, and one whose capture never lands is left out: its place shows what is behind it.
Item {
    id: root

    // The set's windows of this screen, from the back (`Stills.on(screen)`).
    property var windows: []
    // What the glass blurs: the picture the stills are laid over, in this window.
    property Item behind: null
    // How long a still takes to fade in as it lands; 0, it shows as it lands.
    property int arrival: 0
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    Repeater {
        model: root.windows

        delegate: Item {
            id: still

            required property var modelData
            readonly property bool landed: capture.hasContent

            x: K.Look.snap(still.modelData.x, root.dpr)
            y: K.Look.snap(still.modelData.y, root.dpr)
            width: K.Look.snap(still.modelData.width, root.dpr)
            height: K.Look.snap(still.modelData.height, root.dpr)
            opacity: still.landed ? 1 : 0
            visible: still.opacity > 0

            Behavior on opacity {
                enabled: root.arrival > 0

                NumberAnimation {
                    duration: root.arrival
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }

            K.Glass {
                anchors.fill: parent
                behind: still.visible ? root.behind : null
            }

            ClippingRectangle {
                anchors.fill: parent
                radius: K.Tokens.radius.surface
                color: "transparent"

                ScreencopyView {
                    id: capture

                    anchors.fill: parent
                    live: false
                    paintCursor: false
                    captureSource: still.modelData.toplevel
                }
            }
        }
    }
}
