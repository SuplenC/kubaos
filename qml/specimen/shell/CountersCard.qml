pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "counters.js" as Data

// The counters' sheet as the mockups draw it (`design/mockups/src/pages/shell/counters-parts.ts`),
// with their counters: the list, a row per counter flush on the sheet and New counter under a
// divider, or a counter's history in its place. The shell's own
// (`config/quickshell/modules/counters/CountersSheet.qml`, `CounterRow.qml` and `HistoryPage.qml`)
// is laid out the same way.
Corner {
    id: card

    // The counters listed, each `{ name, value, rule, cap }`.
    property var counters: Data.COUNTERS
    // The row the keyboard is on, and the row whose + is pressed, its hint shown.
    property int current: -1
    property int pressed: -1
    // How far down the list is scrolled, a share of the way.
    property real down: 0
    // The counter whose history shows in the list's place, or null, grouped and sorted so.
    property var history: null
    property string group: "change"
    property string sort: "newest"

    readonly property int mostRows: 8
    readonly property bool scrolls: card.counters.length > card.mostRows
    readonly property string widest: Data.widest(card.counters)
    readonly property var lines: card.history ? Data.historyLines(card.history.log, card.group, card.sort) : []
    readonly property bool linesScroll: card.lines.length > card.mostRows
    readonly property var groups: ["change", "day", "week", "month"]
    readonly property var sorts: ["newest", "oldest", "most"]

    contentWidth: K.Tokens.size.panel
    contentHeight: (card.history ? historyPage.implicitHeight : listPage.implicitHeight) + K.Tokens.space.s8 * 2
    implicitHeight: card.contentHeight + K.Tokens.size.bar + K.Tokens.space.s64

    panel: [
        K.Stack {
            id: listPage

            x: K.Tokens.space.s8
            y: K.Tokens.space.s8
            width: K.Tokens.size.panel - K.Tokens.space.s8 * 2
            visible: !card.history
            fill: true
            gap: K.Tokens.space.s8

            K.List {
                visible: !card.scrolls
                flush: true

                Item {
                    id: plainRoom

                    readonly property bool fillWidth: true

                    implicitHeight: Math.max(0, card.counters.length * (K.Tokens.size.row_two_line + K.Tokens.space.s4) - K.Tokens.space.s4)

                    K.ListRows {
                        id: rows

                        parent: card.scrolls ? scrolling.content : plainRoom
                        anchors.fill: parent
                        interactive: false
                        // Every row made, as the mockup draws every one.
                        cacheBuffer: 100000
                        currentIndex: card.current
                        highlightShown: card.current >= 0
                        model: card.counters
                        contentY: card.down * Math.max(0, rows.contentHeight - rows.height) + rows.originY
                        delegate: Row {}
                    }
                }
            }

            K.ScrollingList {
                id: scrolling

                visible: card.scrolls
                flush: true
                implicitHeight: card.mostRows * K.Tokens.size.row_two_line + (card.mostRows - 1) * K.Tokens.space.s4 + K.Tokens.space.s12 * 2
            }

            K.Stack {
                fill: true
                gap: K.Tokens.space.s8

                K.Divider {}

                K.List {
                    flush: true

                    K.ListRow {
                        title: "New counter"
                        icon: "add"
                    }
                }
            }
        },
        K.Stack {
            id: historyPage

            x: K.Tokens.space.s8
            y: K.Tokens.space.s8
            width: K.Tokens.size.panel - K.Tokens.space.s8 * 2
            visible: card.history !== null
            fill: true
            gap: K.Tokens.space.s8

            K.Row {
                fill: true
                fixedHeight: K.Tokens.size.control_md
                leftPadding: K.Tokens.space.s4
                rightPadding: K.Tokens.space.s4
                gap: K.Tokens.space.s8
                align: "centre"

                K.IconButton {
                    icon: "arrow_back"
                    label: "Back"
                    kind: "Text"
                    size: "Sm"
                }

                K.Text {
                    readonly property bool fillWidth: true

                    text: card.history?.name ?? ""
                    style: K.Tokens.type.body_strong
                    maximumLines: 1
                }

                K.Text {
                    readonly property int count: card.history?.log.length ?? 0

                    text: count === 1 ? "1 change" : `${count} changes`
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                }
            }

            K.Stack {
                fill: true
                gap: K.Tokens.space.s8

                K.Tabs {
                    labels: ["All", "Day", "Week", "Month"]
                    currentIndex: card.groups.indexOf(card.group)
                }

                K.Tabs {
                    labels: ["Newest", "Oldest", card.group === "change" ? "Highest" : "Most added"]
                    currentIndex: card.sorts.indexOf(card.sort)
                }
            }

            K.EmptyState {
                visible: card.lines.length === 0
                icon: "history"
                title: "No changes yet"
                body: "Every +1, −1, set and reset shows here, with its time."
            }

            K.List {
                visible: card.lines.length > 0 && !card.linesScroll

                Item {
                    id: linesRoom

                    readonly property bool fillWidth: true

                    implicitHeight: Math.max(0, card.lines.length * (K.Tokens.size.row + K.Tokens.space.s4) - K.Tokens.space.s4)

                    K.ListRows {
                        parent: card.linesScroll ? linesScrolling.content : linesRoom
                        anchors.fill: parent
                        topMargin: card.linesScroll ? linesScrolling.inset : 0
                        bottomMargin: card.linesScroll ? linesScrolling.inset : 0
                        interactive: false
                        cacheBuffer: 100000
                        model: card.lines
                        delegate: Line {}
                    }
                }
            }

            K.ScrollingList {
                id: linesScrolling

                visible: card.lines.length > 0 && card.linesScroll
                implicitHeight: card.mostRows * (K.Tokens.size.row + K.Tokens.space.s4) - K.Tokens.space.s4 + inset * 2
            }
        }
    ]

    // A counter's row, as `CounterRow.qml` draws it.
    component Row: Item {
        id: row

        required property var modelData
        required property int index

        readonly property string rule: Data.ruleLine(row.modelData)
        readonly property bool atStop: row.modelData.cap !== undefined && row.modelData.value >= row.modelData.cap

        width: ListView.view.width
        implicitHeight: K.Tokens.size.row_two_line

        K.ListRow {
            id: line

            width: row.width
            height: row.height
            title: row.modelData.name
            subtitle: row.rule
            subtitleIcon: row.rule !== "" ? "repeat" : ""
            tall: true
            selected: row.index === card.current

            K.RollingNumber {
                value: row.modelData.value
                widest: card.widest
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
                    preview: row.index === card.pressed ? "pressed" : ""
                    focused: row.index === card.pressed
                }
            }
        }
    }

    // A row of a counter's history, as `HistoryPage.qml` draws it.
    component Line: K.ListRow {
        id: line

        required property var modelData

        width: ListView.view.width
        title: line.modelData.title

        K.Text {
            text: line.modelData.what
            style: K.Tokens.type.body
            color: line.muted
        }

        K.RollingNumber {
            visible: line.modelData.sign === ""
            value: line.modelData.value
            widest: line.modelData.widest
            color: line.main
        }

        K.Row {
            visible: line.modelData.sign !== ""
            align: "centre"

            K.Text {
                text: line.modelData.sign
                style: K.Tokens.type.mono_large
                color: line.main
            }

            K.RollingNumber {
                value: line.modelData.value
                widest: line.modelData.widest
                color: line.main
            }
        }
    }
}
