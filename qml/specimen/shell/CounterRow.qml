import QtQuick
import KubaOS.Components as K
import "counters.js" as Data

// A counter's row as the mockups draw it, as the shell's `CounterRow.qml` does: its name and its
// rule's line, then its value, − and +, which turns into a reset at its stop.
Item {
    id: row

    required property var modelData
    required property int index
    // The value box's widest value, every figure a 0.
    property string widest: "0"
    // The keyboard on it, and its + pressed, its hint shown.
    property bool lit: false
    property bool pressed: false

    readonly property string rule: Data.ruleLine(row.modelData)
    readonly property bool atStop: row.modelData.cap !== undefined && row.modelData.value >= row.modelData.cap

    width: parent ? parent.width : 0
    implicitHeight: K.Tokens.size.row_two_line

    K.ListRow {
        id: line

        width: row.width
        height: row.height
        title: row.modelData.name
        subtitle: row.rule
        subtitleIcon: row.rule !== "" ? "repeat" : ""
        tall: true
        selected: row.lit

        K.RollingNumber {
            value: row.modelData.value
            widest: row.widest
            color: line.main
        }

        K.Row {
            gap: K.Tokens.space.s8
            align: "centre"

            K.IconButton {
                icon: "remove"
                label: "−1"
                kind: "Tonal"
                size: "Sm"
                enabled: row.modelData.value > 0
            }

            K.IconButton {
                icon: row.atStop ? "restart_alt" : "add"
                label: row.atStop ? `Reached ${row.modelData.cap}: reset to 0` : "+1"
                kind: "Filled"
                size: "Sm"
                preview: row.pressed ? "pressed" : ""
                focused: row.pressed
            }
        }
    }
}
