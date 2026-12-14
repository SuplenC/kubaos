import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services

// The bar's clock: `K.ClockPill` with the time, whose time the bar puts on the screen's exact
// centre. The pointer on it says the whole date, and the countdown the clock settings pin. Either
// of its halves opens the clock popup under it, or closes it.
K.ClockPill {
    id: root

    readonly property var kanjis: ["日", "月", "火", "水", "木", "金", "土"]
    readonly property var countdown: Time.barCountdown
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
    twelve: Time.twelveHour
    periods: Time.twelveHour ? [Qt.locale().amText, Qt.locale().pmText] : []
    onActivated: Panels.toggle("clock")

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }
}
