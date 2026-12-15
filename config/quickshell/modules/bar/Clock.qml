import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import "../clock/words.js" as Words

// The bar's clock: `K.ClockPill` with the time and home's weather now, whose time the bar puts on
// the screen's exact centre. The pointer on it says the whole date, and the countdown the clock
// settings pin. The time's half opens the clock's card under it on the clock, the weather's on
// home's weather; pressed again, the card closes.
K.ClockPill {
    id: root

    readonly property var kanjis: ["日", "月", "火", "水", "木", "金", "土"]
    readonly property var countdown: Time.barCountdown
    readonly property var home: Weather.home
    readonly property bool counting: root.countdown !== null && root.countdown.end > clock.date.getTime()
    // "Vacation in 12 d 4 h": to the minute, as the clock beside it.
    readonly property string remaining: {
        if (!root.counting)
            return "";
        const left = Time.left(root.countdown.end - clock.date.getTime());
        return `${root.countdown.name} in ${/^\d+ s$/.test(left) ? "under a minute" : left.replace(/ \d+ s$/, "")}`;
    }
    // What the pointer is on here, which the bar's edge light lies under, or null.
    readonly property Item pointed: root.timeHalf.hovered || root.timeHalf.down ? root.timeHalf : root.weatherHalf.hovered || root.weatherHalf.down ? root.weatherHalf : null

    kanji: root.kanjis[clock.date.getDay()]
    date: Qt.formatDateTime(clock.date, Time.shortDateFormat)
    // The date less its month.
    day: Qt.formatDateTime(clock.date, "ddd d")
    time: Qt.formatDateTime(clock.date, Time.timeFormat)
    whole: [Qt.formatDateTime(clock.date, Time.fullDateFormat), root.remaining].filter(Boolean).join("  ·  ")
    weatherSymbol: root.home ? Words.symbol(root.home.weather, clock.date.getHours() + clock.date.getMinutes() / 60) : ""
    temperature: root.home ? Words.degrees(root.home.temperature) : ""
    twelve: Time.twelveHour
    periods: Time.twelveHour ? [Qt.locale().amText, Qt.locale().pmText] : []
    onActivated: view => Time.press(view)

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }
}
