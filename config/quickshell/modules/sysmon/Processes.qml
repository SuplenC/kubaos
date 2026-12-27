import QtQuick
import KubaOS.Components as K
import qs.services
import "panel.js" as Panel

// The busiest processes, by CPU or by memory, in a `Table` on the panel's own surface, as many
// rows as fit in `tallest` and never fewer than five. The heading and the column heads show at
// once; while the list is counted each row is a placeholder, which fades out as the processes come,
// so nothing moves as the list arrives. A row picked, by a click or Enter, opens its details under
// it, with End (it may save and quit) and Kill (it stops at once), each asking first; a process
// shown that isn't in the list (one a Command menu Item asked for) is the first row, with its
// details.
K.Stack {
    id: root

    // The tallest the processes may grow to fill the panel, the heading included. Not `room`,
    // which is the width a layout is offered.
    property real tallest: 0
    // The sample the panel shows.
    property var sample: null
    // Whether the placeholders fade out as the processes come (`Line`, `fades`).
    property bool fades: true
    property string order: "cpu"
    // The process shown, from the engine's `process` reply, or null.
    property var details: null
    // "term" or "kill" while its confirmation shows, else "".
    property string confirming: ""
    property string error: ""

    // Whether the processes are counted: the panel's samples are detailed, and only those scan them.
    readonly property bool counted: root.sample?.detail === true
    readonly property var list: root.counted ? (root.sample?.top?.[root.order] ?? []) : []
    readonly property int least: 5
    // The most rows there are: as many as a detailed sample lists (`TOP_DETAILED` in
    // `crates/kubaos-sysmon/src/sampler.rs`).
    readonly property int most: 40
    readonly property int slots: Panel.slots(root.tallest - table.y - table.headHeight, K.Tokens.size.row_compact, root.least, root.most)
    // Whether the process shown is among the rows; one that isn't is put first.
    readonly property bool listed: root.details !== null && root.list.slice(0, root.slots).some(process => process.pid === root.details.pid)
    // The rows, none until the list is counted: a process shown before then waits for it.
    readonly property var shown: root.counted ? (root.details !== null && !root.listed ? [root.details] : []).concat(root.list.slice(0, root.slots)) : []
    // Where the shown process is in the rows, or -1.
    readonly property int pickedAt: root.details ? root.shown.findIndex(process => process.pid === root.details.pid) : -1
    // The numbers' columns are wide enough for "1023 MB" and "100.0%" in `mono_large` in a
    // panel's width; the name takes the rest.
    readonly property var columns: [
        {
            title: "Name",
            weight: 2
        },
        {
            title: "CPU",
            weight: 1,
            numeric: true
        },
        {
            title: "Memory",
            weight: 1,
            numeric: true
        }
    ]

    fill: true
    gap: K.Tokens.space.s8

    // Shows process `pid`; one that has exited says so.
    function show(pid: int): void {
        confirming = "";
        error = "";
        Sysmon.request("process", {
            pid: pid
        }, reply => {
            root.details = reply.process ?? null;
            root.error = reply.error ?? "";
        });
    }

    function clear(): void {
        details = null;
        confirming = "";
        error = "";
    }

    function stop(): void {
        const how = confirming;
        const pid = details.pid;
        confirming = "";
        Sysmon.stop(pid, how, error => {
            root.error = error;
            if (error === "")
                root.details = null;
        });
    }

    function toggle(pid: int): void {
        root.details?.pid === pid ? root.clear() : root.show(pid);
    }

    K.Row {
        fill: true
        gap: K.Tokens.space.s8
        align: "centre"

        K.Icon {
            name: "list_alt"
            size: K.Tokens.type.body_strong.icon
            color: K.Tokens.color.primary
        }

        K.Text {
            text: "Processes"
            style: K.Tokens.type.body_strong
        }

        K.Fill {
        }

        // The order is picked with the pointer only: it is no stop for Tab.
        K.Tabs {
            hugs: true
            labels: ["CPU", "Memory"]
            currentIndex: root.order === "cpu" ? 0 : 1
            activeFocusOnTab: false
            onPicked: index => root.order = index === 0 ? "cpu" : "memory"
        }
    }

    // The table, with the placeholders under its heads while the list is counted, or the line that
    // says there are none.
    Item {
        id: rows

        readonly property bool fillWidth: true

        // Lays the table out when the processes lay this out, as a layout would.
        function relayout(): void {
            table.width = rows.width;
            table.relayout();
            for (let index = 0; index < bars.count; index++)
                bars.itemAt(index)?.relayout();
        }

        // As tall as the rows' room whatever the list holds, so the body holds still as the
        // processes are counted and as the list grows or shrinks.
        implicitHeight: root.counted && root.list.length === 0 && root.details === null ? table.height + none.height : Math.max(table.height, table.headHeight + root.slots * K.Tokens.size.row_compact)

        K.Table {
            id: table

            // The column heads' height, the rows under them.
            readonly property real headHeight: K.Tokens.type.label.line + K.Tokens.space.s4 * 2

            columns: root.columns
            rows: root.shown.map(process => ({
                        cells: Panel.cells(process, Sysmon.bytes(process.memory ?? 0)),
                        selected: process.pid === root.details?.pid
                    }))
            details: detailsView
            detailsAt: root.pickedAt
            onActivated: index => root.toggle(root.shown[index].pid)
        }

        // A row's shape while the processes are counted: a bar in each column where its words or
        // its number will be, on the row's line, as a `TableRow` lays its cells out.
        Repeater {
            id: bars

            // All made once and those past the room hidden, so a room that changes as the panel
            // lays out makes and drops none.
            model: root.most

            // HAZARD: keep the bars inside an item. A layout that is itself a Repeater's delegate
            // is called with no context as the processes are counted and it hides.
            Item {
                id: placeholder

                required property int index

                y: table.headHeight + placeholder.index * K.Tokens.size.row_compact
                width: rows.width
                height: bar.height
                visible: placeholder.index < root.slots && opacity > 0
                opacity: root.counted ? 0 : 1

                // Lays the bars out when the processes lay theirs out.
                function relayout(): void {
                    bar.relayout();
                }

                Behavior on opacity {
                    enabled: root.fades

                    NumberAnimation {
                        duration: K.Motion.reduced ? K.Tokens.duration.short : K.Tokens.duration.slow
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: K.Tokens.easing.standard
                    }
                }

                K.Split {
                    id: bar

                    width: placeholder.width
                    leftPadding: K.Tokens.space.s12
                    rightPadding: K.Tokens.space.s12
                    topPadding: K.Tokens.space.s4
                    bottomPadding: K.Tokens.space.s4
                    weights: root.columns.map(column => column.weight)
                    gap: K.Tokens.space.s12

                    Repeater {
                        model: root.columns.length

                        Item {
                            id: cell

                            required property int index
                            readonly property bool numeric: root.columns[cell.index].numeric ?? false
                            readonly property bool fillWidth: true

                            implicitHeight: K.Tokens.type.body.line

                            K.Skeleton {
                                x: cell.numeric ? cell.width - width : 0
                                width: K.Look.snap(cell.width * Panel.share(placeholder.index + cell.index, cell.numeric), bar.dpr)
                                style: cell.numeric ? K.Tokens.type.mono_large : K.Tokens.type.body
                                loading: !root.counted
                            }
                        }
                    }
                }
            }
        }

        K.Text {
            id: none

            y: table.height
            visible: root.counted && root.list.length === 0 && root.details === null
            text: "No processes to show"
            style: K.Tokens.type.small
            color: K.Tokens.color.on_surface_variant
        }
    }

    // The engine's reply when the shown process couldn't be read, with no row to open under.
    K.Text {
        visible: root.error !== "" && root.details === null
        text: root.error
        style: K.Tokens.type.small
        color: K.Tokens.color.error
    }

    Component {
        id: detailsView

        ProcessDetails {
            owner: root
        }
    }
}
