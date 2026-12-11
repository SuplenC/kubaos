import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services

// The top edge of the frame. Left: workspaces, the live preview (while the home is built from a
// KubaOS checkout) and the window title.
// Center: clock (opens the clock popup). Right: recording indicator (while recording), Keep
// awake and a scheduled action (while on), the Proxy (while on), the keyboard layout (with two
// or more), the update marker (while a KubaOS release waits), tray, the counters (while there is
// one; opens their sheet), the system monitor (opens its popup), the bell (while there is a notification; opens the notifications panel), status (opens
// the control center), power menu.
//
// Every group is a pill as tall as the bar's row, flat on it, centred down it on a whole device
// pixel, which an anchor to its middle would miss at 1.25.
Item {
    id: root

    required property ShellScreen screen
    required property QsWindow window
    // The pointer has rested on the bell: the frame shows the peek.
    readonly property bool bellPeeking: bell.peeking
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    // How far down what is `height` tall starts, centred in the bar.
    function centred(height: real): real {
        return K.Look.centre(root.height - height, root.dpr);
    }

    Workspaces {
        id: workspaces

        anchors.left: parent.left
        anchors.leftMargin: K.Tokens.space.s8
        anchors.verticalCenter: parent.verticalCenter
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
        anchors.left: preview.visible ? preview.right : workspaces.right
        anchors.leftMargin: K.Tokens.space.s12
        anchors.verticalCenter: parent.verticalCenter
        room: Math.max(0, clock.x - x - K.Tokens.space.s40)
        screen: root.screen
    }

    Clock {
        id: clock

        anchors.horizontalCenter: parent.horizontalCenter
        y: root.centred(clock.height)
    }

    // A positioner, not `K.Row`: a pill's width glides as its content changes, and a positioner
    // follows it each frame without running script.
    Row {
        id: groups

        anchors.right: parent.right
        y: root.centred(K.Tokens.size.bar_row)
        anchors.rightMargin: K.Tokens.space.s8
        spacing: K.Tokens.space.s8

        RecordingIndicator {}

        IdleIndicator {}

        ProxyIndicator {}

        KeyboardLayout {}

        UpdateIndicator {}

        Tray {
            window: root.window
        }

        CountersPill {}

        SysmonPill {}

        Bell {
            id: bell
        }

        Status {}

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
