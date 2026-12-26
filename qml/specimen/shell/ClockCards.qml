pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../../../config/quickshell/modules/clock" as Clock
import "../../../config/quickshell/modules/clock/words.js" as Words
import "../../../test/shots/fakes/qs/services/stand-in.js" as StandIn

// The "Shell only" page's clock cards: the Clock page's samples (`design/mockups/src/pages/shell/clock.ts`),
// the shell's own `ClockCard` on its sheet under the bar's clock, from the shots' stand-ins, so the
// mockup is held to the card the shell draws.
K.Section {
    id: root

    // A live sky is held this many seconds in, as the WeatherSky section holds its own.
    readonly property real held: 2
    readonly property string today: "2026-10-27"
    readonly property var how: ({
            now: StandIn.now,
            here: StandIn.here,
            twelve: false,
            timeFormat: "HH:mm",
            dateFormat: "dddd, d MMMM yyyy",
            dayFormat: "dddd d MMMM"
        })

    title: "Clock card"
    description: "The bar's clock's card: the clock view with home's weather, the cities, the month and the picked day, today and a holiday; with no city to eight and the longest names; the reading old, offline and with no home city; and the weather view, home's on today and a later day, a city's whose country has no warnings to read, one whose warnings can't be reached and one with a long warning cut to three lines, and the warnings' credit with its disclaimer."

    K.Flow {
        gap: K.Tokens.space.s24

        Sample {}

        Sample {
            view: "weather"
        }

        Sample {
            view: "weather"
            whose: "Africa/Cairo"
        }

        Sample {
            view: "weather"
            whose: "Atlantic/Reykjavik"
        }

        Sample {
            view: "weather"
            whose: "America/Los_Angeles"
        }

        Sample {
            view: "weather"
            tip: true
        }

        Sample {
            view: "weather"
            day: 2
        }

        Sample {
            picked: "2026-11-01"
        }

        Sample {
            order: [5, 4, 0, 1]
        }

        Repeater {
            model: [0, 1, 2, 3, 6, 8]

            delegate: Sample {
                required property int modelData

                count: modelData
            }
        }

        Sample {
            shown: "aged"
        }

        Sample {
            shown: "no connection"
        }

        Sample {
            shown: "no city"
        }

        Sample {
            shown: "no city"
            count: 0
        }
    }

    // The card in one state: what `Weather` holds (`shown`), the cities (the first `count`, or
    // `order`), the view and whose it is, the weather view's day, the day picked in the month, and
    // whether the warnings' credit holds its disclaimer open (`tip`).
    component Sample: Corner {
        id: sample

        property string shown: "reading"
        property int count: 4
        property var order: null
        property string view: "clock"
        property string whose: "home"
        property int day: 0
        property string picked: root.today
        property bool tip: false

        readonly property var weather: Object.assign(StandIn.weather(sample.shown), {
                of: zone => StandIn.weather(sample.shown).cities.find(city => city.zone === zone) ?? null
            })
        readonly property var clocks: sample.order ? sample.order.map(index => StandIn.zones[index]) : StandIn.zones.slice(0, sample.count)
        readonly property var city: sample.whose === "home" ? sample.weather.home : sample.weather.of(sample.whose)
        readonly property var month: StandIn.month(Number(sample.picked.slice(0, 4)), Number(sample.picked.slice(5, 7)))

        implicitWidth: card.implicitWidth + K.Tokens.space.s64 * 2
        implicitHeight: K.Tokens.size.bar + card.implicitHeight + K.Tokens.space.s64
        itemEnd: (sample.width - sample.itemWidth) / 2
        contentWidth: card.implicitWidth
        contentHeight: card.implicitHeight

        panel: Clock.ClockCard {
            id: card

            width: sample.contentWidth
            view: sample.view
            whose: sample.clocks.findIndex(clock => clock.name === sample.whose)
            moment: root.held
            tipShown: sample.tip
            clock: Words.clockView(sample.clocks, sample.weather, sample.month, StandIn.day(sample.picked), root.today, root.how)
            weather: sample.view === "weather" ? Words.weatherView(sample.city, sample.day, sample.weather, root.how) : null
        }
    }
}
