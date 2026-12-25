.pragma library

// The time-keeping page's things (`design/mockups/src/pages/shell/time-keeping-parts.ts`) as
// `kubaos-clock` keeps them, so the "Shell only" page draws the shell's own pill and sheet with
// the mockup's words: its moment, Wednesday 9 December 2026 at 14:32, and what it keeps then.

const DAY = new Date(2026, 11, 9).getTime();

// A second of the mockup's day, `seconds` from its midnight, as a moment.
function at(seconds) {
    return DAY + Math.round(seconds * 1000);
}

const NOW_SECONDS = 14 * 3600 + 32 * 60;
const NOW = at(NOW_SECONDS);

// A lap's length to the hundredth, as the mockup writes it.
function lap(seconds) {
    return Math.round(seconds * 100) * 10;
}

const WATCH = {
    key: "stopwatch",
    kind: "stopwatch",
    running: true,
    from: at(NOW_SECONDS - 252.36),
    elapsed: 0,
    laps: [78.77, 86.02, 81.4].map(lap)
};
const TIMER = {
    key: "timer:2",
    kind: "timer",
    name: "15 min timer",
    total: 900000,
    state: "running",
    ends: at(NOW_SECONDS + 728)
};
const TODAY = {
    key: "alarm:3",
    kind: "alarm",
    name: "",
    at: 16 * 60,
    days: [],
    repeat: "",
    day: "2026-12-09",
    on: true,
    next: at(16 * 3600),
    snoozed: null,
    missed: null
};
const WEEKDAYS = {
    key: "alarm:4",
    kind: "alarm",
    name: "",
    at: 7 * 60 + 30,
    days: [1, 2, 3, 4, 5],
    repeat: "Weekdays",
    day: "",
    on: true,
    next: at(86400 + 7.5 * 3600),
    snoozed: null,
    missed: null
};
const RELEASE = {
    key: "countdown:Release",
    kind: "countdown",
    name: "Release",
    end: at(2 * 86400 + 17 * 3600),
    date: "2026-12-11",
    timed: true,
    pinned: false
};
const VACATION = {
    key: "countdown:Vacation",
    kind: "countdown",
    name: "Vacation",
    end: at(52 * 86400),
    date: "2027-01-30",
    timed: false,
    pinned: true
};
const HOUR = {
    key: "timer:7",
    kind: "timer",
    name: "1 h timer",
    total: 3600000,
    state: "paused",
    left: 2300000
};
const SATURDAYS = {
    key: "alarm:8",
    kind: "alarm",
    name: "",
    at: 6 * 60 + 45,
    days: [6],
    repeat: "Saturdays",
    day: "",
    on: false,
    next: null,
    snoozed: null,
    missed: null
};
const PASTA = {
    key: "timer:9",
    kind: "timer",
    name: "Pasta",
    total: 600000,
    state: "ended",
    rang: at(NOW_SECONDS - 720),
    missed: false
};
const LAUNCH = {
    key: "countdown:Launch party",
    kind: "countdown",
    name: "Launch party",
    end: at(-2 * 86400),
    date: "2026-12-07",
    timed: false,
    pinned: false
};

const THINGS = [WATCH, TIMER, TODAY, WEEKDAYS, RELEASE, VACATION, HOUR, SATURDAYS, PASTA, LAUNCH];

// The 15 min timer rung at 14:44, looked at 12 s on.
const RANG = Object.assign({}, TIMER, {
    state: "ended",
    rang: at(NOW_SECONDS + 728),
    missed: false
});
const RANG_NOW = at(NOW_SECONDS + 740);
// The weekday alarm's ring, at its own 7:30 this morning.
const WAKE_RANG = at(WEEKDAYS.at * 60);
const RINGING_THINGS = THINGS.map(thing => thing.key === RANG.key ? RANG : thing);

// The stopwatch stopped, and with the twenty laps it keeps at most.
const STOPPED = Object.assign({}, WATCH, {
    running: false,
    from: null,
    elapsed: lap(252.36)
});
const LAPS = Object.assign({}, WATCH, {
    laps: Array.from({
        length: 20
    }, (_, index) => lap(70 + index * 37 % 23 + index / 7))
});

// More things than the sheet shows rows: five timers besides.
const MANY = THINGS.concat(["Tea", "Laundry", "Stand up", "Bread", "Call back"].map((name, index) => ({
                key: `timer:${200 + index}`,
                kind: "timer",
                name: name,
                total: 2400000,
                state: "running",
                ends: at(NOW_SECONDS + 300 * (index + 3))
            })));

const LONG_NAME = "The sourdough's second rise before it goes in the oven";

// What the box's Note says `kubaos-clock` read from each of the mockup's words at its moment, as
// the clock's own tests hold it to.
const TRY = "Try “10 min”, “7:30 weekdays”, “vacation 30 jan” or “stopwatch”";
const SAID = {
    "": TRY,
    "pasta 10 min": "Timer “Pasta”, 10 min. Rings at 14:42",
    "7:30 weekdays": "Alarm at 7:30, weekdays. First: Thu 10 Dec",
    "friday 17:00": "Alarm at 17:00, Fri 11 Dec",
    "vacation 30 jan": "Countdown “Vacation” to Sat 30 Jan: 52 days",
    "stopwatch": "Stopwatch. Enter starts it",
    "lunch": `Can't read that. ${TRY}`
};

const FORMATS = {
    time: "H:mm",
    date: "ddd d MMM"
};
