.pragma library

// The Lock's moves as data (`docs/design/components/lock.md`, "Motion"), the tracks of the Lock
// page's players in `design/mockups/src/pages/templates/lock-moves.ts`, and how a move stands at a
// moment of it. A track moves one of the Lock's numbers from a value to another over a duration on
// a curve, from its cue on; durations and curves are named by their tokens, and a value "behind" is
// `scale.behind`.
//
// The numbers, each 0 to 1 unless it says otherwise:
//   wake        the picture's blur, sharp to `size.lock_blur`
//   dim         the dim over the picture
//   lift        waking, for the clock: its first `scale.clock_awake` of its flight to the bar
//   dock        the rest of its flight, from where waking left it into the bar's time
//   push        the picture and its city, from the desktop's 1:1 to pushed in
//   barred      the bar, from out above the screen to its place
//   reveal      the field rising into place
//   entry       the field's own fade, reduce motion's
//   windows     the desktop's still, gone to shown
//   size        the still's scale, `scale.behind` to 1
//   clock       the clock's fade
//   kicker      the kicker's fade
//   bar         the bar's fade, reduce motion's
//   barTime     the bar's own time
//   around      the bar clock's seal, date and weather
//   shut        the field's `lock` turning into `lock_open`
//   print       the reader's `fingerprint` showing
//   printOpen   the reader's `lock_open` over it
//   missed      the reader's mark from `primary` to `error`
//   placeholder the field's placeholder showing
//   jolt        the field's shake, in `space.s4`s sideways
//   printJolt   the reader's mark's shake, the same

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

function waking() {
    return [track("wake", 0, 1, "long", "emphasized_decel"), track("dim", 0, 1, "medium", "standard"), track("lift", 0, 1, "long", "emphasized_decel"), track("reveal", 0, 1, "long", "emphasized_decel")];
}

function wakingReduced() {
    return [track("wake", 0, 1, "short", "standard"), track("dim", 0, 1, "short", "standard"), track("lift", 0, 1, "instant", "standard"), track("clock", 0, 1, "short", "standard"), track("reveal", 0, 1, "instant", "standard"), track("entry", 0, 1, "short", "standard")];
}

function resting() {
    return [track("reveal", 1, 0, "medium", "emphasized_accel"), track("dim", 1, 0, "medium", "standard"), track("wake", 1, 0, "long", "standard"), track("lift", 1, 0, "long", "emphasized_decel")];
}

function restingReduced() {
    return [track("entry", 1, 0, "short", "standard"), track("dim", 1, 0, "short", "standard"), track("wake", 1, 0, "short", "standard"), track("clock", 1, 0, "short", "standard"), track("lift", 1, 0, "instant", "standard", "short"), track("reveal", 1, 0, "instant", "standard", "short"), track("clock", 0, 1, "short", "standard", "short")];
}

// From the power menu's look at Lock, the lock awake with no field: back to rest, as from awake,
// the kicker coming in.
function settling() {
    return resting().concat([track("kicker", 0, 1, "short", "standard", "medium")]);
}

function settlingReduced() {
    return restingReduced().concat([track("kicker", 0, 1, "short", "standard")]);
}

function locking() {
    return [track("windows", 1, 0, "medium", "emphasized_accel"), track("size", 1, "behind", "medium", "emphasized_accel"), track("barred", 1, 0, "medium", "emphasized_accel"), track("clock", 0, 1, "instant", "standard"), track("barTime", 1, 0, "micro", "standard"), track("around", 1, 0, "micro", "standard"), track("dock", 1, 0, "long", "emphasized_decel", "micro"), track("push", 0, 1, "long", "emphasized_decel", "micro"), track("kicker", 0, 1, "short", "standard", ["micro", "medium"])];
}

function lockingReduced() {
    return [track("windows", 1, 0, "short", "standard"), track("bar", 1, 0, "short", "standard"), track("dock", 1, 0, "instant", "standard"), track("clock", 0, 1, "short", "standard"), track("kicker", 0, 1, "short", "standard"), track("barred", 1, 0, "instant", "standard", "short")];
}

// The clock's flight into the bar and the desktop coming up round it, from `cue` on.
function intoTheBar(cue) {
    const at = more => cue.concat(more);
    return [track("dock", 0, 1, "long", "emphasized_decel", at([])), track("barred", 0, 1, "long", "emphasized_decel", at([])), track("barTime", 0, 1, "micro", "standard", at(["long"])), track("around", 0, 1, "short", "standard", at(["long"])), track("clock", 1, 0, "instant", "standard", at(["long", "micro"]))];
}

function fromAwake() {
    return [track("reveal", 1, 0, "medium", "emphasized_accel", "short"), track("kicker", 1, 0, "short", "standard", "short")].concat(intoTheBar(["short"]), [track("wake", 1, 0, "long", "standard", "medium"), track("dim", 1, 0, "long", "standard", "medium"), track("windows", 0, 1, "long", "emphasized_decel", "medium"), track("size", "behind", 1, "long", "emphasized_decel", "medium"), track("push", 1, 0, "long", "emphasized_decel", "medium")]);
}

function fromAwakeReduced() {
    return [track("entry", 1, 0, "short", "standard"), track("clock", 1, 0, "short", "standard"), track("wake", 1, 0, "short", "standard"), track("dim", 1, 0, "short", "standard"), track("barred", 0, 1, "instant", "standard"), track("bar", 0, 1, "short", "standard"), track("size", "behind", 1, "instant", "standard"), track("windows", 0, 1, "short", "standard")];
}

function unlocking() {
    return [track("shut", 0, 1, "short", "standard")].concat(fromAwake());
}

function unlockingKnownAwake() {
    return [track("missed", "now", 0, "short", "standard"), track("print", 1, 0, "short", "standard"), track("printOpen", 0, 1, "short", "standard"), track("placeholder", 1, 0, "short", "standard")].concat(fromAwake());
}

function touching() {
    return [track("kicker", 1, 0, "micro", "standard")].concat(intoTheBar([]), [track("windows", 0, 1, "long", "emphasized_decel", "short"), track("size", "behind", 1, "long", "emphasized_decel", "short"), track("push", 1, 0, "long", "emphasized_decel", "short")]);
}

function touchingReduced() {
    return [track("clock", 1, 0, "short", "standard"), track("barred", 0, 1, "instant", "standard"), track("bar", 0, 1, "short", "standard"), track("size", "behind", 1, "instant", "standard"), track("windows", 0, 1, "short", "standard")];
}

// A shake of `p`: `first` sideways, back `second`, `third`, each over `micro`, then home over `short`
// on `standard_decel`, from `cue` on.
function shake(p, first, second, third, cue) {
    const at = more => cue.concat(more);
    return [track(p, 0, first, "micro", "standard", at([])), track(p, first, second, "micro", "standard", at(["micro"])), track(p, second, third, "micro", "standard", at(["micro", "micro"])), track(p, third, 0, "short", "standard_decel", at(["micro", "micro", "micro"]))];
}

function wrong() {
    return shake("jolt", 3, -2, 1, []);
}

// A finger the reader doesn't know, at rest: it wakes as waking does, the reader's mark turning to
// `error` and shaking alone at half the wrong password's jolt.
function missing() {
    return waking().concat([track("missed", 0, 1, "short", "standard", "short")], shake("printJolt", 1.5, -1, 0.5, ["short"]));
}

function missingReduced() {
    return wakingReduced().concat([track("missed", 1, 1, "instant", "standard")]);
}

// The same awake: the mark alone turns and shakes.
function missingAwake() {
    return [track("missed", 0, 1, "short", "standard")].concat(shake("printJolt", 1.5, -1, 0.5, []));
}

function missingAwakeReduced() {
    return [track("missed", 0, 1, "short", "standard")];
}

// The wallpaper picker's moves between its views, on a picture of the Lock (`picture` its phase
// alone, pushed in or not as the wall has it). The picture in front of you plays them pushed, the
// pictures either side not: theirs stand at 1:1 on the wall and push in only as a lock.

// Picture to desktop: the bar slides in carrying its time, the picture eases back to 1:1, the
// windows settle in.
function toDesktop(pushed) {
    return [track("dock", 0, 1, "instant", "standard"), track("barTime", 0, 1, "instant", "standard"), track("around", 0, 1, "instant", "standard"), track("barred", 0, 1, "long", "emphasized_decel"), track("windows", 0, 1, "long", "emphasized_decel", "short"), track("size", "behind", 1, "long", "emphasized_decel", "short")].concat(pushed ? [track("push", 1, 0, "long", "emphasized_decel")] : [track("push", 0, 0, "instant", "standard")]);
}

function toDesktopReduced() {
    return [track("dock", 0, 1, "instant", "standard"), track("barTime", 0, 1, "instant", "standard"), track("around", 0, 1, "instant", "standard"), track("push", 0, 0, "instant", "standard"), track("barred", 1, 1, "instant", "standard"), track("bar", 0, 1, "short", "standard"), track("size", 1, 1, "instant", "standard"), track("windows", 0, 1, "short", "standard")];
}

// Desktop to picture: the windows step back, the bar slides out, the picture pushes in.
function toPicture(pushed) {
    return [track("windows", 1, 0, "medium", "emphasized_accel"), track("size", 1, "behind", "medium", "emphasized_accel"), track("barred", 1, 0, "medium", "emphasized_accel"), track("dock", 1, 0, "instant", "standard", "medium"), track("barTime", 1, 0, "instant", "standard", "medium"), track("around", 1, 0, "instant", "standard", "medium")].concat(pushed ? [track("push", 0, 1, "long", "emphasized_decel")] : []);
}

function toPictureReduced() {
    return [track("windows", 1, 0, "short", "standard"), track("bar", 1, 0, "short", "standard"), track("barred", 0, 0, "instant", "standard", "short"), track("bar", 1, 1, "instant", "standard", "short"), track("dock", 1, 0, "instant", "standard", "short"), track("barTime", 1, 0, "instant", "standard", "short"), track("around", 1, 0, "instant", "standard", "short")];
}

// Picture to lock: the clock fades in behind the city, and a picture not pushed in pushes in.
function pictureToLock(pushed) {
    return [track("kicker", 1, 1, "instant", "standard"), track("clock", 0, 1, "long", "standard", "short")].concat(pushed ? [] : [track("push", 0, 1, "long", "emphasized_decel")]);
}

function pictureToLockReduced() {
    return [track("kicker", 1, 1, "instant", "standard"), track("push", 1, 1, "instant", "standard"), track("clock", 0, 1, "short", "standard")];
}

// Lock to picture: the clock fades out, and a picture that isn't in front eases back.
function lockToPicture(pushed) {
    return [track("clock", 1, 0, "short", "standard")].concat(pushed ? [] : [track("push", 1, 0, "long", "emphasized_decel")]);
}

function lockToPictureReduced() {
    return [track("clock", 1, 0, "short", "standard"), track("push", 0, 0, "instant", "standard", "short")];
}

// An awake lock to the picture: the field sinks, the blur and the dim clear, the clock fades out
// and only then lets go of its lift, so nothing stands blurred or raised on the picture alone.
function awakeToPicture() {
    return [track("reveal", 1, 0, "medium", "emphasized_accel"), track("dim", 1, 0, "long", "standard"), track("wake", 1, 0, "long", "standard"), track("clock", 1, 0, "short", "standard"), track("lift", 1, 0, "instant", "standard", "short")];
}

function awakeToPictureReduced() {
    return [track("entry", 1, 0, "short", "standard"), track("dim", 1, 0, "short", "standard"), track("wake", 1, 0, "short", "standard"), track("clock", 1, 0, "short", "standard"), track("lift", 1, 0, "instant", "standard", "short"), track("reveal", 1, 0, "instant", "standard", "short")];
}

// Each move by its name, as it plays and with reduce motion, and the phase it leaves the lock in.
const MOVES = {
    toDesktop: {
        tracks: () => toDesktop(true),
        reduced: toDesktopReduced,
        ends: "desktop"
    },
    toDesktopSide: {
        tracks: () => toDesktop(false),
        reduced: toDesktopReduced,
        ends: "desktop"
    },
    toPicture: {
        tracks: () => toPicture(true),
        reduced: toPictureReduced,
        ends: "picture"
    },
    toPictureSide: {
        tracks: () => toPicture(false),
        reduced: toPictureReduced,
        ends: "picture"
    },
    pictureToLock: {
        tracks: () => pictureToLock(true),
        reduced: pictureToLockReduced,
        ends: "rest"
    },
    pictureToLockSide: {
        tracks: () => pictureToLock(false),
        reduced: pictureToLockReduced,
        ends: "rest"
    },
    lockToPicture: {
        tracks: () => lockToPicture(true),
        reduced: lockToPictureReduced,
        ends: "picture"
    },
    lockToPictureSide: {
        tracks: () => lockToPicture(false),
        reduced: lockToPictureReduced,
        ends: "picture"
    },
    awakeToPicture: {
        tracks: awakeToPicture,
        reduced: awakeToPictureReduced,
        ends: "picture"
    },
    // The pictures either side between desktop and lock: the bar slides out and the clock fades in,
    // or the clock fades out and the bar slides in.
    sideToLock: {
        tracks: () => toPicture(false).concat(pictureToLock(false).map(each => Object.assign({}, each, {
                cue: ["medium"].concat(each.cue)
            }))),
        reduced: () => toPictureReduced().concat(pictureToLockReduced().map(each => Object.assign({}, each, {
                cue: ["short"].concat(each.cue)
            }))),
        ends: "rest"
    },
    // The picture keeps easing back under the desktop as it comes: its own push, not the desktop's.
    sideToDesktop: {
        tracks: () => lockToPicture(false).concat(toDesktop(false).filter(each => each.p !== "push").map(each => Object.assign({}, each, {
                cue: ["short"].concat(each.cue)
            }))),
        reduced: () => lockToPictureReduced().concat(toDesktopReduced().map(each => Object.assign({}, each, {
                cue: ["short"].concat(each.cue)
            }))),
        ends: "desktop"
    },
    locking: {
        tracks: locking,
        reduced: lockingReduced,
        ends: "rest"
    },
    settling: {
        tracks: settling,
        reduced: settlingReduced,
        ends: "rest"
    },
    waking: {
        tracks: waking,
        reduced: wakingReduced,
        ends: "awake"
    },
    resting: {
        tracks: resting,
        reduced: restingReduced,
        ends: "rest"
    },
    // From awake to the desktop with nothing to open: the picker's lock in front of you, awake,
    // turned back into its desktop.
    fromAwake: {
        tracks: fromAwake,
        reduced: fromAwakeReduced,
        ends: "desktop"
    },
    unlocking: {
        tracks: unlocking,
        reduced: fromAwakeReduced,
        ends: "desktop"
    },
    knownAwake: {
        tracks: unlockingKnownAwake,
        reduced: fromAwakeReduced,
        ends: "desktop"
    },
    touching: {
        tracks: touching,
        reduced: touchingReduced,
        ends: "desktop"
    },
    wrong: {
        tracks: wrong,
        reduced: () => [],
        ends: "awake"
    },
    missing: {
        tracks: missing,
        reduced: missingReduced,
        ends: "awake"
    },
    missingAwake: {
        tracks: missingAwake,
        reduced: missingAwakeReduced,
        ends: "awake"
    }
};

// The tracks of the move `name`, with reduce motion or not.
function tracksOf(name, reduced) {
    const move = MOVES[name];
    return move ? (reduced ? move.reduced() : move.tracks()) : [];
}

function endsIn(name) {
    return MOVES[name] ? MOVES[name].ends : "";
}

// A duration's milliseconds, by its token's name in `durations` (`Tokens.duration`).
function msOf(durations, name) {
    return name === "instant" ? 0 : durations[name];
}

// The longest any opening to the desktop takes, with reduce motion or without: as long as the
// shell holds the session locked after the right password or finger, at most.
function longestOpening(durations) {
    const ms = name => msOf(durations, name);
    return Math.max(...["unlocking", "knownAwake", "touching"].map(name => Math.max(length(timed(tracksOf(name, false), ms)), length(timed(tracksOf(name, true), ms)))));
}

// `y` of a cubic Bézier curve through (0, 0), (x1, y1), (x2, y2) and (1, 1) where its `x` is `x`,
// as CSS's `cubic-bezier()` eases.
function eased(curve, x) {
    if (x <= 0)
        return 0;
    if (x >= 1)
        return 1;
    const [x1, y1, x2, y2] = curve;
    const along = (t, a, b) => ((1 - 3 * b + 3 * a) * t + (3 * b - 6 * a)) * t * t + 3 * a * t;
    let low = 0;
    let high = 1;
    let t = x;
    for (let i = 0; i < 32; i++) {
        const at = along(t, x1, x2);
        if (Math.abs(at - x) < 1e-7)
            break;
        if (at < x)
            low = t;
        else
            high = t;
        t = (low + high) / 2;
    }
    return along(t, y1, y2);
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

// How long `tracks` take, all of them.
function length(timedTracks) {
    return timedTracks.reduce((most, each) => Math.max(most, each.end), 0);
}

// Each number the tracks move, as it stands `elapsed` milliseconds in: the last track of a number
// to have started holds it, and before any has, its first track's start. `value(v)` reads a value
// ("behind"), `curve(name)` a curve's points.
function at(timedTracks, elapsed, value, curve) {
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
        numbers[each.p] = from + (to - from) * eased(curve(each.c), share);
    }
    return numbers;
}
