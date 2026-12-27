.pragma library

// What the bar gives up, in its one order, for both sides to keep clear of the clock. Everything is
// measured as it would stand at rest, whatever is folded or on its way in or out now, so a bar that
// has given something up never flickers between having it and not.
//
// A `bar` is, in logical pixels:
//
//   left, right   the room from the screen's middle to where each side's items start
//   clear         what each side keeps clear of the clock
//   titleLeast    the least room the window's title shows in
//   gap           between the items of a group
//   rule(after, before)  a hairline and the room round it, between two groups: whether what ends the
//                 group before it, and what starts the one after, is a lone symbol
//   start         all of the left before its items
//   reach(name)   how much more the workspaces take under the pointer, their `+`s opened and, with
//                 `name`, a borrowed group's name: the left keeps the clock's clear space with them
//   startRule(before)    the hairline between that and them, or before the title
//   doing, apps   the items after the workspaces, and those that start the right:
//                 `{ width, lone, quiet, recording }`
//   playing       now playing's `{ wide, folded }` widths, or null with no player: it ends the
//                 left `gap` after the title and `gap` from the clock, in place of the clear space
//   titleWidth    the window's title at its natural width, or 0 with none
//   songRoom      the room now playing gives the song (`size.now_playing`)
//   mute          the mute pill's `{ both, mic }` widths
//   more          the ⋯'s width
//   monitor       the system monitor's `{ numbers, rings }`, or null
//   bell          the bell's width, or 0
//   status(shed)  status's `{ width, lone }`, so far shed
//   clock(seal, date, weather, recording)  the clock's `{ before, after }` its time's middle
//   weather       whether the clock has any to show

const FULL = {
    quiet: false,
    name: true,
    title: true,
    rings: false,
    weather: true,
    date: "full",
    merged: false,
    playing: "wide",
    shed: 0,
    micOnly: false,
    seal: true
};

// One step of giving way: the side it frees, and what it changes. The title isn't a rung: it goes
// last of all, once nothing else has given it room (`fit`).
const RUNGS = [
    ["both", { quiet: true }],
    ["left", { name: false }],
    ["left", { playing: "folded" }],
    ["right", { rings: true }],
    ["clock", { weather: false }],
    ["clock", { date: "day" }],
    ["clock", { date: "none" }],
    ["left", { merged: true }],
    ["left", { playing: "none" }],
    ["right", { shed: 1 }],
    ["right", { shed: 2 }],
    ["right", { shed: 3 }],
    ["right", { shed: 4 }],
    ["right", { micOnly: true }],
    ["clock", { seal: false }]
];

// Now playing's words folding.
const FOLD = 2;

// How wide `groups` stand side by side, a hairline between each two that hold anything.
function across(bar, groups) {
    const held = groups.filter(items => items.length > 0);
    return held.reduce((sum, items, index) => {
        const before = held[index - 1];
        const rule = before ? bar.rule(before[before.length - 1].lone, items[0].lone) : 0;
        return sum + rule + items.reduce((width, item) => width + item.width, bar.gap * (items.length - 1));
    }, 0);
}

function leftItems(bar, state) {
    return bar.doing.filter(item => !(item.quiet && state.quiet) && !(item.recording && state.merged));
}

function rightGroups(bar, state) {
    const folded = state.quiet && [...bar.doing, ...bar.apps].some(item => item.quiet);
    const apps = [...bar.apps.filter(item => !folded || !item.quiet), ...(folded ? [{ width: bar.more, lone: true }] : [])];
    const monitor = bar.monitor ? [state.rings ? { width: bar.monitor.rings, lone: true } : { width: bar.monitor.numbers, lone: false }] : [];
    const mute = [{ width: state.micOnly ? bar.mute.mic : bar.mute.both, lone: false }];
    return [apps, monitor, mute, bar.bell > 0 ? [{ width: bar.bell, lone: true }] : [], [bar.status(state.shed)]];
}

function measure(bar, state) {
    const recording = state.merged && bar.doing.some(item => item.recording);
    const clock = bar.clock(state.seal, state.date, state.weather, recording);
    const doing = leftItems(bar, state);
    const playing = bar.playing && state.playing !== "none" ? bar.gap + (state.playing === "folded" ? bar.playing.folded : bar.playing.wide) : 0;
    const left = bar.start + (doing.length > 0 ? bar.startRule(doing[0].lone) + across(bar, [doing]) : 0) + playing;
    const leftRoom = bar.left - clock.before - (playing > 0 ? bar.gap : bar.clear) - left;
    const rightRoom = bar.right - clock.after - bar.clear - across(bar, rightGroups(bar, state));
    const rule = doing.length > 0 ? bar.rule(doing[doing.length - 1].lone, false) : bar.startRule(false);
    return {
        left: leftRoom - bar.reach(state.name) >= 0,
        right: rightRoom >= 0,
        title: leftRoom - rule
    };
}

// Each side's room, from the middle of a bar `width` wide to where its row starts: past the
// glass's edge `out` and its end `pad`; in Islands also past the Command menu button's round
// island, `strip` wide, and `gap` after it on the left, and on both sides an island's end, the gap
// between islands and the next island's end.
function halves(width, edges) {
    const half = width / 2 - edges.out - edges.pad;
    if (!edges.islands)
        return {
            left: half,
            right: half
        };
    const parted = 2 * edges.pad + edges.gap;
    return {
        left: half - parted - (edges.strip + edges.gap),
        right: half - parted
    };
}

// The window title's room, given `span`, from where it starts to the clock: the clock's clear space
// off it, or with now playing after it, `playing` wide, now playing off it and `gap` either side,
// as `measure` counts it.
function titleRoom(bar, span, playing) {
    return Math.max(0, playing > 0 ? span - playing - 2 * bar.gap : span - bar.clear);
}

// Whether now playing's words give way for the title: the left runs short of the clock's clear
// space, or the title would have less room than its own width or the song's room, whichever is
// less, or than the least it shows in. The title is never cut, or gone, for the song.
function folds(bar, fits) {
    if (!bar.playing)
        return false;
    if (!fits.left)
        return true;
    return bar.titleWidth > 0 && fits.title < Math.max(Math.min(bar.titleWidth, bar.songRoom), bar.titleLeast);
}

// What `bar` shows: `FULL`, less what had to go. Now playing folds for the title as well as for
// room, and gets its words back where they no longer cost the title anything.
function fit(bar) {
    let state = FULL;
    let fits = measure(bar, state);
    RUNGS.forEach(([side, change], index) => {
        const short = side === "left" ? !fits.left : side === "right" ? !fits.right : !fits.left || !fits.right;
        if (!short && !(index === FOLD && folds(bar, fits)))
            return;
        state = Object.assign({}, state, change);
        fits = measure(bar, state);
    });
    const title = fits.title >= bar.titleLeast;
    if (state.playing === "folded") {
        const wide = Object.assign({}, state, {
            playing: "wide"
        });
        const roomy = measure(bar, wide);
        if (roomy.left && (!title || !folds(bar, roomy))) {
            state = wide;
            fits = roomy;
        }
    }
    return Object.assign({}, state, {
        title: title,
        fits: fits.left && fits.right
    });
}
