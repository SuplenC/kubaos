// What the time-keeping pill and its sheet show of the things `kubaos-clock` keeps
// (`services/Time.qml`'s `keeping`): which go in the pill and in what order, the sheet's groups,
// and every line a row, the ringing block and the pill say. Moments are milliseconds since the
// epoch; `formats` is `{ time, date }`, Qt's formats for a time of day and a short date.
.pragma library

// The pill's order: timer, stopwatch, alarm today, countdown.
const ORDER = {
    timer: 0,
    stopwatch: 1,
    alarm: 2,
    countdown: 3
};

const DAY = 86400000;

// The laps the stopwatch keeps, and how many show under it before the rest scroll.
const MOST_LAPS = 20;
const LAPS_SHOWN = 4;
// The rows the sheet shows before its list scrolls.
const MOST_ROWS = 7;

// Each thing's symbol: a countdown's is the hourglass; the bell is the notifications'.
function symbolOf(thing) {
    return {
        timer: "timer",
        alarm: "alarm",
        countdown: "hourglass_top",
        stopwatch: "stopwatch"
    }[thing.kind] ?? "timer";
}

function dayStart(ms) {
    const day = new Date(ms);
    day.setHours(0, 0, 0, 0);
    return day.getTime();
}

// Whole days from `now`'s day to `ms`'s, a day that DST shortens or lengthens counted as one.
function daysBetween(now, ms) {
    return Math.round((dayStart(ms) - dayStart(now)) / DAY);
}

function sameDay(a, b) {
    return daysBetween(a, b) === 0;
}

// A day `2026-12-09` as the moment it starts, where the shell is.
function dayOf(text) {
    const [year, month, day] = text.split("-").map(Number);
    return new Date(year, month - 1, day).getTime();
}

// An alarm's time, `minutes` of the day, on `now`'s day.
function minutesOn(minutes, now) {
    return dayStart(now) + minutes * 60000;
}

function timerLeft(timer, now) {
    if (timer.state === "running")
        return Math.max(0, timer.ends - now);
    return timer.state === "paused" ? timer.left : 0;
}

function watchTime(watch, now) {
    return watch.running ? now - watch.from : watch.elapsed;
}

function passed(countdown, now) {
    return countdown.end <= now;
}

// Whether `thing` holds a place in the pill: running, set for today, or pinned.
function inPill(thing, now) {
    switch (thing.kind) {
    case "timer":
        return thing.state === "running";
    case "stopwatch":
        return thing.running;
    case "alarm":
        return thing.next !== null && thing.next !== undefined && sameDay(now, thing.next);
    case "countdown":
        return thing.pinned && !passed(thing, now);
    }
    return false;
}

function when(thing) {
    return thing.kind === "timer" ? thing.ends : thing.kind === "alarm" ? thing.next : 0;
}

// What the pill holds, in its order; timers and alarms by when they ring.
function pillOrder(things, now) {
    return things.filter(thing => inPill(thing, now)).sort((a, b) => ORDER[a.kind] - ORDER[b.kind] || when(a) - when(b));
}

// What the pill shows: the ringing one first, alone in its capsule, then the first of the rest in
// full and the others by their symbols; with nothing ringing the first is in full. Each part is
// `{ key, thing, full, ringing }`.
function pillParts(things, now, ringing) {
    const rung = ringing ? things.find(thing => thing.key === ringing.key) : undefined;
    const ordered = pillOrder(things, now).filter(thing => thing !== rung);
    const parts = rung ? [{
            key: rung.key,
            thing: rung,
            full: true,
            ringing: true
        }] : [];
    ordered.forEach((thing, index) => parts.push({
                key: thing.key,
                thing: thing,
                full: index === 0 && !rung,
                ringing: false
            }));
    return parts;
}

// The sheet's list in the order things ring: the stopwatch once it has run, then Today, Later and
// Paused. Ended timers end Today, passed countdowns end Later; an alarm that is off is Paused.
function groups(things, now) {
    const today = [];
    const rang = [];
    const later = [];
    const gone = [];
    const paused = [];
    let stopwatch = null;
    for (const thing of things) {
        if (thing.kind === "stopwatch") {
            if (thing.running || thing.elapsed > 0)
                stopwatch = thing;
        } else if (thing.kind === "timer") {
            if (thing.state === "running")
                today.push({
                    thing: thing,
                    at: thing.ends
                });
            else if (thing.state === "paused")
                paused.push(thing);
            else
                rang.push(thing);
        } else if (thing.kind === "alarm") {
            if (thing.next === null || thing.next === undefined)
                paused.push(thing);
            else
                (sameDay(now, thing.next) ? today : later).push({
                        thing: thing,
                        at: thing.next
                    });
        } else if (passed(thing, now)) {
            gone.push(thing);
        } else {
            (sameDay(now, thing.end) ? today : later).push({
                    thing: thing,
                    at: thing.end
                });
        }
    }
    const byTime = (a, b) => a.at - b.at;
    return {
        stopwatch: stopwatch,
        today: [...today.sort(byTime).map(each => each.thing), ...rang],
        later: [...later.sort(byTime).map(each => each.thing), ...gone],
        paused: paused
    };
}

// The list's rows in order, with the label each group starts with: `{ kind: "label", text }`,
// `{ kind: "thing", thing }`, and `{ kind: "laps", thing }` under a stopwatch with laps.
function rows(things, now) {
    const parts = groups(things, now);
    const shown = [];
    if (parts.stopwatch) {
        shown.push({
            kind: "thing",
            key: parts.stopwatch.key,
            thing: parts.stopwatch
        });
        if (parts.stopwatch.laps.length > 0)
            shown.push({
                kind: "laps",
                key: "laps",
                thing: parts.stopwatch
            });
    }
    for (const [label, members] of [["Today", parts.today], ["Later", parts.later], ["Paused", parts.paused]]) {
        if (members.length === 0)
            continue;
        shown.push({
            kind: "label",
            key: `label:${label}`,
            text: label,
            afterRows: shown.length > 0
        });
        for (const thing of members)
            shown.push({
                kind: "thing",
                key: thing.key,
                thing: thing
            });
    }
    return shown;
}

function pad(n) {
    return String(n).padStart(2, "0");
}

// Time left as a timer writes it, rounded up to the second: 12:08, 1:02:15.
function leftWords(ms) {
    const whole = Math.max(0, Math.ceil(ms / 1000));
    const h = Math.floor(whole / 3600);
    const m = Math.floor(whole % 3600 / 60);
    const s = whole % 60;
    return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`;
}

// The time since a ring: +0:12.
function sinceWords(ms) {
    return `+${leftWords(Math.max(0, Math.floor(ms / 1000) * 1000))}`;
}

// The stopwatch's time to the hundredth, 4:12.36; `short`, minutes and seconds alone, the pill's.
function watchWords(ms, short) {
    const whole = Math.floor(Math.max(0, ms) / 1000);
    const base = leftWords(whole * 1000);
    if (short)
        return base;
    return `${base}.${pad(Math.min(99, Math.floor(Math.max(0, ms) % 1000 / 10)))}`;
}

// What a countdown has left: 52 d for a whole day, 2 d 2 h or 5 h 12 min to a time, 0 d once passed.
function countdownWords(countdown, now) {
    const left = countdown.end - now;
    if (left <= 0)
        return "0 d";
    if (!countdown.timed)
        return `${Math.max(1, daysBetween(now, countdown.end))} d`;
    const days = Math.floor(left / DAY);
    const hours = Math.floor(left % DAY / 3600000);
    if (days > 0)
        return `${days} d ${hours} h`;
    return `${hours} h ${Math.floor(left % 3600000 / 60000)} min`;
}

function clock(ms, formats) {
    return Qt.formatDateTime(new Date(ms), formats.time);
}

// Today, Tomorrow, or the day's date.
function dayWords(ms, now, formats) {
    const ahead = daysBetween(now, ms);
    return ahead === 0 ? "Today" : ahead === 1 ? "Tomorrow" : Qt.formatDateTime(new Date(ms), formats.date);
}

// A row's title.
function titleOf(thing, now, formats) {
    if (thing.kind === "alarm")
        return clock(minutesOn(thing.at, now), formats);
    return thing.kind === "stopwatch" ? "Stopwatch" : thing.name;
}

// The line under a row's title.
function subtitleOf(thing, now, formats) {
    switch (thing.kind) {
    case "timer":
        if (thing.state === "running")
            return `Rings at ${clock(thing.ends, formats)}`;
        if (thing.state === "paused")
            return "Paused";
        return thing.missed ? `Missed at ${clock(thing.rang, formats)}` : `Rang at ${clock(thing.rang, formats)}`;
    case "alarm":
        {
            const whenWords = alarmWhen(thing, now, formats);
            return thing.name ? `${thing.name} · ${whenWords}` : whenWords;
        }
    case "countdown":
        {
            const date = Qt.formatDateTime(new Date(thing.end), formats.date);
            const dated = thing.timed ? `${date}, ${clock(thing.end, formats)}` : date;
            return passed(thing, now) ? `${dated} · passed` : dated;
        }
    case "stopwatch":
        return thing.running ? "Running" : "Stopped";
    }
    return "";
}

// When an alarm rings, in words: snoozed, missed, off, its repeat and next day, or its day.
function alarmWhen(alarm, now, formats) {
    const day = alarm.day ? dayOf(alarm.day) : 0;
    if (alarm.snoozed)
        return `Snoozed until ${clock(alarm.snoozed, formats)}`;
    if (alarm.missed)
        return alarm.repeat ? `Missed at ${clock(alarm.missed, formats)} · ${alarm.repeat}` : `Missed at ${clock(alarm.missed, formats)}`;
    if (!alarm.on)
        return `Off · ${alarm.repeat || dayWords(day, now, formats)}`;
    if (alarm.repeat) {
        const next = alarm.next ?? now;
        return `${alarm.repeat} · next ${sameDay(now, next) ? "today" : Qt.formatDateTime(new Date(next), formats.date)}`;
    }
    return dayWords(alarm.next ?? day, now, formats);
}

// The value at a row's end.
function valueOf(thing, now) {
    switch (thing.kind) {
    case "timer":
        return leftWords(timerLeft(thing, now));
    case "countdown":
        return countdownWords(thing, now);
    case "stopwatch":
        return watchWords(watchTime(thing, now), false);
    }
    return "";
}

// The ringing block's head: what rings by name, and when it rang or how it repeats. An alarm with
// no name is called by the time it rang, `since`: its snoozed time after a snooze.
function ringHead(thing, since, now, formats) {
    if (thing.kind === "alarm") {
        return {
            title: thing.name || clock(since, formats),
            subtitle: thing.repeat || `Rang at ${clock(since, formats)}`
        };
    }
    return {
        title: thing.kind === "stopwatch" ? "Stopwatch" : thing.name,
        subtitle: `Rang at ${clock(since, formats)}`
    };
}

// The words in the pill: a thing in full, or the ringing one in its capsule, an alarm the time it
// rang first (its snoozed time after a snooze).
function pillWords(part, now, ringing, formats) {
    const thing = part.thing;
    if (part.ringing) {
        const since = sinceWords(now - ringing.since);
        return thing.kind === "alarm" ? `${clock(ringing.since, formats)} ${since}` : since;
    }
    switch (thing.kind) {
    case "timer":
        return leftWords(timerLeft(thing, now));
    case "stopwatch":
        return watchWords(watchTime(thing, now), true);
    case "alarm":
        return clock(thing.next, formats);
    case "countdown":
        return countdownWords(thing, now);
    }
    return "";
}

// Whether anything in the pill or the ringing one counts by the second.
function counts(things, now, ringing) {
    return ringing !== null || pillOrder(things, now).some(thing => thing.kind === "timer" || thing.kind === "stopwatch");
}

// The laps under the stopwatch, newest first, the fastest and the slowest marked.
function lapLines(laps) {
    const fastest = laps.length > 1 ? Math.min(...laps) : -1;
    const slowest = laps.length > 1 ? Math.max(...laps) : -1;
    return laps.map((lap, index) => ({
                label: `Lap ${index + 1}`,
                mark: lap === fastest ? "Fastest" : lap === slowest ? "Slowest" : "",
                time: watchWords(lap, false)
            })).reverse();
}

// A row's menu: Rename, Pin to the bar or Unpin for a countdown, then Remove. Each `{ take }` names
// what it does.
function menuEntries(thing) {
    const entries = [{
            text: "Rename",
            icon: "draw",
            take: "rename"
        }];
    if (thing.kind === "countdown")
        entries.push({
            text: thing.pinned ? "Unpin from the bar" : "Pin to the bar",
            icon: "push_pin",
            take: thing.pinned ? "unpin" : "pin"
        });
    entries.push({
        separator: true
    }, {
        text: "Remove",
        icon: "delete",
        danger: true,
        take: "remove"
    });
    return entries;
}

// A name for the rename prompt to start from, and why one can't be taken: an alarm's may be empty.
function nameOf(thing) {
    return thing.kind === "alarm" ? thing.name : thing.kind === "stopwatch" ? "Stopwatch" : thing.name;
}

function checkName(thing, typed) {
    return thing.kind !== "alarm" && typed.trim() === "" ? "A name can't be empty." : "";
}
