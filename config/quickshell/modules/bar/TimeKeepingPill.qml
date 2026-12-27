import QtQuick
import KubaOS.Components as K
import Quickshell
import qs.services
import qs.modules.timekeeping as Timekeeping
import "../timekeeping/keeping.js" as Keeping

// The time-keeping pill: the first thing running or set for today in full (a timer's ring and the
// time left, the stopwatch's minutes and seconds, an alarm's time, the pinned countdown's name
// and days in `cold`), the others by their symbols, in the order timer, stopwatch, alarm,
// countdown. While one rings it alone sits in a `primary` capsule counting the time since, the
// rest flat beside it. Gone with nothing pinned, running or set for today. A click opens the
// sheet under it, or closes it; closing it answers a ring as Stop does. Each part is a
// `PillPart`.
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

        delegate: Timekeeping.PillPart {
            required property var modelData

            part: modelData
            now: root.now
            ringing: Time.ringing
            formats: Time.formats
            pill: root
        }
    }
}
