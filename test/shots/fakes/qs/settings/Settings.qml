pragma Singleton
import QtQuick

// Stand-in for Settings: the defaults, with the pinned wallpaper sets (`@WALLPAPERS@`, filled in
// when a tree is staged; a test, where nothing fills it in, names a folder of its own).
QtObject {
    readonly property string home: "/home/kuba"
    property string wallpaperSets: "@WALLPAPERS@"
    readonly property string wallpaperAnimate: "ac"
    readonly property int screenOffAfter: 600
    property string menuMotion: "full"
    readonly property bool neonFlicker: true
    readonly property bool u2f: true
    readonly property bool fingerprint: false
    readonly property bool polkitAgent: true
    readonly property int notificationTimeout: 6000
    property bool alwaysShowBell: false
    property string barLayout: "bar"
    property string workspaceMarks: "dotdash"
    property bool workspaceOnlyCurrent: false
    property var user: ({})

    function readUser(text: string): void {
    }
}
