import QtQuick
import Quickshell
import Quickshell.Io
import qs.services
import qs.settings
import "depth.js" as Depth

// The wallpaper the lock draws and its depth (docs/CONTRACTS.md, "Wallpaper depth"): the
// wallpaper's still, a video's poster; its cut-out and tint where the wallpaper-depth Suite made
// them for a picture of your own; and the settings, read as the session locks. Nothing here holds
// the lock up: until a file reads, or when it doesn't, the lock draws the picture flat.
Scope {
    id: root

    // Whether the session is locked: the settings and the picture's files are read again as it
    // locks.
    property bool locked: false

    readonly property string path: Wallpapers.current
    // The picture the lock draws: the wallpaper, or a video's poster, or none.
    readonly property string still: Wallpapers.isVideo(root.path) ? Wallpapers.poster(root.path) : root.path
    readonly property var settings: Depth.settings(settingsFile.text())
    readonly property var made: Depth.sidecar(sidecarFile.text())
    readonly property bool shipped: root.path.startsWith(`${Settings.wallpaperSets}/`)
    readonly property string folder: `${Quickshell.env("XDG_CACHE_HOME") || `${Quickshell.env("HOME")}/.cache`}/kubaos/wallpapers/${Qt.md5(root.path)}`
    // A cut-out of a picture of your own, while the settings give it one.
    readonly property bool cut: root.path !== "" && !root.shipped && root.settings.enabled && !root.settings.skip.includes(root.path) && root.made.cut

    readonly property url picture: root.still !== "" ? `file://${root.still}` : ""
    readonly property url cutout: root.cut ? `file://${root.folder}/cutout.png` : ""
    readonly property string tint: root.made.tint
    readonly property real pushedIn: 1 + root.settings.push

    onLockedChanged: {
        if (!root.locked)
            return;
        settingsFile.reload();
        sidecarFile.reload();
    }

    FileView {
        id: settingsFile

        path: `${UserLayer.dir("wallpapers")}/depth.toml`
        printErrors: false
    }

    FileView {
        id: sidecarFile

        path: root.path !== "" && !root.shipped ? `${root.folder}/depth.toml` : ""
        printErrors: false
    }
}
