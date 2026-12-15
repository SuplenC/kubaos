import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import "keeping.js" as Keeping

// The timers' and alarms' sheet, under their pill as Counters' is under theirs. On top, while one
// rings, its block (`RingBlock.qml`) over a divider; then the type box, a Field that reads what is
// typed (`pasta 10 min`, `7:30 weekdays`, `vacation 30 jan`, `stopwatch`) through `kubaos-clock`,
// its Note saying what Enter makes, quick chips under it while it is empty; then the list, flush
// on the sheet: the stopwatch and its laps, then Today, Later and Paused (`ThingRow.qml`), or the
// empty state. Past seven rows the list scrolls.
//
// It opens under the pill, the keyboard in the box; or by itself when one rings, leaving the
// keyboard with the window in use until the sheet is pressed (`Panels.quiet`). Closing it, by
// Esc, the pill or a press outside, answers a ring as Stop does.
//
// Keys on the list: ↑ ↓ (j k) move round the rows; Space or Enter turns an alarm on or off; F2
// renames; Menu or Shift+F10 opens the row's menu under it (`ThingMenu.qml`).
K.Sheet {
    id: root

    readonly property int padding: K.Tokens.space.s8
    readonly property real now: Time.now.getTime()
    // The stopwatch's hundredths, by the frame, only while it runs here.
    property real frameNow: root.now
    readonly property var rows: Keeping.rows(Time.things, root.now)
    readonly property int thingCount: root.rows.filter(entry => entry.kind === "thing").length
    // More rows than show: the list scrolls.
    readonly property bool many: root.thingCount > Keeping.MOST_ROWS
    readonly property var ringing: Time.ringing
    readonly property var rung: root.ringing ? Time.things.find(thing => thing.key === root.ringing.key) ?? null : null
    readonly property bool watchRuns: Time.things.some(thing => thing.kind === "stopwatch" && thing.running)
    // Whether anything here counts by the second, which makes the clock tick each second.
    readonly property bool counts: root.shown && (root.rung !== null || Time.things.some(thing => (thing.kind === "timer" && thing.state === "running") || (thing.kind === "stopwatch" && thing.running)))
    readonly property string who: `sheet ${root}`
    // What the box read: `{ kind, words }`, or null; and the words to try.
    property var reading: null
    property string tryWords: ""
    property bool invalid: false
    // A key has been used in the sheet since it opened: the list's row lights only then.
    property bool keyed: false
    // The thing the prompt renames.
    property var renaming: null

    function readTyped(): void {
        const typed = box.text;
        Time.read(typed, (reading, tryWords) => {
            if (box.text !== typed)
                return;
            root.reading = reading;
            root.tryWords = tryWords;
            if (reading)
                root.invalid = false;
        });
    }

    // Enter in the box: makes what it read, or says why it can't.
    function makeTyped(): void {
        if (box.text.trim() === "")
            return;
        if (!root.reading) {
            root.invalid = true;
            return;
        }
        Time.make(box.text, "", error => {
            if (error !== "") {
                root.invalid = true;
                return;
            }
            box.text = "";
        });
    }

    function ask(thing: var, anchor: Item): void {
        root.renaming = thing;
        prompt.text = Keeping.nameOf(thing);
        prompt.check = typed => Keeping.checkName(thing, typed);
        prompt.show(anchor, "start");
    }

    function rowAt(index: int): Item {
        return list.itemAtIndex(index)?.item ?? null;
    }

    contentWidth: K.Tokens.size.panel
    contentHeight: body.implicitHeight + root.padding * 2
    takesFocus: !Panels.quiet
    onCountsChanged: Time.watch(root.who, root.counts)
    Component.onDestruction: Time.watch(root.who, false)
    onOpened: {
        root.keyed = false;
        root.readTyped();
        if (!Panels.quiet)
            box.forceActiveFocus();
    }
    onShownChanged: {
        if (!root.shown) {
            prompt.hide();
            menu.close();
            box.text = "";
            root.invalid = false;
            Time.stop();
        }
    }

    // A press anywhere on the sheet: one that opened by itself takes the keyboard now.
    MouseArea {
        z: 1
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        onPressed: mouse => {
            Panels.quiet = false;
            mouse.accepted = false;
        }
    }

    FrameAnimation {
        running: root.shown && root.watchRuns
        onTriggered: root.frameNow = Date.now()
    }

    K.Stack {
        id: body

        x: root.padding
        y: root.padding
        width: root.contentWidth - root.padding * 2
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
            formats: Time.formats
            snooze: Time.keeping.snooze ?? 10
            onStopped: Time.stop()
            onSnoozed: Time.keep("snooze", root.ringing.key, "")
            onAdded: ms => Time.keep("add", root.ringing.key, String(ms))
            onRestarted: Time.keep("restart", root.ringing.key, "")
        }

        K.Divider {
            visible: root.rung !== null
        }

        K.Stack {
            fill: true
            gap: K.Tokens.space.s8

            K.Field {
                id: box

                placeholder: "10 min, 7:30 weekdays, vacation 30 jan"
                icon: "add"
                status: root.invalid ? "Invalid" : "Normal"
                onTextChanged: root.readTyped()
                onAccepted: root.makeTyped()
                onKeyPressed: event => root.keyed = true
            }

            K.Note {
                text: root.invalid ? `Can't read that. ${root.tryWords}` : root.reading?.words ?? root.tryWords
                invalid: root.invalid
            }

            K.Row {
                visible: box.text.trim() === ""
                gap: K.Tokens.space.s8
                align: "centre"

                Repeater {
                    model: ["5 min", "10 min", "25 min", "1 h"]

                    K.Chip {
                        required property string modelData

                        text: modelData
                        pressable: true
                        onActivated: Time.make(modelData, "timer", null)
                    }
                }
            }
        }

        // Up to seven rows, as tall as they are.
        K.List {
            visible: root.thingCount > 0 && !root.many
            flush: true
            focused: list.activeFocus && root.keyed

            // The rows' room: a layout lays out no view of its own, so the view fills this.
            Item {
                id: fewRoom

                readonly property bool fillWidth: true

                implicitHeight: list.contentHeight
            }
        }

        // Past seven, seven rows' room, where they scroll.
        K.ScrollingList {
            visible: root.many
            flush: true
            implicitHeight: Keeping.MOST_ROWS * K.Tokens.size.row_two_line + (Keeping.MOST_ROWS - 1) * list.spacing + K.Tokens.space.s12 * 2
            focused: list.activeFocus && root.keyed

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
        id: list

        parent: root.many ? manyRoom.parent : fewRoom
        anchors.fill: parent
        highlightShown: list.activeFocus && root.keyed
        model: ScriptModel {
            values: root.rows
            objectProp: "key"
        }
        selectable: index => root.rows[index]?.kind === "thing"
        onActiveFocusChanged: if (activeFocus && !selectable(currentIndex))
            jump(currentIndex)
        onActivated: index => root.rowAt(index)?.activate()

        Keys.onPressed: event => {
            root.keyed = true;
            const row = root.rowAt(list.currentIndex);
            if (!row || event.modifiers & (Qt.ControlModifier | Qt.AltModifier))
                return;
            const shift = event.modifiers & Qt.ShiftModifier;
            if (event.key === Qt.Key_Space && row.kind === "alarm")
                row.activate();
            else if (event.key === Qt.Key_F2 && row.kind !== "stopwatch")
                root.ask(row.thing, row.nameAnchor);
            else if ((event.key === Qt.Key_Menu || (event.key === Qt.Key_F10 && shift)) && row.kind !== "stopwatch")
                menu.show(row.thing, row.mapToItem(null, row.width / 2, row.height));
            else
                return;
            event.accepted = true;
        }

        delegate: Loader {
            id: entry

            required property var modelData
            required property int index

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
                            Time.keep(row.thing.on ? "off" : "on", row.thing.key, "");
                    }

                    thing: entry.modelData.thing
                    now: row.kind === "stopwatch" && root.watchRuns && root.shown ? root.frameNow : root.now
                    formats: Time.formats
                    lit: entry.ListView.isCurrentItem && (entry.ListView.view.highlightShown || menu.thing?.key === row.thing.key)
                    onPicked: {
                        list.currentIndex = entry.index;
                        list.forceActiveFocus();
                    }
                    onAsked: what => Time.keep(what, row.thing.key, "")
                    onMenuAsked: at => {
                        list.currentIndex = entry.index;
                        menu.show(row.thing, at);
                    }
                }
            }
        }
    }

    ThingMenu {
        id: menu

        onRenameAsked: thing => {
            const index = root.rows.findIndex(entry => entry.key === thing.key);
            const row = root.rowAt(index);
            if (row)
                root.ask(thing, row.nameAnchor);
        }
    }

    // A thing's new name, under its row's name.
    K.Prompt {
        id: prompt

        floating: true
        label: "Rename"
        onSaved: typed => {
            if (root.renaming)
                Time.keep("rename", root.renaming.key, typed.trim());
            root.renaming = null;
            list.forceActiveFocus();
        }
        onCancelled: {
            root.renaming = null;
            list.forceActiveFocus();
        }
    }
}
