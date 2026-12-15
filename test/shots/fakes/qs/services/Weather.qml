pragma Singleton
import QtQuick
import "stand-in.js" as StandIn

// Stand-in for the weather: the mockups' (`stand-in.js`), as of the frozen evening `Time` holds.
// Warsaw is home, partly cloudy at 12°, with a strong-wind warning; the eight other cities are the
// mockups', each the clock of the zone of its name.
//
// `shown` is what a shot sets: "reading", "aged" (offline two hours), "no connection" (past a day)
// or "no city".
QtObject {
    id: root

    property string shown: "reading"
    readonly property var held: StandIn.weather(root.shown)
    readonly property var home: root.held.home
    readonly property string reading: root.held.reading
    readonly property real readAt: root.held.readAt
    readonly property string source: root.held.source
    readonly property var cities: root.held.cities
    readonly property bool on: true
    readonly property bool bar: true
    readonly property var units: ({
            temperature: "c",
            wind: "km/h"
        })

    function of(zone: string): var {
        return root.cities.find(city => city.zone === zone) ?? null;
    }
}
