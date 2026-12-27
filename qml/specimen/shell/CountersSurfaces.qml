pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../sections/samples.js" as Samples
import "counters.js" as Data

// The "Shell only" page's counters, as their mockup page draws them
// (`design/mockups/src/pages/shell/counters.ts`): the list at rest, a row lit, at its stop, with a
// long and a translated name, + pressed, one counter and twelve scrolled; then a counter's
// history by each change, by day, by week with the busiest first, by month, and with none.
K.Section {
    id: root

    readonly property string longName: "Times I reached for the phone before getting out of bed this week"
    readonly property var named: name => [Object.assign({}, Data.COUNTERS[0], {
                name: name
            })].concat(Data.COUNTERS.slice(1))
    // Each sample's settings.
    readonly property var samples: [{}, {
            current: 0
        }, {
            counters: Data.COUNTERS.map(each => each.cap !== undefined ? Object.assign({}, each, {
                    value: each.cap
                }) : each)
        }, {
            counters: root.named(root.longName)
        }, {
            counters: root.named(Samples.translated(root.longName))
        }, {
            current: 0,
            pressed: 0
        }, {
            counters: [Data.COUNTERS[3]]
        }, {
            counters: Data.MANY,
            down: 0.5
        }, {
            history: Data.COUNTERS[0]
        }, {
            history: Data.COUNTERS[0],
            group: "day"
        }, {
            history: Data.COUNTERS[2],
            group: "week",
            sort: "most"
        }, {
            history: Data.COUNTERS[2],
            group: "month"
        }, {
            history: Data.COUNTERS[3]
        }]

    title: "Counters"
    description: "The counters' sheet: at rest, a row lit, at its stop, a long and a translated name, + pressed, one counter and twelve scrolled. Then a counter's history: each change, by day, by week with the busiest first, by month, and a counter never changed."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: root.samples

            CountersCard {
                required property var modelData

                counters: modelData.counters ?? Data.COUNTERS
                current: modelData.current ?? -1
                pressed: modelData.pressed ?? -1
                down: modelData.down ?? 0
                history: modelData.history ?? null
                group: modelData.group ?? "change"
                sort: modelData.sort ?? "newest"
            }
        }
    }
}
