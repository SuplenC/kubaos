import QtQuick
import KubaOS.Components as K

// A corner of a desktop, a shell card open on it under its bar item, at rest: how the "Shell
// only" page draws a panel as the mockups' pages draw it on their screens.
K.Desk {
    id: corner

    readonly property real dpr: corner.Window.window ? corner.Window.window.devicePixelRatio : 1

    // How far the item that opened the card ends from the desktop's end, and its width: each
    // panel's where its pill stands among the bar's in the mockup.
    property real itemEnd: K.Tokens.size.gap
    property real itemWidth: K.Tokens.size.control_lg
    property alias panel: sheet.content
    // The content mid-swap: how much of it shows, and how far it is slid, a share of the way.
    property alias presence: sheet.presence
    property real shift: 0
    property alias contentWidth: sheet.contentWidth
    property alias contentHeight: sheet.contentHeight
    readonly property alias tallest: sheet.room

    implicitWidth: K.Tokens.size.panel + K.Tokens.space.s64 + K.Tokens.space.s8
    implicitHeight: K.Tokens.size.app_min_height

    Rectangle {
        parent: corner.glass
        z: -1
        anchors.fill: parent
        color: K.Tokens.color.surface_container_highest
    }

    bar: K.Glass {
        width: corner.width
        height: K.Tokens.size.bar
        radius: 0
        flush: true

        Item {
            id: item

            x: corner.width - corner.itemEnd - width
            y: K.Look.centre(parent.height - height, corner.dpr)
            width: corner.itemWidth
            height: K.Tokens.size.bar_row
        }
    }

    K.Sheet {
        id: sheet

        desk: corner
        under: item
        // Shown open, without the motion that opens it.
        shown: true
        progress: 1
        takesFocus: false
        animateSize: false
        shift: corner.shift * sheet.travel
    }
}
