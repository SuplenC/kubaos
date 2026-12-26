//@ pragma UseQApplication
// Qt swaps a picture for an `@2x` file beside it on a scaled screen; the shell picks its pictures'
// sizes itself (the power menu's sign, at the size the splash draws it).
//@ pragma Env QT_HIGHDPI_DISABLE_2X_IMAGE_LOADING=1

import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.settings
import qs.modules.frame
import qs.modules.lock
import qs.modules.menu
import qs.modules.polkit
import qs.modules.wallpaper

// Entry point. Each screen gets a wallpaper and a frame (bar, border and every
// panel; see modules/frame/Frame.qml). The lock screen, polkit agent and IPC
// exist once, and so does the Command menu: `kotodama toggle` reaches one menu
// only. See README.md for the file map.
ShellRoot {
    // The components' motion settings follow the user's.
    Binding {
        target: K.Motion
        property: "stutter"
        value: Settings.neonFlicker
    }

    Variants {
        model: Quickshell.screens

        Scope {
            id: perScreen

            required property ShellScreen modelData

            Wallpaper {
                screen: perScreen.modelData
            }

            Frame {
                screen: perScreen.modelData
            }
        }
    }

    Lock {}

    Menu {}

    LazyLoader {
        active: Settings.polkitAgent

        Polkit {}
    }

    IpcHandlers {}
}
