import QtQuick
import KubaOS.Components as K
import "keeping.js" as Keeping

// What the time-keeping sheet holds, from what it is given and with nothing of the services', so
// the specimen draws the shell's own: while one rings its block (`RingBlock.qml`) over a divider;
// the type box, a Field whose Note says what Enter makes (`note`), quick chips under it while it
// is empty; then the list, flush on the sheet: the stopwatch and its laps, then Today, Later and
// Paused (`ThingRow.qml`), or the empty state. Past seven rows the list scrolls. What a press or a
// key asks for goes out as a signal; the sheet does it.
//
// Keys on the list: ↑ ↓ (j k) move round the rows; Space or Enter turns an alarm on or off; F2
// renames; Menu or Shift+F10 opens the row's menu under it.
Item {
    id: root

    // The things, as `services/Time.qml` lists them, and what rings: `{ key, since }` or null.
    property var things: []
    property var ringing: null
    property real now: 0
    // The stopwatch's time by the frame, while it runs and shows.
    property real frameNow: root.now
    property bool frames: false
    // Whether the time moves, a running timer's ring gliding down; held, it stays at its share.
    property bool live: true
    property var formats: ({
            time: "H:mm",
            date: "ddd d MMM"
        })
    // The snooze's length in minutes.
    property int snooze: 10
    // What the Note says: what Enter makes, or the words to try; and whether Enter found nothing.
    property string note: ""
    property bool invalid: false
    // A key has been used since the sheet opened: the list's row lights only then.
    property bool keyed: false
    // The thing whose menu is open, whose row stays lit.
    property var menuFor: null
    property alias box: field
    property alias list: rowsView

    readonly property var rows: Keeping.rows(root.things, root.now)
    // The rows by key, which each delegate reads its own from, so one never reads another's
    // between a change and the model catching up.
    readonly property var rowsByKey: new Map(root.rows.map(entry => [entry.key, entry]))
    readonly property int thingCount: root.rows.filter(entry => entry.kind === "thing").length
    // More rows than show: the list scrolls.
    readonly property bool many: root.thingCount > Keeping.MOST_ROWS
    readonly property var rung: root.ringing ? root.things.find(thing => thing.key === root.ringing.key) ?? null : null
    readonly property bool fillWidth: true

    // Enter in the box.
    signal typed(string text)
    // A quick chip: a timer of `words`.
    signal quick(string words)
    // `what` done to the thing `key` (`kubaos-clock keep`).
    signal kept(string what, string key, string value)
    signal stopped
    // `thing`'s menu at `at`, in the window's content coordinates; its new name under `anchor`.
    signal menuAsked(var thing, point at)
    signal renameAsked(var thing, Item anchor)

    // The row of the list's entry at `index`, or null for a label, the laps or one not made.
    function rowAt(index: int): Item {
        const item = rowsView.itemAtIndex(index)?.item ?? null;
        return item && item.thing !== undefined && item.nameAnchor !== undefined ? item : null;
    }

    function rowFor(thing: var): Item {
        return root.rowAt(root.rows.findIndex(entry => entry.kind === "thing" && entry.key === thing.key));
    }

    implicitHeight: body.implicitHeight
    // The rows kept by key, so a thing that changes keeps its row: a model of keys, each row
    // reading its entry from `rows`.
    onRowsChanged: K.Keyed.apply(rowKeys, root.rows.map(entry => ({
                key: entry.key
            })))
    Component.onCompleted: K.Keyed.apply(rowKeys, root.rows.map(entry => ({
                key: entry.key
            })))

    K.Stack {
        id: body

        width: root.width
        fill: true
        gap: K.Tokens.space.s12

        RingBlock {
            visible: root.rung !== null
            thing: root.rung ?? ({
                    kind: "timer",
                    name: ""
                })
            since: root.ringing?.since ?? 0
            now: root.now
            formats: root.formats
            snooze: root.snooze
            onStopped: root.stopped()
            onSnoozed: root.kept("snooze", root.ringing.key, "")
            onAdded: ms => root.kept("add", root.ringing.key, String(ms))
            onRestarted: root.kept("restart", root.ringing.key, "")
        }

        K.Divider {
            visible: root.rung !== null
        }

        K.Stack {
            fill: true
            gap: K.Tokens.space.s8

            K.Field {
                id: field

                placeholder: "10 min, 7:30 weekdays, vacation 30 jan"
                icon: "add"
                status: root.invalid ? "Invalid" : "Normal"
                onAccepted: root.typed(field.text)
                onKeyPressed: event => root.keyed = true
            }

            K.Note {
                text: root.note
                invalid: root.invalid
            }

            K.Row {
                visible: field.text.trim() === ""
                gap: K.Tokens.space.s8
                align: "centre"

                Repeater {
                    model: ["5 min", "10 min", "25 min", "1 h"]

                    K.Chip {
                        required property string modelData

                        text: modelData
                        pressable: true
                        onActivated: root.quick(modelData)
                    }
                }
            }
        }

        // Up to seven rows, as tall as they are.
        K.List {
            visible: root.thingCount > 0 && !root.many
            flush: true
            focused: rowsView.activeFocus && root.keyed

            // The rows' room: a layout lays out no view of its own, so the view fills this.
            Item {
                id: fewRoom

                readonly property bool fillWidth: true

                implicitHeight: rowsView.contentHeight
            }
        }

        // Past seven, seven rows' room, where they scroll.
        K.ScrollingList {
            visible: root.many
            flush: true
            implicitHeight: Keeping.MOST_ROWS * K.Tokens.size.row_two_line + (Keeping.MOST_ROWS - 1) * rowsView.spacing + K.Tokens.space.s12 * 2
            focused: rowsView.activeFocus && root.keyed

            // Where the view goes, which must be the well's own child.
            Item {
                id: manyRoom
            }
        }

        K.EmptyState {
            visible: root.thingCount === 0
            icon: "timer"
            title: "Nothing running or set"
            body: "Type “10 min”, “7:30 weekdays”, “vacation 30 jan” or “stopwatch”."
        }
    }

    K.ListRows {
        id: rowsView

        parent: root.many ? manyRoom.parent : fewRoom
        anchors.fill: parent
        highlightShown: rowsView.activeFocus && root.keyed
        model: ListModel {
            id: rowKeys
        }
        selectable: index => root.rows[index]?.kind === "thing"
        onActiveFocusChanged: if (activeFocus && !selectable(currentIndex))
            jump(currentIndex)
        onActivated: index => root.rowAt(index)?.activate()

        Keys.onPressed: event => {
            root.keyed = true;
            const row = root.rowAt(rowsView.currentIndex);
            if (!row || event.modifiers & (Qt.ControlModifier | Qt.AltModifier))
                return;
            const shift = event.modifiers & Qt.ShiftModifier;
            if (event.key === Qt.Key_Space && row.kind === "alarm")
                row.activate();
            else if (event.key === Qt.Key_F2 && row.kind !== "stopwatch")
                root.renameAsked(row.thing, row.nameAnchor);
            else if ((event.key === Qt.Key_Menu || (event.key === Qt.Key_F10 && shift)) && row.kind !== "stopwatch")
                root.menuAsked(row.thing, row.mapToItem(null, row.width / 2, row.height));
            else
                return;
            event.accepted = true;
        }

        delegate: Loader {
            id: entry

            required property int index
            required property string key
            readonly property var modelData: root.rowsByKey.get(entry.key) ?? ({
                    kind: "label",
                    text: "",
                    afterRows: false
                })

            width: ListView.view.width
            sourceComponent: entry.modelData.kind === "label" ? label : entry.modelData.kind === "laps" ? laps : thingRow

            Component {
                id: label

                K.ListLabel {
                    text: entry.modelData.text
                    afterRows: entry.modelData.afterRows
                }
            }

            Component {
                id: laps

                LapsBlock {
                    laps: entry.modelData.thing.laps
                }
            }

            Component {
                id: thingRow

                ThingRow {
                    id: row

                    function activate(): void {
                        if (row.kind === "alarm")
                            root.kept(row.thing.on ? "off" : "on", row.thing.key, "");
                    }

                    thing: entry.modelData.thing
                    now: row.kind === "stopwatch" && root.frames ? root.frameNow : root.now
                    formats: root.formats
                    live: root.live
                    lit: entry.ListView.isCurrentItem && (entry.ListView.view.highlightShown || root.menuFor?.key === row.thing.key)
                    onPicked: {
                        rowsView.currentIndex = entry.index;
                        rowsView.forceActiveFocus();
                    }
                    onAsked: what => root.kept(what, row.thing.key, "")
                    onMenuAsked: at => {
                        rowsView.currentIndex = entry.index;
                        root.menuAsked(row.thing, at);
                    }
                }
            }
        }
    }
}
