import QtQuick
import KubaOS.Components as K
import "keeping.js" as Keeping

// The laps under the stopwatch's row, newest first, each `size.row_compact` tall, the fastest and
// the slowest marked. They start under the row's title and end under its value's end; past four
// the rest scroll.
Item {
    id: root

    required property var laps

    readonly property var lines: Keeping.lapLines(root.laps)
    readonly property real start: K.Tokens.space.s16 + K.Tokens.size.control_md + K.Tokens.space.s12
    readonly property real end: K.Tokens.space.s16

    width: ListView.view ? ListView.view.width : 0
    implicitHeight: Math.min(root.lines.length, Keeping.LAPS_SHOWN) * K.Tokens.size.row_compact

    Flickable {
        anchors.fill: parent
        clip: root.lines.length > Keeping.LAPS_SHOWN
        interactive: root.lines.length > Keeping.LAPS_SHOWN
        boundsBehavior: Flickable.StopAtBounds
        contentHeight: column.height

        Column {
            id: column

            width: parent.width

            Repeater {
                model: root.lines

                K.Row {
                    required property var modelData

                    x: root.start
                    width: column.width - root.start - root.end
                    fixedHeight: K.Tokens.size.row_compact
                    gap: K.Tokens.space.s12
                    align: "centre"

                    K.Text {
                        text: modelData.label
                        style: K.Tokens.type.small
                        color: K.Tokens.color.on_surface_variant
                    }

                    K.Fill {}

                    K.Text {
                        visible: modelData.mark !== ""
                        text: modelData.mark
                        style: K.Tokens.type.small
                        color: K.Tokens.color.on_surface_variant
                    }

                    K.Figure {
                        text: modelData.time
                        style: K.Tokens.type.mono_large
                        color: K.Tokens.color.on_surface
                    }
                }
            }
        }
    }
}
