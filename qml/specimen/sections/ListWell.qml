pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// A list well as wide as a panel's body, holding `rows`: each a row's properties by name, or
// `{ label }`, `{ note }` or `{ drawer }` for what stands between rows, or `{ drop: true }` for the
// line a dragged row lands at, before the row after it.
Item {
    id: root

    property var rows: []
    property bool focused: false
    property bool flush: false
    property real signs: K.Look.signs

    function relayout(): void {
        well.relayout();
    }

    implicitWidth: K.Tokens.size.panel - K.Tokens.space.s16 * 2
    implicitHeight: well.implicitHeight

    K.List {
        id: well

        width: root.width
        focused: root.focused
        flush: root.flush
        signs: root.signs

        K.ListDropLine {
            visible: root.rows[0]?.drop === true
            row: entries.count > 0 ? entries.itemAt(0) : null
        }

        Repeater {
            id: entries

            model: root.rows.filter(row => row.drop !== true)

            Loader {
                id: entry

                required property var modelData
                readonly property bool fillWidth: true

                function relayout(): void {
                    if (typeof entry.item?.relayout === "function")
                        entry.item.relayout();
                }

                sourceComponent: "label" in entry.modelData ? label : "note" in entry.modelData ? note : "drawer" in entry.modelData ? drawer : row

                Component {
                    id: row

                    SampleRow {
                        sample: entry.modelData
                    }
                }

                Component {
                    id: label

                    K.ListLabel {
                        text: entry.modelData.label
                        afterRows: entry.modelData.after ?? false
                    }
                }

                Component {
                    id: note

                    K.ListNote {
                        text: entry.modelData.note
                        failed: entry.modelData.failed ?? false
                    }
                }

                Component {
                    id: drawer

                    K.ListDisclosure {
                        text: entry.modelData.drawer
                        open: entry.modelData.open
                    }
                }
            }
        }
    }
}
