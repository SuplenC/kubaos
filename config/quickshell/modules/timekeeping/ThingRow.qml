import QtQuick
import KubaOS.Components as K
import "keeping.js" as Keeping

// A thing's row on its tile, two lines tall, its value in `mono_large` and its buttons at its end.
// A timer: its Ring in the tile's place, when it rings, the time left, pause, resume or restart,
// and remove. An alarm: its time the title, its repeat under it, a Switch, the whole row its
// control. A countdown: its name, its date (a pin while it is in the bar), what is left in `cold`;
// passed, dimmed whole. The stopwatch: its time, lap and pause; stopped, reset and resume. A
// right click opens its menu (not the stopwatch's); the sheet does what each asks.
Item {
    id: root

    required property var thing
    required property real now
    required property var formats
    // The keyboard is on it, or its menu is open.
    property bool lit: false
    // Whether the time moves, a running timer's ring gliding down; held, it stays at its share.
    property bool live: true

    readonly property string kind: root.thing.kind
    readonly property bool passed: root.kind === "countdown" && root.thing.end <= root.now
    // What Space or Enter does to it, as its main button or its Switch does: turns an alarm on or off,
    // pauses, resumes or restarts a timer, starts or pauses the stopwatch; "" for a countdown.
    readonly property string main: root.kind === "alarm" ? (root.thing.on ? "off" : "on") : root.kind === "timer" ? (root.thing.state === "running" ? "pause" : root.thing.state === "ended" ? "restart" : "resume") : root.kind === "stopwatch" ? "toggle" : ""
    // What the rename prompt floats under.
    readonly property Item nameAnchor: row.titleItem

    signal picked
    // `what` done to it: pause, resume, restart, remove, on, off, lap, reset, toggle.
    signal asked(string what)
    // At `at`, in the window's content coordinates.
    signal menuAsked(point at)

    width: ListView.view ? ListView.view.width : 0
    implicitHeight: K.Tokens.size.row_two_line

    component ThingListRow: K.ListRow {
        opacity: root.passed ? K.Tokens.opacity.disabled_content : 1
        title: Keeping.titleOf(root.thing, root.now, root.formats)
        subtitle: Keeping.subtitleOf(root.thing, root.now, root.formats)
        subtitleIcon: root.kind === "alarm" && root.thing.repeat !== "" ? "repeat" : root.kind === "countdown" && root.thing.pinned ? "push_pin" : ""
        icon: Keeping.symbolOf(root.thing)
        tile: true
        lead: root.kind === "timer" ? ring : null
        toggles: root.kind === "alarm"
        on: root.kind === "alarm" && root.thing.on
        selected: root.lit
        onActivated: {
            root.picked();
            if (root.kind === "alarm")
                root.asked(root.main);
        }
    }

    // An alarm's row ends in its Switch alone; the others' in their value and buttons.
    Loader {
        id: row

        readonly property Item titleItem: row.item?.titleItem ?? null

        anchors.fill: parent
        sourceComponent: root.kind === "alarm" ? alarmRow : valueRow
    }

    Component {
        id: alarmRow

        ThingListRow {}
    }

    Component {
        id: valueRow

        ThingListRow {
            K.Figure {
                text: Keeping.valueOf(root.thing, root.now)
                style: K.Tokens.type.mono_large
                color: root.kind === "countdown" && !root.passed ? K.Tokens.color.cold : root.kind === "countdown" || root.thing.state === "ended" ? K.Tokens.color.on_surface_variant : K.Tokens.color.on_surface
            }

            K.Row {
                visible: root.kind !== "countdown"
                gap: K.Tokens.space.s8
                align: "centre"

                K.IconButton {
                    visible: root.kind === "stopwatch" && root.thing.running
                    icon: "flag"
                    label: "Lap"
                    kind: "Tonal"
                    size: "Sm"
                    enabled: root.kind === "stopwatch" && root.thing.laps.length < Keeping.MOST_LAPS
                    activeFocusOnTab: false
                    onActivated: root.asked("lap")
                }

                K.IconButton {
                    visible: root.kind === "stopwatch" && !root.thing.running
                    icon: "restart_alt"
                    label: "Reset"
                    kind: "Tonal"
                    size: "Sm"
                    activeFocusOnTab: false
                    onActivated: root.asked("reset")
                }

                K.IconButton {
                    readonly property bool running: root.kind === "timer" ? root.thing.state === "running" : root.thing.running === true
                    readonly property bool ended: root.kind === "timer" && root.thing.state === "ended"

                    icon: running ? "pause" : ended ? "restart_alt" : "play_arrow"
                    label: running ? "Pause" : ended ? "Restart" : "Resume"
                    kind: running ? "Tonal" : "Filled"
                    size: "Sm"
                    activeFocusOnTab: false
                    onActivated: root.asked(root.main)
                }

                K.IconButton {
                    visible: root.kind === "timer"
                    icon: "close"
                    label: "Remove"
                    kind: "Text"
                    size: "Sm"
                    activeFocusOnTab: false
                    onActivated: root.asked("remove")
                }
            }
        }
    }

    Component {
        id: ring

        K.Ring {
            size: "lead"
            share: Keeping.timerLeft(root.thing, root.now) / Math.max(1, root.thing.total)
            phase: root.thing.state
            total: root.live ? root.thing.total : 0
        }
    }

    // A handler, not a MouseArea over the row: a MouseArea always sets a cursor of its own.
    TapHandler {
        enabled: root.kind !== "stopwatch"
        acceptedButtons: Qt.RightButton
        onTapped: (point, button) => root.menuAsked(root.mapToItem(null, point.position.x, point.position.y))
    }
}
