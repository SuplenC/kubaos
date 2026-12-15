pragma Singleton
import QtQuick
import "stand-in.js" as StandIn

// Stand-in for the clock engine: a frozen evening, Tuesday 27 October 2026 21:47:32, a holiday on
// 1 November, the extra clocks, and the timers, alarms, stopwatch and countdowns it keeps. A question typed
// into the search gets one answer.
QtObject {
    id: root

    readonly property date now: StandIn.now
    // The extra clocks the shots show: the first four of the mockups' cities, unless a shot takes
    // others.
    property var clocks: root.zones.slice(0, 4)
    readonly property var zones: StandIn.zones
    property var state: ({
            today: {
                date: "2026-10-27",
                dayOfYear: 300,
                week: 44
            },
            settings: {
                holidays: "pl",
                firstWeekday: 1,
                barCountdown: "Vacation"
            },
            country: "Poland",
            countries: [
                {
                    code: "pl",
                    name: "Poland"
                },
                {
                    code: "jp",
                    name: "Japan"
                },
                {
                    code: "de",
                    name: "Germany"
                }
            ],
            here: {
                // design-allow(size): Warsaw's UTC offset in seconds, not a length.
                offset: 3600
            },
            clocks: root.clocks,
            countdowns: [
                {
                    name: "Vacation",
                    at: "19 Dec",
                    end: new Date(2026, 11, 19).getTime()
                },
                {
                    name: "Release",
                    at: "3 Nov",
                    end: new Date(2026, 10, 3).getTime()
                }
            ]
        })
    readonly property bool ready: true
    readonly property var settings: state.settings
    readonly property string problem: ""
    readonly property bool available: true
    readonly property string sound: ""
    readonly property bool twelveHourByLocale: false
    readonly property bool dayFirstByLocale: true
    readonly property bool twelveHour: false
    readonly property bool dayFirst: true
    readonly property string clockFormat: "HH:mm"
    readonly property string timeFormat: "HH:mm"
    readonly property string shortDateFormat: "ddd d MMM"
    readonly property string dateFormat: "dddd, d MMMM"
    readonly property string fullDateFormat: "dddd, d MMMM yyyy"
    readonly property string dayTitleFormat: "dddd d MMMM"
    // What `kubaos-clock` keeps, as `keeping` lists it: a running timer, a paused one, an alarm
    // tomorrow on weekdays, one that is off, the stopped stopwatch and its laps, the countdowns,
    // Vacation pinned. A shot changes `things` and `ringing`.
    readonly property real at: now.getTime()
    property var things: [
        {
            key: "timer:1",
            kind: "timer",
            name: "Pasta",
            total: 25 * 60000,
            state: "running",
            ends: root.at + 12 * 60000 + 8000
        },
        {
            key: "timer:2",
            kind: "timer",
            name: "Tea",
            total: 4 * 60000,
            state: "paused",
            left: 2 * 60000 + 30000
        },
        {
            key: "alarm:3",
            kind: "alarm",
            name: "",
            at: 7 * 60 + 30,
            days: [1, 2, 3, 4, 5],
            repeat: "Weekdays",
            day: "",
            on: true,
            next: new Date(2026, 9, 28, 7, 30).getTime(),
            snoozed: null,
            missed: null
        },
        {
            key: "alarm:4",
            kind: "alarm",
            name: "Gym",
            at: 18 * 60,
            days: [],
            repeat: "",
            day: "2026-10-30",
            on: false,
            next: null,
            snoozed: null,
            missed: null
        },
        {
            key: "countdown:Vacation",
            kind: "countdown",
            name: "Vacation",
            end: new Date(2026, 11, 19).getTime(),
            date: "2026-12-19",
            timed: false,
            pinned: true
        },
        {
            key: "countdown:Release",
            kind: "countdown",
            name: "Release",
            end: new Date(2026, 10, 3).getTime(),
            date: "2026-11-03",
            timed: false,
            pinned: false
        },
        {
            key: "stopwatch",
            kind: "stopwatch",
            running: false,
            from: null,
            elapsed: 4 * 60000 + 12360,
            laps: [61200, 58940, 63410, 60020, 68790]
        }
    ]
    property var ringing: null
    readonly property var keeping: ({
            things: root.things,
            ringing: root.ringing,
            next: null,
            snooze: 10,
            problem: ""
        })
    readonly property var formats: ({
            time: "H:mm",
            date: root.shortDateFormat
        })
    property string view: "clock"
    property string whose: "home"
    property string pendingSearch: ""

    signal showRequested

    function pad(n: int): string {
        return String(n).padStart(2, "0");
    }

    function holiday(date: string): string {
        return StandIn.holidays[date] ?? "";
    }

    function day(date: string): var {
        return StandIn.day(date);
    }

    function month(year: int, month: int): var {
        return StandIn.month(year, month);
    }

    function openOn(view: string, whose: string): void {
        root.view = view;
        root.whose = whose;
        Panels.open("clock");
    }

    function press(view: string): void {
        if (Panels.current === "clock" && root.view === view && (view === "clock" || root.whose === "home"))
            Panels.close();
        else
            root.openOn(view, "home");
    }

    function search(text: string): void {
        root.pendingSearch = text;
        root.openOn("clock", "home");
        root.showRequested();
    }

    function notify(title: string, body: string): void {
    }

    function request(op: string, fields: var, done: var): void {
        if (op === "month")
            done({
                month: root.month(fields.year, fields.month)
            });
        else if (op === "day")
            done({
                day: root.day(fields.date)
            });
        else if (op === "query")
            done({
                answer: fields.text === "" ? null : {
                    title: "53 days",
                    detail: "From today to Saturday 19 December 2026",
                    iso: "P53D",
                    date: ""
                }
            });
        else
            done({});
    }

    function refresh(): void {
    }

    function change(op: string, fields: var, done: var): void {
        done?.("");
    }

    function copy(text: string): void {
    }

    function fields(format: string): string {
        return format;
    }

    function localeTwelveHour(format: string): bool {
        return false;
    }

    function localeDayFirst(format: string): bool {
        return true;
    }

    function watch(who: string, on: bool): void {
    }

    // What the type box reads: a timer for anything with a number in it, else nothing.
    function read(text: string, done: var): void {
        const tryWords = "Try “10 min”, “7:30 weekdays”, “vacation 30 jan” or “stopwatch”";
        done?.(/\d/.test(text) ? {
            kind: "timer",
            words: "Timer, 10 min. Rings at 21:57"
        } : null, tryWords);
    }

    function make(text: string, kind: string, done: var): void {
        done?.("");
    }

    function keep(what: string, key: string, value: string): void {
    }

    function stop(): void {
    }

    function tick(): void {
    }

    function status(): var {
        return ({});
    }
}
