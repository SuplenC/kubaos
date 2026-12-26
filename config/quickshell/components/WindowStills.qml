import QtQuick
import KubaOS.Components as K

// A screen's windows as stills: each window of a set `services/Stills.qml` took, where Hyprland
// laid it out, its still (`WindowStill.qml`) on the shell's glass, cut to a window's corner. A
// window shows once its capture has landed, and one whose capture never lands is left out: its
// place shows what is behind it.
//
// What plays on the still (the power menu's desktop) dresses each window by its address: it
// fades, drops, and for one that won't quit lights its `warning` tube and says why on a chip in its
// corner.
Item {
    id: root

    // The set's windows of this screen, from the back (`Stills.on(screen)`).
    property var windows: []
    // What the glass blurs: the picture the stills are laid over, in this window.
    property Item behind: null
    // How long a still takes to fade in as it lands; 0, it shows as it lands.
    property int arrival: 0
    // Each window's dress by its address, `{ opacity, drop, refuse, why }`: its fade, its drop of
    // `space.s64`, and for one that won't quit its tube and its chip, lit from 0 to 1, and the chip's
    // words. A window it doesn't name stands as it was taken.
    property var looks: ({})
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    Repeater {
        model: root.windows

        delegate: Item {
            id: still

            required property var modelData
            readonly property bool landed: capture.landed
            readonly property var look: root.looks[still.modelData.address] ?? null
            readonly property real refuse: still.look?.refuse ?? 0

            x: K.Look.snap(still.modelData.x, root.dpr)
            y: K.Look.snap(still.modelData.y + (still.look?.drop ?? 0) * K.Tokens.space.s64, root.dpr)
            width: K.Look.snap(still.modelData.width, root.dpr)
            height: K.Look.snap(still.modelData.height, root.dpr)
            opacity: (still.landed ? 1 : 0) * (still.look?.opacity ?? 1)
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

            WindowStill {
                id: capture

                anchors.fill: parent
                radius: K.Tokens.radius.surface
                toplevel: still.modelData.toplevel
            }

            K.FocusRing {
                shown: still.refuse > 0
                tone: "warning"
                controlRadius: K.Tokens.radius.surface
            }

            K.Chip {
                anchors.top: parent.top
                anchors.right: parent.right
                anchors.topMargin: K.Tokens.space.s12
                anchors.rightMargin: K.Tokens.space.s12
                visible: still.refuse > 0
                opacity: still.refuse
                kind: "Warning"
                icon: "warning"
                // The app's own words, one line, cut at the window's edge.
                text: (still.look?.why ?? "").replace(/\s+/g, " ")
                room: still.width - 2 * K.Tokens.space.s12
                tabStop: false
            }
        }
    }
}
