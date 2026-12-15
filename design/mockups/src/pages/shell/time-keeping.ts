// Time-keeping: countdowns, timers, alarms and the stopwatch in one pill in the bar. The pill opens a
// sheet that grows down out of the bar's corner as Counters' does: a type box that makes the right
// thing from plain words, quick chips, then one list in the order things ring. When one ends the
// sheet opens by itself with it on top, and the lock screen shows the same block.

import type { Words } from "../../lib/content.ts";
import { framedOn } from "../../site/framed.ts";
import { powerMoves } from "../../site/moves.ts";
import { doesntApply, type Move, nonEmpty, page, screen } from "../../site/page.ts";
import { liveTimeKeeping } from "./time-keeping-live.ts";
import {
  type Alarm,
  barWith,
  type Countdown,
  lapsBlock,
  LONG_NAME,
  lockRinging,
  menuResults,
  menuWith,
  NOW,
  onScreen,
  ringBlock,
  rowMenu,
  sheetBody,
  sheetBox,
  type Stopwatch,
  type Thing,
  THINGS,
  thingsList,
  type Timer,
  timePill,
  timerResult,
  typeBox,
} from "./time-keeping-parts.ts";

type Shown = "rest" | "lit" | "pressed" | "open" | "disabled" | "empty" | "error";

const byId = (id: number) => THINGS.find((each) => each.id === id)!;
const WATCH = byId(1) as Stopwatch;
const TIMER = byId(2) as Timer;
const TODAY = byId(3) as Alarm;
const WEEKDAYS = byId(4) as Alarm;
const VACATION = byId(6) as Countdown;
const PASTA = byId(9) as Timer;

/** The 15 min timer, rung 12 s ago at 14:44. */
const RANG: Timer = { ...TIMER, state: "ended", rang: NOW + 728 };
const RANG_NOW = NOW + 740;
/** The weekday alarm ringing at 7:30, 40 s ago. */
const WAKE: Alarm = { ...WEEKDAYS };
const RINGING_THINGS: readonly Thing[] = THINGS.map((each) => (each.id === RANG.id ? RANG : each));

/** The sheet's place for a menu: under the pointer on the second timer's row. */
const AT = { x: "calc(var(--space-s64) * 2)", y: "calc(var(--size-bar) + var(--space-s64) * 5 + var(--space-s16))" };

/** Twenty laps: the most kept, more than show. */
const LAPS: Stopwatch = { ...WATCH, laps: Array.from({ length: 20 }, (_, index) => 70 + ((index * 37) % 23) + index / 7) };

/** Many things: more rows than the sheet shows at once. */
const MANY: readonly Thing[] = [
  ...THINGS,
  ...["Tea", "Laundry", "Stand up", "Bread", "Call back"].map((name, index): Timer => ({ kind: "timer", id: 200 + index, name, total: 2400, state: "running", ends: NOW + 300 * (index + 3) })),
];

const opened = screen((things: readonly Thing[] = THINGS, options: Parameters<typeof sheetBody>[1] = {}) => onScreen({ things, content: sheetBody(things, options) }));

const typing = screen((typed: string, invalid = false) => onScreen({ content: sheetBody(THINGS, { box: { typed, lit: true, invalid } }) }));

const ringingOn = screen((things: readonly Thing[], id: number, since: number, now: number) => onScreen({ things, now, ringing: { id, since }, content: sheetBody(things, { now, ringing: { id, since } }) }));

const withMenu = screen((thing: Thing, current?: number) => onScreen({ content: sheetBody(THINGS, { list: { menuOpen: thing.id } }), over: { card: rowMenu(thing, current !== undefined ? { current } : {}), ...AT } }));

/** The lock at its own size, cut to the clock's digits and the ringing block under them. */
const lockScreen = screen((thing: Thing, since: number) => framedOn(lockRinging(thing, since), ".tk-lock-subject"));

const live = screen(() => liveTimeKeeping({ controls: true }));

/** A pill alone at the bar's right end. */
const pillOf = (things: readonly Thing[], options: Parameters<typeof timePill>[2] = {}, now = NOW) => barWith(timePill(things, now, options));

const ON = "the sheet";

const OPENS: Move = {
  name: "Opens",
  what: "The pill clicked, or one rings: the sheet grows down from the corner as Counters' does.",
  tracks: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "--reveal", from: 0, to: 1, duration: "long", curve: "emphasized_decel" }],
  reduced: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "opacity", from: 0, to: 1, duration: "short", curve: "emphasized_decel" }],
  back: "cuts",
  sample: () => opened(),
};

const CLOSES: Move = {
  name: "Closes",
  what: "The pill again, a click outside, Esc or Stop: it goes back up into the bar.",
  tracks: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "--reveal", from: 1, to: 0, duration: "medium", curve: "emphasized_accel" }],
  reduced: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "opacity", from: 1, to: 0, duration: "short", curve: "emphasized_accel" }],
  back: "cuts",
  sample: () => opened(),
};

const RINGS: Move = {
  name: "Rings",
  what: "At zero a capsule fills `primary` round the ringing one alone; the rest stay flat.",
  tracks: [{ part: "the capsule", on: "the pill", target: ".k-pill-capsule", property: "--fill", from: { color: "transparent" }, to: { color: "primary" }, duration: "short", curve: "standard" }],
  reduced: [{ part: "the capsule", on: "the pill", target: ".k-pill-capsule", property: "--fill", from: { color: "transparent" }, to: { color: "primary" }, duration: "instant", curve: "linear" }],
  back: "cuts",
  sample: () => pillOf(RINGING_THINGS, { ringing: { id: RANG.id, since: RANG.rang! } }, RANG_NOW),
};

function cell(state: Shown): HTMLElement {
  switch (state) {
    case "rest":
      return opened();
    case "lit":
      return opened(THINGS, { list: { current: 2 } });
    case "pressed":
      return onScreen({ pill: "pressed" });
    case "open":
      return withMenu(TIMER, 0);
    case "disabled":
      return opened([{ ...LAPS }], {});
    case "empty":
      return opened([], {});
    case "error":
      return typing("lunch", true);
  }
}

const NAME: Words = { short: "Tea", long: LONG_NAME };

export default page<Shown>({
  level: "shell",
  slug: "time-keeping",
  title: "Time-keeping",
  lede: "Countdowns, timers, alarms and the stopwatch in one bar pill, its sheet making each from plain words.",
  code: { qml: "TimeKeepingPill, TimeKeepingSheet", unbuilt: "QML: the lock screen's ringing block" },
  from: nonEmpty(["pill", "ring", "list", "field", "chip", "switch", "icon-button", "button", "menu", "prompt", "empty-state"]),
  stage: { live, hint: "type `pasta 10 min` and Enter; the buttons ring", daylight: true },
  variants: [
    { name: "The sheet", for: "the box, then stopwatch, Today, Later, Paused", sample: () => opened() },
    { name: "A timer's row", for: "its ring, when it rings, pause, remove", sample: () => listOnly([TIMER]) },
    { name: "A timer paused, ended", for: "dimmed ring; rang: restart", sample: () => listOnly([byId(7), PASTA]) },
    { name: "Alarms", for: "time on top, repeat under, a Switch", sample: () => listOnly([TODAY, WEEKDAYS, byId(8)]) },
    { name: "Countdowns", for: "left in `cold`; pinned, a pin; passed, dimmed", sample: () => listOnly([byId(5), VACATION, byId(10)]) },
    { name: "The stopwatch", for: "its laps under it, newest first", sample: () => listOnly([WATCH]) },
    { name: "The stopwatch, stopped", for: "reset and resume", sample: () => listOnly([{ kind: "stopwatch", id: 1, running: false, elapsed: 252.36, laps: WATCH.laps }]) },
    { name: "Twenty laps", for: "four show; the rest scroll", sample: () => listOnly([LAPS]) },
    { name: "A row's menu", for: "right-click: Rename, Remove", sample: () => withMenu(TIMER) },
    { name: "A countdown's menu", for: "Pin to the bar besides", sample: () => withMenu(byId(5)) },
  ],
  sizes: doesntApply("one size: the sheet `size.panel` wide, rows `size.row_two_line`."),
  groups: [
    {
      title: "The pill",
      rows: nonEmpty([
        { name: "A pinned countdown", for: "its name and days, in `cold`", sample: () => pillOf([VACATION]) },
        { name: "A timer running", for: "a ring and the time left", sample: () => pillOf([TIMER]) },
        { name: "An alarm today", for: "the `alarm` symbol, never the bell, and its time", sample: () => pillOf([TODAY]) },
        { name: "The stopwatch", for: "minutes and seconds, fixed width", sample: () => pillOf([WATCH]) },
        { name: "Several at once", for: "the first in full, the rest by symbol", sample: () => pillOf([TIMER, WATCH, TODAY, VACATION]) },
        { name: "A timer ended", for: "it alone in a `primary` capsule; the rest flat", sample: () => pillOf(RINGING_THINGS, { ringing: { id: RANG.id, since: RANG.rang! } }, RANG_NOW) },
        { name: "An alarm ringing", for: "its time, then the time since", sample: () => pillOf([WAKE, TIMER], { ringing: { id: WAKE.id, since: NOW - 40 } }) },
        { name: "Nothing", for: "nothing pinned, running or today: no pill", sample: () => barWith(null) },
      ]),
    },
    {
      title: "Making one",
      rows: nonEmpty([
        { name: "Empty", for: "the examples; the quick chips", sample: () => boxOnly("") },
        { name: "A timer", for: "its length and when it rings", sample: () => boxOnly("pasta 10 min") },
        { name: "An alarm", for: "its repeat and its first day", sample: () => boxOnly("7:30 weekdays") },
        { name: "An alarm on a day", for: "the day it rings", sample: () => boxOnly("friday 17:00") },
        { name: "A countdown", for: "its name, date and days", sample: () => boxOnly("vacation 30 jan") },
        { name: "The stopwatch", for: "Enter starts it", sample: () => boxOnly("stopwatch") },
        { name: "Can't read it", for: "after Enter: `Invalid`, the examples", sample: () => boxOnly("lunch", true) },
      ]),
    },
    {
      title: "Ringing",
      rows: nonEmpty([
        { name: "A timer ended", for: "+1 min, +5 min, Restart, Stop", sample: () => ringingOn(RINGING_THINGS, RANG.id, RANG.rang!, RANG_NOW) },
        { name: "An alarm ringing", for: "Snooze, Stop", sample: () => ringingOn(THINGS, WAKE.id, NOW - 40, NOW) },
        { name: "The block alone", for: "symbol, name, time since, actions", sample: () => sheetBox(ringBlock(RANG, 12)) },
      ]),
    },
    {
      title: "The lock screen",
      rows: nonEmpty([
        { name: "A timer ended", for: "on glass under the clock: Stop alone", sample: () => lockScreen(RANG, 12) },
        { name: "An alarm ringing", for: "Snooze and Stop, without unlocking", sample: () => lockScreen(WAKE, 40) },
      ]),
    },
    {
      title: "The Command menu",
      rows: nonEmpty([
        { name: "timer 10 min", for: "the reading; Enter starts it", sample: () => menuWith("timer 10 min", menuResults("timer 10 min")) },
        { name: "alarm 7:30", for: "the reading; Enter sets it", sample: () => menuWith("alarm 7:30", menuResults("alarm 7:30")) },
        { name: "A running timer", for: "found by name: Pause, Stop, Remove", sample: () => menuWith("15 min", [timerResult(TIMER)]) },
      ]),
    },
  ],
  states: {
    shown: ["rest", "lit", "pressed", "open", "disabled", "empty", "error"],
    absent: {
      selected: "nothing is picked; the keyboard's row is lit",
      loading: "the things are read before the pill shows",
    },
    rows: [{ name: "The sheet", cell }],
    looks: {
      rest: "the pill at rest while it is open; the rows",
      lit: "the keyboard's row on `secondary_container`",
      pressed: "the pill pressed",
      open: "a row's menu at the pointer",
      disabled: "twenty laps: Lap dimmed",
      empty: "nothing: the empty state, the chips",
      error: "Enter on words it can't read: `Invalid`",
    },
  },
  focus: doesntApply("no line of its own: the List's well, the Field, the Menu and the Switch light theirs."),
  content: {
    text: [
      { name: "A timer's name", words: NAME, sample: (words: string) => listOnly([{ ...TIMER, name: words }]) },
      { name: "A countdown's name", words: { short: "Vacation", long: LONG_NAME }, sample: (words: string) => pillOf([{ ...VACATION, name: words }]) },
    ],
    missingPicture: doesntApply("its symbols are fixed; it shows no picture."),
    counts: [
      { name: "None", for: "no pill; the sheet's empty state", sample: () => opened([], {}) },
      { name: "One", for: "one row; the sheet as tall as it", sample: () => opened([TIMER], {}) },
      { name: "Many", for: "seven rows show; the list scrolls", sample: () => opened(MANY, { list: { down: 0.4 } }) },
    ],
  },
  motion: {
    arrives: [OPENS],
    leaves: [CLOSES],
    between: [RINGS, ...powerMoves(() => opened(THINGS, { list: { current: 2 } }))],
  },
  keyboard: {
    keys: [
      { keys: ["Enter"], does: "in the box: makes what it read, or shows why not" },
      { keys: ["Tab", "Shift+Tab"], does: "the block's buttons, the box, the chips, the list" },
      { keys: ["↑", "↓", "j", "k"], does: "the rows, round" },
      { keys: ["Home", "End"], does: "the first row, the last" },
      { keys: ["Page Up", "Page Down"], does: "the rows a list's height at a time" },
      { keys: ["Space", "Enter"], does: "a row's main thing: an alarm's Switch, a timer's or the stopwatch's pause, resume or restart" },
      { keys: ["Menu", "Shift+F10"], does: "the row's menu, under it" },
      { keys: ["Esc"], does: "closes the menu, then the sheet; stops a ring" },
    ],
    order: "The ringing block's buttons, the box, the chips, the list as one stop; Tab past the rows' buttons.",
    lands: "Opening from the pill, in the box; opening by itself, nowhere: the keyboard stays in its window.",
  },
  measures: {
    samples: nonEmpty([
      { name: "A timer's row", for: "ring, words, value, buttons", sample: () => listOnly([TIMER]) },
      { name: "The laps", for: "under the title, `size.row_compact` each", sample: () => sheetBox(lapsBlock(WATCH.laps)!) },
      { name: "The type box", for: "Field, Note, chips", sample: () => boxOnly("") },
      { name: "The ringing block", for: "head, time since, buttons", sample: () => sheetBox(ringBlock(RANG, 12)) },
      { name: "The pill", for: "a ring and its time", sample: () => pillOf([TIMER]) },
    ]),
    measures: [
      { part: "Sheet width", token: "size-panel" },
      { part: "Sheet inside", token: "space-s8" },
      { part: "Box, block and list apart", token: "space-s12" },
      { part: "Row", token: "size-row_two_line" },
      { part: "Ring in a row", token: "size-control_md" },
      { part: "Ring in the pill", token: "icon-s16" },
      { part: "Ring's stroke", token: "stroke-thin" },
      { part: "A lap", token: "size-row_compact" },
      { part: "Time since", token: "type-hero_number-size" },
      { part: "Chips apart", token: "space-s8" },
    ],
    reflow: doesntApply("it keeps the corner and `size.panel` on every screen; past seven rows the list scrolls."),
  },
});

/** Rows alone on the sheet's surface, as the list draws them. */
function listOnly(things: readonly Thing[]): HTMLElement {
  return sheetBox(thingsList(things, NOW));
}

/** The type box alone at the sheet's width, the keyboard in it. */
function boxOnly(typed: string, invalid = false): HTMLElement {
  return sheetBox(typeBox({ typed, lit: true, invalid }));
}
