pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "keeping.js" as Keeping

// The laps under the stopwatch's row, newest first, each `size.row_compact` tall, the fastest and
// the slowest marked. They start under the row's title and end under its value's end. Past four
// they are a flush `ScrollingList` four laps tall, whose thumb shows there are more.
Item {
    id: root

    required property var laps

    readonly property var lines: Keeping.lapLines(root.laps)
    readonly property bool scrolls: root.lines.length > Keeping.LAPS_SHOWN
    readonly property real start: K.Tokens.space.s16 + K.Tokens.size.control_md + K.Tokens.space.s12
    readonly property real end: K.Tokens.space.s16

    width: ListView.view ? ListView.view.width : 0
    implicitHeight: Math.min(root.lines.length, Keeping.LAPS_SHOWN) * K.Tokens.size.row_compact

    Column {
        visible: !root.scrolls
        width: root.width

        Repeater {
            model: root.scrolls ? [] : root.lines

            Lap {}
        }
    }

    K.ScrollingList {
        visible: root.scrolls
        anchors.fill: parent
        flush: true

        Flickable {
            anchors.fill: parent
            boundsBehavior: Flickable.StopAtBounds
            contentHeight: column.height

            Column {
                id: column

                width: parent.width

                Repeater {
                    model: root.scrolls ? root.lines : []

                    Lap {}
                }
            }
        }
    }

    component Lap: Item {
        id: lap

        required property var modelData

        width: parent.width
        height: K.Tokens.size.row_compact

        K.Row {
            x: root.start
            width: lap.width - root.start - root.end
            fixedHeight: K.Tokens.size.row_compact
            gap: K.Tokens.space.s12
            align: "centre"

            K.Text {
                text: lap.modelData.label
                style: K.Tokens.type.small
                color: K.Tokens.color.on_surface_variant
            }

            K.Fill {}

            K.Text {
                visible: lap.modelData.mark !== ""
                text: lap.modelData.mark
                style: K.Tokens.type.small
                color: K.Tokens.color.on_surface_variant
            }

            K.Figure {
                text: lap.modelData.time
                style: K.Tokens.type.mono_large
                color: K.Tokens.color.on_surface
            }
        }
    }
}
