pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import qs.settings

// What the shell's own panels change and remember across restarts, in one file,
// `~/.local/state/quickshell/kubaos.json`: the wallpaper motion mode (`Motion`), whether Bluetooth
// lists its unnamed devices (`Bt`), the Overview's drags made, which end its tip, the battery's
// last few sleeps (`SleepDrain`), and the audio default with each side's own device over it
// (`Audio`). One file has one writer, as each write puts the whole of it. The Command menu's on/off
// pairs read it too (crates/kotodama-kubaos, states.rs).
Singleton {
    id: root

    // "always", "ac" or "never"; empty for `Settings.wallpaperAnimate`.
    property alias animate: prefs.animate
    // Whether Bluetooth's Nearby lists devices that send no name.
    property alias bluetoothUnnamed: prefs.bluetoothUnnamed
    // The Overview's drags made with the pointer, "window" and "space"; both end its tip for good.
    property alias overviewLearned: prefs.overviewLearned
    // The battery's last few sleeps, `[{ hours, wh }]`: how long each lasted and what it drained.
    property alias sleepDrains: prefs.sleepDrains
    // The audio default chosen, by its output's node name, and the node of each side's own
    // device; "" while a side follows the default.
    property alias audioDefault: prefs.audioDefault
    property alias audioOutput: prefs.audioOutput
    property alias audioInput: prefs.audioInput

    FileView {
        path: `${Quickshell.env("XDG_STATE_HOME") || `${Settings.home}/.local/state`}/quickshell/kubaos.json`
        printErrors: false
        atomicWrites: true
        onAdapterUpdated: writeAdapter()
        // First run: no file yet. Write the defaults so the next change has a place to go, and
        // the menu's pairs have a state to read.
        onLoadFailed: error => {
            if (error === FileViewError.FileNotFound)
                writeAdapter();
        }

        JsonAdapter {
            id: prefs

            property string animate: ""
            property bool bluetoothUnnamed: false
            property list<string> overviewLearned: []
            property var sleepDrains: []
            property string audioDefault: ""
            property string audioOutput: ""
            property string audioInput: ""
        }
    }
}
