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
    shed: 0,
    seal: true
};

// One step of giving way: the side it frees, and what it changes.
const RUNGS = [
    ["both", { quiet: true }],
    ["left", { name: false }],
    ["right", { rings: true }],
    ["clock", { weather: false }],
    ["clock", { date: "day" }],
    ["clock", { date: "none" }],
    ["left", { merged: true }],
    ["right", { shed: 1 }],
    ["right", { shed: 2 }],
    ["right", { shed: 3 }],
    ["right", { shed: 4 }],
    ["right", { shed: 5 }],
    ["clock", { seal: false }]
];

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
    return [apps, monitor, bar.bell > 0 ? [{ width: bar.bell, lone: true }] : [], [bar.status(state.shed)]];
}

function measure(bar, state) {
    const recording = state.merged && bar.doing.some(item => item.recording);
    const clock = bar.clock(state.seal, state.date, state.weather, recording);
    const doing = leftItems(bar, state);
    const left = bar.start + (doing.length > 0 ? bar.startRule(doing[0].lone) + across(bar, [doing]) : 0);
    const leftRoom = bar.left - clock.before - bar.clear - left;
    const rightRoom = bar.right - clock.after - bar.clear - across(bar, rightGroups(bar, state));
    const rule = doing.length > 0 ? bar.rule(doing[doing.length - 1].lone, false) : bar.startRule(false);
    return {
        left: leftRoom - bar.reach(state.name) >= 0,
        right: rightRoom >= 0,
        title: leftRoom - rule
    };
}

// What `bar` shows: `FULL`, less what had to go.
function fit(bar) {
    let state = FULL;
    let fits = measure(bar, state);
    for (const [side, change] of RUNGS) {
        const short = side === "left" ? !fits.left : side === "right" ? !fits.right : !fits.left || !fits.right;
        if (!short)
            continue;
        state = Object.assign({}, state, change);
        fits = measure(bar, state);
    }
    return Object.assign({}, state, {
        title: fits.title >= bar.titleLeast,
        fits: fits.left && fits.right
    });
}
