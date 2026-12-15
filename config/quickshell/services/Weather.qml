pragma Singleton

import QtQuick
import Quickshell

// Home's weather and the other cities', as the clock card and the bar's clock read it: plain data
// in plain units, which they put into words and format in the user's locale. The shape is the
// shell's contract (`docs/CONTRACTS.md`, "The weather"). Nothing reads a forecast into it yet, so it
// answers that there is no home city, and every city's clock shows without its weather.
Singleton {
    id: root

    // Home's city, as `cities` holds each, or null with none set.
    readonly property var home: null
    // How fresh the last reading is: "current", "aged" (offline a while) or "lost" (offline past a
    // day, the reading too old to show).
    readonly property string reading: "current"
    // When the forecast was last read, in milliseconds since the epoch; 0 before the first.
    readonly property real readAt: 0
    // Where the forecast comes from, its name as it writes it.
    readonly property string source: ""
    // The other cities with a forecast.
    readonly property var cities: []

    // The city of the time zone `zone`, by its IANA name, or null where none has a forecast.
    function of(zone: string): var {
        return root.cities.find(city => city.zone === zone) ?? null;
    }
}
