import QtQuick
import KubaOS.Components as K
import "keeping.js" as Keeping

// One part of the time-keeping pill (`keeping.js`'s `pillParts`): a thing by its symbol (a
// countdown's in `cold`); in full, a timer's ring and the time left, the stopwatch's or an alarm's
// symbol and its time, a countdown's name and days in `cold`; or the ringing one in a `primary`
// capsule with the time since. From what it is given, so the specimen draws the shell's own.
Loader {
    id: root

    required property var part
    required property real now
    required property var ringing
    required property var formats
    // The pill it stands in, whose press its capsule shows.
    required property K.Pill pill
    // Whether the time moves, a running timer's ring gliding down; held, it stays at its share.
    property bool live: true

    readonly property var thing: root.part.thing
    readonly property string words: Keeping.pillWords(root.part, root.now, root.ringing, root.formats)

    sourceComponent: root.part.ringing ? ringingPart : root.part.full ? fullPart : symbolPart

    Component {
        id: symbolPart

        K.Icon {
            name: Keeping.symbolOf(root.thing)
            size: K.Tokens.icon.s16
            color: root.thing.kind === "countdown" ? K.Tokens.color.cold : K.Tokens.color.on_surface
        }
    }

    Component {
        id: ringingPart

        K.PillCapsule {
            pill: root.pill

            K.Icon {
                name: Keeping.symbolOf(root.thing)
                size: K.Tokens.icon.s16
                color: K.Tokens.color.on_primary
            }

            K.Figure {
                text: root.words
                style: K.Tokens.type.button_small
                color: K.Tokens.color.on_primary
            }
        }
    }

    Component {
        id: fullPart

        K.Row {
            readonly property bool countdown: root.thing.kind === "countdown"

            gap: K.Tokens.space.s4
            align: "centre"

            K.Ring {
                visible: root.thing.kind === "timer"
                size: "pill"
                share: root.thing.kind === "timer" ? Keeping.timerLeft(root.thing, root.now) / Math.max(1, root.thing.total) : 0
                total: root.live && root.thing.kind === "timer" ? root.thing.total : 0
            }

            K.Icon {
                visible: root.thing.kind === "stopwatch" || root.thing.kind === "alarm"
                name: Keeping.symbolOf(root.thing)
                size: K.Tokens.icon.s16
                color: K.Tokens.color.on_surface
            }

            K.Text {
                visible: parent.countdown
                text: parent.countdown ? root.thing.name : ""
                style: K.Tokens.type.button_small
                color: K.Tokens.color.cold
                room: K.Tokens.size.bar_label
                maximumLines: 1
            }

            K.Figure {
                visible: !parent.countdown
                text: root.words
                style: K.Tokens.type.button_small
                color: K.Tokens.color.on_surface
            }

            K.Text {
                visible: parent.countdown
                text: parent.countdown ? root.words : ""
                style: K.Tokens.type.button_small
                color: K.Tokens.color.cold
            }
        }
    }
}
