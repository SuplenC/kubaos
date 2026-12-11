import QtQuick
import KubaOS.Components as K

// A `Table`'s header or one of its rows, a cell per column: 12 apart, each its column's share of
// the width, split in whole device pixels as a `Split`'s is. They are part of their row, so the
// geometry check is told of no boxes but their words.
Item {
    id: root

    // `[{ title, weight, numeric }]`, the table's.
    property var columns: []
    // A cell's words each.
    property list<string> words
    property bool header: false
    property color main: Tokens.color.on_surface
    property color muted: Tokens.color.on_surface_variant

    readonly property var spans: split.spans(root.width)

    implicitHeight: root.childrenRect.height

    K.Split {
        id: split

        visible: false
        weights: root.columns.map(column => column.weight)
        gap: Tokens.space.s12
    }

    Repeater {
        model: root.columns.length

        K.TableCell {
            required property int index

            x: root.spans[index]?.x ?? 0
            width: root.spans[index]?.width ?? 0
            text: root.words[index] ?? ""
            numeric: root.columns[index]?.numeric ?? false
            oneLine: !root.header && !numeric
            style: root.header ? Tokens.type.label : numeric ? Tokens.type.mono_large : Tokens.type.body
            color: root.header || numeric ? root.muted : root.main
        }
    }
}
