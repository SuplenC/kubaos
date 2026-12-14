import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services

// The bar along the screen's top, on the glass. Left: workspaces, the live preview (while the home
// is built from a KubaOS checkout) and the window title.
// Center: clock (opens the clock popup). Right: recording indicator (while recording), Keep
// awake and a scheduled action (while on), the Proxy (while on), the keyboard layout (with two
// or more), the update marker (while a KubaOS release waits), tray, the counters (while there is
// one; opens their sheet), the system monitor (opens its popup), the bell (while there is a notification; opens the notifications panel), status (opens
// the control center), power menu.
//
// The layouts (`layout`) hold the same items: "bar", a band `size.bar` tall flush with the
// screen's edges; "floating", one strip `size.bar_strip` tall, its ends round, `size.gap` from the
// top and the sides; "islands", the left, the clock and the right each a strip of its own.
//
// Every group is a pill as tall as the bar's row, flat on it, centred down it on a whole device
// pixel, which an anchor to its middle would miss at 1.25.
Item {
    id: root

    required property ShellScreen screen
    required property QsWindow window
    property string layout: "bar"
    // The pointer has rested on the bell: the frame shows the peek.
    readonly property bool bellPeeking: bell.peeking
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    // The items whose cards open under them.
    readonly property alias clock: clock
    readonly property alias counters: countersPill
    readonly property alias sysmon: sysmonPill
    readonly property alias bell: bell
    readonly property alias status: status

    readonly property bool band: root.layout === "bar"
    readonly property bool islands: root.layout === "islands"
    readonly property real gap: K.Look.snap(K.Tokens.size.gap, root.dpr)
    // How far from the screen's edges the glass stands, and how far in from its ends the items do.
    readonly property real out: root.band ? 0 : root.gap
    readonly property real pad: K.Tokens.space.s4
    // Where the glass ends at the bottom, which the cards hang under, in every layout alike.
    readonly property real foot: root.band ? K.Tokens.size.bar : root.out + K.Tokens.size.bar_strip
    // The glass's pieces, for the window's input: one, or an island per group.
    readonly property list<Item> pieces: root.islands ? [start, middle, end] : [start]

    // How far down what is `height` tall starts, centred in the glass.
    function centred(height: real): real {
        return K.Look.centre(start.height - height, root.dpr);
    }

    implicitHeight: root.foot

    // A group's piece of the glass: an island of its own, or all of it.
    component Piece: Item {
        id: piece

        // How wide its items are, which an island is `pad` wider than at both ends.
        property real holds: 0
        // Where its light stops: where its rounded ends begin to curve.
        readonly property real curve: root.band ? 0 : piece.height / 2

        y: root.out
        width: root.islands ? piece.holds + root.pad * 2 : root.width - root.out * 2
        height: root.foot - root.out

        K.Glass {
            anchors.fill: parent
            visible: root.islands || piece === start
            radius: root.band ? 0 : K.Tokens.radius.full
            flush: root.band
        }
    }

    Piece {
        id: start

        x: root.out
        holds: title.title === "" ? (preview.visible ? preview.x + preview.width : workspaces.x + workspaces.width) - root.pad : title.x + title.width + K.Tokens.space.s8 - root.pad

        Workspaces {
            id: workspaces

            x: root.pad
            y: root.centred(workspaces.height)
            screen: root.screen
        }

        // Beside the workspaces, where the window title gives way to it, so the right side never
        // reaches the clock.
        PreviewIndicator {
            id: preview

            anchors.left: workspaces.right
            anchors.leftMargin: K.Tokens.space.s8
            y: root.centred(preview.height)
        }

        // Anchored to the pill rather than laid out beside it, so its place follows the pill's width
        // as it animates, and its width depends on nothing it sets itself.
        ActiveWindow {
            id: title

            anchors.left: preview.visible ? preview.right : workspaces.right
            anchors.leftMargin: K.Tokens.space.s12
            y: root.centred(title.height)
            room: Math.max(0, middle.x + clock.x - start.x - x - K.Tokens.space.s40)
            screen: root.screen
        }
    }

    Piece {
        id: middle

        x: root.islands ? K.Look.centre(root.width - width, root.dpr) : root.out
        holds: clock.width

        Clock {
            id: clock

            x: K.Look.centre(middle.width - width, root.dpr)
            y: root.centred(clock.height)
        }
    }

    Piece {
        id: end

        x: root.width - root.out - width
        holds: groups.width

        // A positioner, not `K.Row`: a pill's width glides as its content changes, and a positioner
        // follows it each frame without running script.
        Row {
            id: groups

            anchors.right: parent.right
            y: root.centred(K.Tokens.size.bar_row)
            anchors.rightMargin: root.pad
            spacing: K.Tokens.space.s8

            RecordingIndicator {}

            IdleIndicator {}

            ProxyIndicator {}

            KeyboardLayout {}

            UpdateIndicator {}

            Tray {
                window: root.window
            }

            CountersPill {
                id: countersPill
            }

            SysmonPill {
                id: sysmonPill
            }

            Bell {
                id: bell
            }

            Status {
                id: status
            }

            // As tall as the pills, the button, taller, centred in the bar.
            Item {
                implicitWidth: power.implicitWidth
                implicitHeight: K.Tokens.size.bar_row

                K.IconButton {
                    id: power

                    y: root.centred(power.height) - groups.y
                    icon: "power_settings_new"
                    label: "Power"
                    kind: "Tonal"
                    size: "Sm"
                    activeFocusOnTab: false
                    onActivated: Panels.toggle("powermenu")
                }
            }
        }
    }
}
