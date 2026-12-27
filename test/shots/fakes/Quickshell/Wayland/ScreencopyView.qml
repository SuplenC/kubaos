import QtQuick
import KubaOS.Components as K

// Stand-in for Quickshell's ScreencopyView: no compositor copies a frame into it. Its capture
// source is a stand-in window (`qs/services/Stills.qml`'s), drawn as the mockup draws a window of
// the lock's still, its name and a line; one the stand-in holds back (`late`) never lands.
Item {
    id: root

    property var captureSource: null
    property bool live: false
    property bool paintCursor: false
    property size constraintSize
    readonly property bool hasContent: root.captureSource !== null && root.captureSource.late !== true
    readonly property size sourceSize: Qt.size(root.width, root.height)

    signal stopped

    function captureFrame(): void {
    }

    Column {
        x: K.Tokens.space.s16
        y: K.Tokens.space.s16
        visible: root.hasContent
        spacing: K.Tokens.space.s8

        K.Text {
            text: root.captureSource?.title ?? ""
            style: K.Tokens.type.body_strong
        }

        K.Text {
            text: root.captureSource?.line ?? ""
            style: K.Tokens.type.small
            color: K.Tokens.color.on_surface_variant
        }
    }
}
