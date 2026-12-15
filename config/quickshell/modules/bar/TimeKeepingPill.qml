import QtQuick
import KubaOS.Components as K
import Quickshell
import qs.services
import "../timekeeping/keeping.js" as Keeping

// The time-keeping pill: the first thing running or set for today in full (a timer's ring and the
// time left, the stopwatch's minutes and seconds, an alarm's time, the pinned countdown's name
// and days in `cold`), the others by their symbols, in the order timer, stopwatch, alarm,
// countdown. While one rings it alone sits in a `primary` capsule counting the time since, the
// rest flat beside it. Gone with nothing pinned, running or set for today. A click opens the
// sheet under it, or closes it; closing it answers a ring as Stop does.
QuietItem {
    id: root

    readonly property real now: Time.now.getTime()
    readonly property var parts: Keeping.pillParts(Time.things, root.now, Time.ringing)
    // Whether it shows a count by the second, which only then makes the clock tick each second.
    readonly property bool counts: root.shows && Keeping.counts(Time.things, root.now, Time.ringing)
    readonly property string who: `pill ${root}`

    symbol: "timer"
    label: "Timers and alarms"
    called: "the timers and alarms"
    wanted: root.parts.length > 0
    opens: true
    tooltip: "Timers and alarms"
    onClicked: Panels.toggle("timekeeping")
    onCountsChanged: Time.watch(root.who, root.counts)
    Component.onCompleted: Time.watch(root.who, root.counts)
    Component.onDestruction: Time.watch(root.who, false)

    Repeater {
        model: ScriptModel {
            values: root.parts
            objectProp: "key"
        }

        delegate: Loader {
            id: part

            required property var modelData

            sourceComponent: part.modelData.ringing ? ringing : part.modelData.full ? full : symbolOnly
            onLoaded: part.item.modelData = Qt.binding(() => part.modelData)
        }
    }

    Component {
        id: symbolOnly

        K.Icon {
            property var modelData

            name: Keeping.symbolOf(modelData?.thing ?? {})
            size: K.Tokens.icon.s16
            color: modelData?.thing.kind === "countdown" ? K.Tokens.color.cold : K.Tokens.color.on_surface
        }
    }

    Component {
        id: ringing

        K.PillCapsule {
            property var modelData

            pill: root

            K.Icon {
                name: Keeping.symbolOf(modelData?.thing ?? {})
                size: K.Tokens.icon.s16
                color: K.Tokens.color.on_primary
            }

            K.Figure {
                text: modelData ? Keeping.pillWords(modelData, root.now, Time.ringing, Time.formats) : ""
                style: K.Tokens.type.button_small
                color: K.Tokens.color.on_primary
            }
        }
    }

    Component {
        id: full

        K.Row {
            id: pair

            property var modelData
            readonly property var thing: pair.modelData?.thing ?? ({})
            readonly property bool countdown: pair.thing.kind === "countdown"

            gap: K.Tokens.space.s4
            align: "centre"

            K.Ring {
                visible: pair.thing.kind === "timer"
                size: "pill"
                share: pair.thing.kind === "timer" ? Keeping.timerLeft(pair.thing, root.now) / Math.max(1, pair.thing.total) : 0
                total: pair.thing.kind === "timer" ? pair.thing.total : 0
            }

            K.Icon {
                visible: pair.thing.kind === "stopwatch" || pair.thing.kind === "alarm"
                name: Keeping.symbolOf(pair.thing)
                size: K.Tokens.icon.s16
                color: K.Tokens.color.on_surface
            }

            K.Text {
                visible: pair.countdown
                text: pair.countdown ? pair.thing.name : ""
                style: K.Tokens.type.button_small
                color: K.Tokens.color.cold
                room: K.Tokens.size.bar_label
                maximumLines: 1
            }

            K.Figure {
                text: pair.modelData ? Keeping.pillWords(pair.modelData, root.now, Time.ringing, Time.formats) : ""
                style: K.Tokens.type.button_small
                color: pair.countdown ? K.Tokens.color.cold : K.Tokens.color.on_surface
            }
        }
    }
}
