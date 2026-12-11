pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// The "Shell only" page's day strips: the DayStrip page's samples
// (`design/mockups/src/pages/molecules/day-strip.ts`), with its words.
K.Section {
    id: root

    // Warsaw's week, and New York's, for other weathers' symbols.
    readonly property var warsaw: [
        {
            name: "Today",
            symbol: "partly_cloudy_day",
            high: "14°",
            low: "7°"
        },
        {
            name: "Wed",
            symbol: "rainy",
            high: "12°",
            low: "5°"
        },
        {
            name: "Thu",
            symbol: "weather_hail",
            high: "12°",
            low: "5°"
        },
        {
            name: "Fri",
            symbol: "cloud",
            high: "13°",
            low: "6°"
        },
        {
            name: "Sat",
            symbol: "light_mode",
            high: "15°",
            low: "8°"
        },
        {
            name: "Sun",
            symbol: "fair_day",
            high: "16°",
            low: "9°"
        },
        {
            name: "Mon",
            symbol: "partly_cloudy_day",
            high: "16°",
            low: "9°"
        }
    ]
    readonly property var newYork: [
        {
            name: "Today",
            symbol: "rainy",
            high: "12°",
            low: "4°"
        },
        {
            name: "Wed",
            symbol: "weather_snowy",
            high: "11°",
            low: "3°"
        },
        {
            name: "Thu",
            symbol: "fair_day",
            high: "14°",
            low: "6°"
        },
        {
            name: "Fri",
            symbol: "cloud",
            high: "10°",
            low: "2°"
        },
        {
            name: "Sat",
            symbol: "thunderstorm",
            high: "12°",
            low: "4°"
        },
        {
            name: "Sun",
            symbol: "partly_cloudy_day",
            high: "13°",
            low: "5°"
        },
        {
            name: "Mon",
            symbol: "light_mode",
            high: "11°",
            low: "3°"
        }
    ]

    title: "DayStrip"
    description: "A row of days to pick one of, each its name, symbol, high and low: resting, hovered, pressed, lit, lit with the signs off, another day picked; another week, and three days."

    component Week: Item {
        property alias days: strip.days
        property alias currentIndex: strip.currentIndex
        property alias focused: strip.focused
        property alias preview: strip.preview
        property alias signs: strip.signs

        function relayout(): void {
            strip.relayout();
        }

        implicitWidth: K.Tokens.size.column
        implicitHeight: strip.implicitHeight

        K.DayStrip {
            id: strip

            width: parent.width
            height: implicitHeight
            days: root.warsaw
            previewIndex: 2
            onPicked: index => currentIndex = index
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Week {
        }

        Week {
            preview: "hovered"
        }

        Week {
            preview: "pressed"
        }

        Week {
            focused: true
        }

        Week {
            focused: true
            signs: 0
        }

        Week {
            currentIndex: 3
        }

        Week {
            days: root.newYork
        }

        Week {
            days: root.warsaw.slice(0, 3)
        }
    }
}
