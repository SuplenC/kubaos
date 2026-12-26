import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import "words.js" as Words

// The clock's card, under the bar's clock: `ClockCard` from the clock engine (`Time`) and the
// weather (`Weather`). Either half of the bar's clock opens it on its view, the time's on the clock
// and the weather's on home's weather; a weather card inside turns it to that city's, and Back
// turns it home again (`Time.view`, `Time.whose`). The bar's light lies under the half whose view
// is open, and travels with it.
//
// `qs ipc call clock search <text>` opens it with the day the words land on picked, as the Command
// menu's "Show in Calendar" does.
K.Sheet {
    id: root

    property int viewYear: 0
    property int viewMonth: 0
    property string selected: ""
    // The month and the picked day as `kubaos-clock` answers them.
    property var month: null
    property var day: null
    // The weather view's day, from today.
    property int weatherDay: 0

    readonly property var clocks: Time.state.clocks ?? []
    readonly property var how: ({
            now: Time.now,
            here: Time.state.here?.offset ?? 0,
            twelve: Time.twelveHour,
            timeFormat: Time.timeFormat,
            dateFormat: Time.fullDateFormat,
            dayFormat: Time.dayTitleFormat,
            units: Weather.units
        })
    // The city whose weather the weather view shows, as `Weather` holds it, or null.
    readonly property var city: Time.whose === "home" ? Weather.home : Weather.of(Time.whose)
    readonly property int whose: Time.whose === "home" ? -1 : root.clocks.findIndex(clock => clock.name === Time.whose)

    middle: true
    animateSize: false
    contentWidth: card.implicitWidth
    contentHeight: card.implicitHeight

    onOpened: {
        root.weatherDay = 0;
        root.goToday();
        root.apply();
        card.calendar.forceActiveFocus();
    }

    // What `qs ipc call clock search` asked for: the day it lands on, picked.
    function apply(): void {
        const query = Time.pendingSearch;
        Time.pendingSearch = "";
        if (query === "")
            return;
        Time.request("query", {
            text: query
        }, reply => {
            if (reply.answer?.date)
                root.land(reply.answer.date);
        });
    }

    function goToday(): void {
        const today = Time.state.today?.date;
        if (today)
            root.land(today);
    }

    function showMonth(year: int, month: int, direction: int): void {
        root.viewYear = year;
        root.viewMonth = month;
        Time.request("month", {
            year: year,
            month: month
        }, reply => {
            if (reply.month && reply.month.year === root.viewYear && reply.month.month === root.viewMonth) {
                card.calendar.direction = direction;
                root.month = reply.month;
            }
        });
    }

    function move(months: int): void {
        const index = root.viewYear * 12 + root.viewMonth - 1 + months;
        root.showMonth(Math.floor(index / 12), index % 12 + 1, Math.sign(months));
    }

    function select(date: string): void {
        root.selected = date;
        Time.request("day", {
            date: date
        }, reply => {
            if (reply.day && date === root.selected)
                root.day = reply.day;
        });
    }

    // A date picked or searched for: its month, and the day picked in it.
    function land(date: string): void {
        const [y, m] = date.split("-").map(Number);
        if (y !== root.viewYear || m !== root.viewMonth)
            root.showMonth(y, m, Math.sign((y - root.viewYear) * 12 + m - root.viewMonth));
        root.select(date);
    }

    Connections {
        target: Time

        function onShowRequested(): void {
            if (root.shown)
                root.apply();
        }

        // A setting changed (holidays, first weekday) or the day turned.
        function onStateChanged(): void {
            if (!root.shown || root.viewYear === 0)
                return;
            root.showMonth(root.viewYear, root.viewMonth, 0);
            if (root.selected !== "")
                root.select(root.selected);
        }
    }

    // A city's official warnings are read while the card shows its weather, and only then.
    Binding {
        target: Weather
        property: "watching"
        value: root.shown && card.view === "weather" ? Time.whose : ""
    }

    ClockCard {
        id: card

        width: root.contentWidth
        view: Time.view === "weather" && root.city ? "weather" : "clock"
        whose: root.whose
        turns: root.shown && root.active
        clock: Words.clockView(root.clocks, Weather, root.month, root.day, Time.state.today?.date ?? "", root.how)
        weather: root.city ? Words.weatherView(root.city, Math.min(root.weatherDay, root.city.days.length - 1), Weather, root.how) : null
        onOpened: whose => {
            root.weatherDay = 0;
            Time.whose = whose < 0 ? "home" : root.clocks[whose].name;
            Time.view = "weather";
        }
        onBack: Time.view = "clock"
        onPickedDate: date => root.land(date)
        onMoved: months => root.move(months)
        onPickedMonth: picked => root.showMonth(root.viewYear, picked, Math.sign(picked - root.viewMonth))
        onPickedDay: index => root.weatherDay = index
        onOpenedSource: site => {
            Panels.close();
            Quickshell.execDetached(["xdg-open", site]);
        }
    }
}
