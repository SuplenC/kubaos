.pragma library

// What the battery's sleeps say, as `services/SleepDrain.qml` notes them.

// How many sleeps are kept, the newest last.
const KEPT = 5;
// A sleep shorter than this, in hours, drains too little to read: a battery's energy moves in
// steps of a tenth of a watt-hour or so.
const SHORTEST = 0.5;

// The sleep from `before` to `after`, each `{ at, wh }` (ms since the epoch, the battery's energy),
// as `{ hours, wh }`, or null when it can't be read: too short, or the battery gained (it charged).
function sleep(before, after) {
    if (!before || !after)
        return null;
    const hours = (after.at - before.at) / 3600000;
    const wh = before.wh - after.wh;
    if (!(hours >= SHORTEST) || !(wh >= 0))
        return null;
    return {
        hours: hours,
        wh: wh
    };
}

// `sleeps` with `one` after them, the oldest let go past `KEPT`.
function kept(sleeps, one) {
    return (Array.isArray(sleeps) ? sleeps : []).concat([one]).slice(-KEPT);
}

// How many hours `wh` lasts asleep at the drain the sleeps measured, or -1 with none measured or
// none drained.
function hoursAsleep(sleeps, wh) {
    const all = Array.isArray(sleeps) ? sleeps : [];
    const hours = all.reduce((sum, each) => sum + each.hours, 0);
    const drained = all.reduce((sum, each) => sum + each.wh, 0);
    if (hours <= 0 || drained <= 0 || !(wh > 0))
        return -1;
    return wh / (drained / hours);
}

// "about 9 days asleep", or in hours under two days, or empty with nothing measured.
function asleepFor(hours) {
    if (hours < 0)
        return "";
    if (hours >= 48)
        return `about ${Math.round(hours / 24)} days asleep`;
    const whole = Math.max(1, Math.round(hours));
    return whole === 1 ? "about 1 hour asleep" : `about ${whole} hours asleep`;
}
