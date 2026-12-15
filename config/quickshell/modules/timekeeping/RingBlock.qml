import QtQuick
import KubaOS.Components as K
import "keeping.js" as Keeping

// What rings, in its block: its symbol on an accent tile, its name and when it rang (an alarm,
// how it repeats), the time since in `hero_number`, then its actions, Stop last and filled. An
// alarm snoozes; a timer takes a minute or five more, or restarts. On the lock (`locked`) a
// timer has Stop alone. The sheet holds it over its type box; the lock may hold it under its
// clock.
Item {
    id: root

    // What rings, as `services/Time.qml` lists it, and since when (`ringing.since`).
    required property var thing
    required property real since
    required property real now
    required property var formats
    // The snooze's length in minutes.
    property int snooze: 10
    property bool locked: false

    readonly property var head: Keeping.ringHead(root.thing, root.since, root.now, root.formats)

    signal stopped
    signal snoozed
    // `ms` more on the timer.
    signal added(real ms)
    signal restarted

    // `space.s8` in from the sheet's edges, as the rows' words are.
    readonly property int inset: K.Tokens.space.s8
    readonly property bool fillWidth: true

    implicitHeight: block.implicitHeight + root.inset * 2

    K.Stack {
        id: block

        x: root.inset
        y: root.inset
        width: root.width - root.inset * 2
        gap: K.Tokens.space.s12

    K.Row {
        fill: true
        gap: K.Tokens.space.s12
        align: "centre"

        K.IconTile {
            icon: Keeping.symbolOf(root.thing)
            size: "Md"
            accent: true
        }

        K.Stack {
            fill: true
            gap: K.Tokens.space.s4

            K.Text {
                text: root.head.title
                style: K.Tokens.type.body_strong
                maximumLines: 1
            }

            K.Text {
                text: root.head.subtitle
                style: K.Tokens.type.small
                color: K.Tokens.color.on_surface_variant
                maximumLines: 1
            }
        }
    }

    K.Figure {
        text: Keeping.sinceWords(root.now - root.since)
        style: K.Tokens.type.hero_number
        color: K.Tokens.color.primary
    }

    K.Row {
        fill: true
        gap: K.Tokens.space.s8
        align: "centre"

        K.Button {
            visible: root.thing.kind === "alarm"
            text: `Snooze ${root.snooze} min`
            kind: "Tonal"
            size: "Sm"
            onActivated: root.snoozed()
        }

        K.Button {
            visible: root.thing.kind === "timer" && !root.locked
            text: "+1 min"
            kind: "Tonal"
            size: "Sm"
            onActivated: root.added(60000)
        }

        K.Button {
            visible: root.thing.kind === "timer" && !root.locked
            text: "+5 min"
            kind: "Tonal"
            size: "Sm"
            onActivated: root.added(300000)
        }

        K.Button {
            visible: root.thing.kind === "timer" && !root.locked
            text: "Restart"
            icon: "restart_alt"
            kind: "Tonal"
            size: "Sm"
            onActivated: root.restarted()
        }

        K.Fill {}

        K.Button {
            text: "Stop"
            icon: "stop"
            kind: "Filled"
            size: "Sm"
            onActivated: root.stopped()
        }
    }
    }
}
