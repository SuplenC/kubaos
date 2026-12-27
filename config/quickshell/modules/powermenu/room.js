.pragma library

// The power menu's desktop, "Leaving the room", as data: the moves of the Power menu page's room
// (`design/mockups/src/pages/shell/power-room.ts`), each a list of tracks, and how a move stands
// at a moment of it. A track moves one of the room's numbers from a value to another over a
// duration on a curve, from its cue on, as the Lock's moves do (`KubaOS.Components`'
// `lockmoves.js`); durations and curves are named by their tokens. A value that is a word is a
// token's: "behind" `scale.behind`, any other an `opacity` (`scrim`, `power_dusk`, …).
//
// The numbers, each 0 to 1 unless it says otherwise:
//   the Lock's, which the room's Lock draws (`lockmoves.js` names them): wake, dim, lift, dock,
//   push, windows, size, clock, kicker, barred, barTime, around
//   dark       the lights going down over the desktop, under the bar and the card
//   bar        the bar's fade
//   sheet      the card's fade as the room goes dark
//   splash     the boot splash's sign and its black over everything
//   black      the black under the sign
//   sign       the whole sign, glass and tubes (reduce motion's)
//   glass      the sign's dead glass
//   ku, ba, dakuten, kuba, os   each group of the sign's tubes
//   wN, dropN, refuseN          window N of the still: its fade, its drop of `space.s64` as Log
//                               out plays, and its `warning` tube with why, for one that won't quit
//   blocker, rise               the apps that won't quit coming into the card, `space.s24` low (1)
//                               to their place (0)

const LOCK = 0;
const SUSPEND = 1;
const LOGOUT = 2;
const RESTART = 3;
const SHUTDOWN = 4;

// The sign's groups in the order they switch on (`kubaos.script`'s GROUP); they go out the other
// way.
const GROUPS = ["ku", "ba", "dakuten", "kuba", "os"];

function track(p, from, to, d, c, cue) {
    return {
        p: p,
        from: from,
        to: to,
        d: d,
        c: c,
        cue: cue === undefined ? [] : [].concat(cue)
    };
}

function times(count, step) {
    return Array.from({
        length: count
    }, () => step);
}

// Every number as it stands on the desktop at rest with the menu shut, for `count` windows.
function rest(count) {
    const numbers = {
        wake: 0,
        dim: 0,
        lift: 0,
        dock: 1,
        push: 0,
        windows: 1,
        size: 1,
        clock: 0,
        kicker: 0,
        barred: 1,
        barTime: 1,
        around: 1,
        dark: 0,
        bar: 1,
        sheet: 1,
        splash: 0,
        black: 0,
        sign: 1,
        glass: 1,
        blocker: 1,
        rise: 0
    };
    for (const group of GROUPS)
        numbers[group] = 1;
    for (let i = 0; i < count; i++) {
        numbers[`w${i}`] = 1;
        numbers[`drop${i}`] = 0;
        numbers[`refuse${i}`] = 0;
    }
    return numbers;
}

// Opening: the picture pushes in and the windows step back as the card rises (the card's own
// opening is the Sheet's).
function opening(reduced) {
    return reduced ? [] : [track("push", 0, 1, "long", "emphasized_decel"), track("size", 1, "behind", "long", "emphasized_decel")];
}

// Closing: the desktop comes forward again as the card sinks.
function closing(reduced) {
    return reduced ? [] : [track("push", 1, 0, "long", "emphasized_decel"), track("size", "behind", 1, "long", "emphasized_decel")];
}

// How dark the room is while `index` is looked at.
function dusk(index) {
    return index === SUSPEND ? "scrim" : index === SHUTDOWN ? "power_dusk" : 0;
}

// What holding `index` darkens the room to: most of the way, the last of it coming with the sign.
function heldTo(index) {
    return index === SHUTDOWN ? "power_held" : index === RESTART ? "power_restart_held" : null;
}

// The desktop as `index` would leave it, from wherever the room stands round the open card; -1
// is the desktop itself. Lock: the lock as it is awake, the windows gone, the bar up, the clock
// lifted out of it and the picture blurred and dimmed. Suspend: the lights go down. Log out: the
// windows leave one after another, those that won't quit (`stays[i]`) staying with their warning
// tube lit. Restart: the lights cycle (`cycling`). Shut down: the windows and the bar go and the
// lights go down. `count` is how many windows the still holds.
function previewing(index, count, stays, reduced) {
    const lock = index === LOCK;
    const curve = lock ? "emphasized_decel" : "standard";
    const out = [];
    if (!reduced)
        out.push(track("barred", 1, lock || index === SHUTDOWN ? 0 : 1, "long", "emphasized_decel"));
    out.push(track("wake", 0, lock ? 1 : 0, reduced ? "short" : "long", reduced ? "standard" : curve), track("dim", 0, lock ? 1 : 0, reduced ? "short" : "long", reduced ? "standard" : curve));
    if (lock) {
        out.push(track("lift", 0, 1, "instant", "standard"));
        if (reduced)
            out.push(track("dock", 1, 0, "instant", "standard"), track("clock", 0, 1, "short", "standard"));
        else
            out.push(track("clock", 0, 1, "instant", "standard"), track("dock", 1, 0, "long", "emphasized_decel"));
        out.push(track("barTime", 1, 0, "micro", "standard"), track("around", 1, 0, "micro", "standard"));
    }
    const slow = index === SHUTDOWN && !reduced;
    out.push(track("dark", 0, dusk(index), slow ? "slow" : reduced ? "short" : "long", "standard", slow ? ["short"] : []), track("bar", 1, index === SHUTDOWN || (lock && reduced) ? 0 : 1, reduced ? "short" : "medium", "standard"));
    for (let i = 0; i < count; i++) {
        const stay = index >= LOGOUT && stays[i] === true;
        const gone = (lock || index === LOGOUT || index === SHUTDOWN) && !stay;
        const lag = reduced || !gone ? [] : times(i, "micro");
        out.push(track(`w${i}`, 1, gone ? 0 : 1, reduced ? "short" : gone ? "medium" : "long", reduced ? "standard" : gone ? "emphasized_accel" : "standard", lag));
        if (!reduced)
            out.push(track(`drop${i}`, 0, gone && index === LOGOUT ? 1 : 0, gone ? "medium" : "long", gone ? "emphasized_accel" : "emphasized_decel", lag));
        out.push(track(`refuse${i}`, 0, stay ? 1 : 0, "short", "standard"));
    }
    return out;
}

// Leaving the look at Lock for another: the clock flies back into the bar and hands over to the
// bar's time.
function unpreviewing(reduced) {
    if (reduced)
        return [track("clock", 1, 0, "short", "standard"), track("dock", 0, 1, "instant", "standard", "short"), track("barTime", 0, 1, "short", "standard", "short"), track("around", 0, 1, "short", "standard", "short")];
    return [track("dock", 0, 1, "long", "emphasized_decel"), track("clock", 1, 0, "instant", "standard", "long"), track("barTime", 0, 1, "instant", "standard", "long"), track("around", 0, 1, "short", "standard", "long")];
}

// The look at `index`, coming from the look at `was` (-1 for none): Lock's clock goes home first.
function looking(index, was, count, stays, reduced) {
    const back = was === LOCK && index !== LOCK ? unpreviewing(reduced) : [];
    return back.concat(previewing(index, count, stays, reduced));
}

// Restart, looked at: one cycle of the lights, out and back on. The bar, a `micro` after the room,
// fades down with it, holds a `long`, and comes back up; `cycleEvery` starts it again.
function cycling() {
    return [track("bar", 1, "power_cycle_glass", "medium", "standard", "micro"), track("bar", "power_cycle_glass", 1, "medium", "standard", ["long", "medium", "micro"]), track("dark", 0, "power_cycle", "medium", "standard"), track("dark", "power_cycle", 0, "medium", "standard", ["long", "medium"])];
}

// How often Restart's cycle starts again, in milliseconds, given `ms(name)` for a duration's.
function cycleEvery(ms) {
    return 2 * ms("scene") + ms("long");
}

// Holding a held action: the room darkens with the tile's fill, over `hold`, linear. Let go early,
// `lettingGo` brings it back to the look.
function holding(index) {
    const to = heldTo(index);
    return to === null ? [] : [track("dark", dusk(index), to, "hold", "linear")];
}

function lettingGo(index) {
    return heldTo(index) === null ? [] : [track("dark", 0.5, dusk(index), index === SHUTDOWN ? "slow" : "long", "standard")];
}

// The room's own parts going dark at once over `d` on `c`, the card with them.
function darkening(d, c, count) {
    const out = [];
    for (let i = 0; i < count; i++)
        out.push(track(`w${i}`, 1, 0, d, c), track(`refuse${i}`, 0, 0, "instant", "standard"));
    out.push(track("sheet", 1, 0, d, c), track("dark", 0, 1, d, "standard"), track("bar", 1, 0, d, "standard"));
    return out;
}

// Restart or Shut down, held to the end: the room goes dark over `long` as the boot splash's sign
// comes up over it already lit, so the dark never arrives empty, the black under the sign taking
// over unseen. The lit sign holds a `slow`, then a group goes out every `short`, OS first and ク
// last, each through `neon.strike` played backwards over `medium` (`kubaos.script`'s OFF_HOLD and
// OFF_STEP); once ク is out the dead glass fades over `medium`. The screen stays black after.
// `flicker` false, each group fades over `short` where it would strike; `reduced`, the room and
// the sign crossfade over `short`, the sign holding a `slow`, then fading over `short`.
function goingDown(count, reduced, flicker) {
    if (reduced)
        return darkening("short", "standard", count).concat([track("splash", 0, 1, "short", "standard"), track("black", 0, 1, "instant", "standard", "short"), track("sign", 1, 0, "short", "standard", ["short", "slow"])]);
    const out = darkening("long", "standard", count).concat([track("splash", 0, 1, "long", "standard"), track("black", 0, 1, "instant", "standard", "long")]);
    GROUPS.slice().reverse().forEach((group, i) => {
        const cue = ["long", "slow"].concat(times(i + 1, "short"));
        out.push(flicker ? track(group, 1, 0, "medium", "neon.strike.reversed", cue) : track(group, 1, 0, "short", "standard", cue));
    });
    out.push(track("glass", 1, 0, "medium", "emphasized_accel", ["long", "slow"].concat(times(GROUPS.length, "short"), ["medium"])));
    return out;
}

// Log out, held to the end, and Suspend: the room goes dark to black, the sign never showing.
// Log out takes the windows, the card and the bar with it over `medium`; Suspend fades the card
// and brings the lights down from its look over `slow`.
function loggingOut(count, reduced) {
    const d = reduced ? "short" : "medium";
    return darkening(d, reduced ? "standard" : "emphasized_accel", count).concat(toBlack(d));
}

function suspending(reduced) {
    const d = reduced ? "short" : "slow";
    return [track("sheet", 1, 0, d, "standard"), track("dark", "scrim", 1, d, "standard")].concat(toBlack(d));
}

// The black alone over everything once the room has gone dark, from `d` on.
function toBlack(d) {
    return [track("sign", 0, 0, "instant", "standard"), track("black", 0, 1, "instant", "standard", d), track("splash", 0, 1, "instant", "standard", d)];
}

// The apps that won't quit coming into the card over the line: up `space.s24` and in, over `long`.
function blocking(reduced) {
    return reduced ? [track("blocker", 0, 1, "short", "standard")] : [track("blocker", 0, 1, "long", "emphasized_decel"), track("rise", 1, 0, "long", "emphasized_decel")];
}

// The look at Lock as its numbers stand once it has played over the open card, each read by
// `value(v)`: what the lock starts from when it is taken from the menu (`Lock.lockFrom`).
function lockLook(value) {
    const numbers = rest(0);
    for (const each of opening(false).concat(previewing(LOCK, 0, [], false)))
        numbers[each.p] = value(each.to);
    // The look has faded every window out, each by its own number, which the lock doesn't read:
    // it takes them all as gone.
    numbers.windows = 0;
    return numbers;
}

// When each track starts and ends, in milliseconds, given `ms(name)` for a duration's: its cue's
// durations added up.
function timed(tracks, ms) {
    return tracks.map(each => {
        const start = each.cue.reduce((sum, name) => sum + ms(name), 0);
        return Object.assign({}, each, {
            start: start,
            end: start + ms(each.d)
        });
    });
}

// How long timed tracks take, all of them.
function length(timedTracks) {
    return timedTracks.reduce((most, each) => Math.max(most, each.end), 0);
}

// A track's progress, 0 to 1, `share` of the way through its time on curve `c`: a strike holds
// each of `strike`'s even steps in turn (played backwards for one switching off, the tube's
// brightness at each step then `1 - progress`); any other curve is `ease(c, share)`.
function progress(c, share, strike, ease) {
    if (c !== "neon.strike" && c !== "neon.strike.reversed")
        return ease(c, share);
    if (share >= 1)
        return 1;
    const steps = c === "neon.strike" ? strike : strike.map((_, i) => 1 - strike[strike.length - 1 - i]);
    return steps[Math.min(steps.length - 1, Math.floor(share * steps.length))];
}

// Each number the tracks move, as it stands `elapsed` milliseconds in: the last track of a number
// to have started holds it, and before any has, its first track's start. `value(v)` reads a value
// ("behind", "scrim"), `ease(c, share)` a curve's progress, `strike` the strike's steps.
function at(timedTracks, elapsed, value, ease, strike) {
    const numbers = {};
    for (const each of timedTracks) {
        const from = value(each.from);
        const to = value(each.to);
        if (elapsed < each.start) {
            if (!(each.p in numbers))
                numbers[each.p] = from;
            continue;
        }
        const span = each.end - each.start;
        const share = span <= 0 ? 1 : Math.min(1, (elapsed - each.start) / span);
        numbers[each.p] = from + (to - from) * progress(each.c, share, strike, ease);
    }
    return numbers;
}

// A move started from where the room stands (`now`), over one still playing (`playing`, `elapsed`
// in): each number the new tracks move starts where it stands, and the numbers they leave alone go
// on to where the old move was taking them, on its time.
function handOver(tracks, now, playing, elapsed) {
    const started = {};
    const out = tracks.map(each => {
        if (started[each.p])
            return each;
        started[each.p] = true;
        return Object.assign({}, each, {
            from: each.p in now ? now[each.p] : each.from
        });
    });
    for (const each of playing) {
        if (!started[each.p] && each.end > elapsed)
            out.push(Object.assign({}, each, {
                start: each.start - elapsed,
                end: each.end - elapsed
            }));
    }
    return out;
}
