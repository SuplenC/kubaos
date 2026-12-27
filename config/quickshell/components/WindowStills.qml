import QtQuick
import Quickshell.Widgets
import KubaOS.Components as K

// A screen's windows as stills: each window of a set `services/Stills.qml` took, where Hyprland
// laid it out, its still (`WindowStill.qml`) on the shell's glass, cut to a window's corner. A
// window shows once its capture has landed, and one whose capture never lands is left out: its
// place shows what is behind it.
//
// What plays on the still (the power menu's desktop) dresses each window by its address: it
// fades, drops, and for one that won't quit lights its `warning` tube and says why on a chip in its
// corner.
//
// A set drawn in many places at once, as the wallpaper picker's frames draw it, is captured once:
// one WindowStills holds the captures (`bare`) and the others draw them (`captures`), each on its
// own glass over its own picture.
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
    // The stills whose captures these draw, the same windows in the same order; null, these
    // capture their own.
    property Item captures: null
    // Only the captures, for others to draw: no glass, and nothing of its own on show.
    property bool bare: false
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // How many of its windows are made here, so those drawing its captures look again as they are.
    readonly property int made: stills.count

    // The capture of the window at `index`, or null before it is made.
    function captureAt(index: int): Item {
        return stills.itemAt(index)?.capture ?? null;
    }

    Repeater {
        id: stills

        model: root.windows

        delegate: Item {
            id: still

            required property var modelData
            required property int index
            readonly property Item capture: root.captures ? (root.captures.made > still.index ? root.captures.captureAt(still.index) : null) : (own.item ?? null)
            readonly property bool landed: still.capture?.landed ?? false
            readonly property var look: root.looks[still.modelData.address] ?? null
            readonly property real refuse: still.look?.refuse ?? 0

            x: K.Look.snap(still.modelData.x, root.dpr)
            y: K.Look.snap(still.modelData.y + (still.look?.drop ?? 0) * K.Tokens.space.s64, root.dpr)
            width: K.Look.snap(still.modelData.width, root.dpr)
            height: K.Look.snap(still.modelData.height, root.dpr)
            opacity: (root.bare || still.landed ? 1 : 0) * (still.look?.opacity ?? 1)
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
                visible: !root.bare
                behind: still.visible && !root.bare ? root.behind : null
            }

            ClippingRectangle {
                anchors.fill: parent
                radius: K.Tokens.radius.surface
                color: "transparent"

                // Square: the corner is cut here, so another drawing the capture at its own size
                // cuts its own.
                Loader {
                    id: own

                    anchors.fill: parent
                    active: root.captures === null
                    sourceComponent: WindowStill {
                        toplevel: still.modelData.toplevel
                    }
                }

                // Another's capture of this window, drawn here; the one it is drawn from shows
                // nowhere of its own.
                ShaderEffectSource {
                    anchors.fill: parent
                    visible: root.captures !== null
                    sourceItem: root.captures !== null ? still.capture : null
                    hideSource: true
                }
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
