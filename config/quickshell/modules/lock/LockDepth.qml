import QtQuick
import Quickshell
import Quickshell.Io
import qs.services
import qs.settings
import "depth.js" as Depth

// The wallpaper the lock draws and its depth (docs/CONTRACTS.md, "Wallpaper depth"): the
// wallpaper's still, a video's poster; its cut-out, plate and tint, which a shipped wallpaper
// carries beside it and the wallpaper-depth Suite makes for a picture of your own; and the
// settings, read as the session locks. Nothing here holds the lock up: until a file reads, or when
// it doesn't, the lock draws the picture flat.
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
    readonly property string folder: Depth.folderOf(root.path, root.shipped, `${Quickshell.env("XDG_CACHE_HOME") || `${Quickshell.env("HOME")}/.cache`}/kubaos/wallpapers/${Qt.md5(root.path)}`)
    readonly property var layers: Depth.layers(root.path, root.shipped, root.folder, root.settings, root.made)

    readonly property url picture: root.still !== "" ? `file://${root.still}` : ""
    readonly property url cutout: root.layers.cutout !== "" ? `file://${root.layers.cutout}` : ""
    readonly property url plate: root.layers.plate !== "" ? `file://${root.layers.plate}` : ""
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

        path: root.folder !== "" ? `${root.folder}/depth.toml` : ""
        printErrors: false
    }
}
