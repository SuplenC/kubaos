// Time-keeping, as the shell is to draw it: the bar's pill for the countdowns, timers, alarms and
// the stopwatch, the sheet that grows down out of the bar's corner as Counters' does (its type box,
// quick chips and one list in the order things ring), each kind's row, a row's right-click menu,
// the ringing block on top of the sheet and on the lock screen, and the Command menu's rows. This
// file is no page. The data is the sketches' moment: Wednesday 9 December 2026, 14:32.

import "./time-keeping.css";
import { button } from "../../lib/button.ts";
import { chip } from "../../lib/chip.ts";
import { type Shown, stateOptions } from "../../lib/control.ts";
import { emptyState } from "../../lib/empty-state.ts";
import { field, note, setInvalid, setValue } from "../../lib/field.ts";
import { iconButton } from "../../lib/icon-button.ts";
import { iconTile } from "../../lib/icon-tile.ts";
import { divider, fill, filling, row, stack } from "../../lib/layout.ts";
import { menuMeasures } from "../../lib/list-detail.ts";
import { flush, listLabel, listRow, listRows, scrolled, well } from "../../lib/list.ts";
import { glass } from "../../lib/glass.ts";
import { type MenuEntry, menu } from "../../lib/menu.ts";
import { capsule, makePill, paired, type Pill } from "../../lib/pill.ts";
import { declare } from "../../lib/probe.ts";
import { prompt } from "../../lib/prompt.ts";
import { ring } from "../../lib/ring.ts";
import { hang, screen, sheet } from "../../lib/sheet.ts";
import { clamped, text } from "../../lib/text.ts";
import { popover } from "../../lib/tooltip.ts";
import { commandMenu, type Result } from "../../lib/list-detail.ts";
import { barButtons } from "../templates/panels.ts";
import { kickerFor, still } from "../templates/locks.ts";
import { glyph, wallpaper } from "./bar-parts.ts";

// ---------------------------------------------------------------- the moment --

/** The sketches' moment, in seconds since the day began: 14:32 on Wednesday 9 December 2026. */
export const NOW = (14 * 60 + 32) * 60;

/** The day `offset` days from the sketches', at midnight. */
function dayOf(offset: number): Date {
  return new Date(2026, 11, 9 + offset);
}

const DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const DAY_NAMES = ["Sundays", "Mondays", "Tuesdays", "Wednesdays", "Thursdays", "Fridays", "Saturdays"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** A date as the rows write it: Thu 10 Dec. */
export function dateWords(date: Date): string {
  return `${DAYS[date.getDay()]} ${date.getDate()} ${MONTHS[date.getMonth()]}`;
}

/** Seconds of the day as a clock reads: 7:30, 14:44. */
export function clockWords(seconds: number): string {
  const minutes = Math.floor((((seconds % 86400) + 86400) % 86400) / 60);
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
}

/** Seconds left as a timer writes them: 12:08, 1:02:15. */
export function leftWords(seconds: number): string {
  const whole = Math.max(0, Math.ceil(seconds));
  const h = Math.floor(whole / 3600);
  const m = Math.floor((whole % 3600) / 60);
  const s = whole % 60;
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}` : `${m}:${String(s).padStart(2, "0")}`;
}

/** The time since a ring: +0:12. */
export function sinceWords(seconds: number): string {
  return `+${leftWords(Math.max(0, Math.floor(seconds)))}`;
}

/** A stopwatch's time to the hundredth: 4:12.36; `short`, minutes and seconds alone, the pill's. */
export function watchWords(seconds: number, short = false): string {
  const whole = Math.floor(seconds);
  const base = leftWords(whole);
  if (short) return base;
  return `${base}.${String(Math.min(99, Math.round((seconds - whole) * 100))).padStart(2, "0")}`;
}

// ---------------------------------------------------------------- the things --

export interface Timer {
  readonly kind: "timer";
  readonly id: number;
  readonly name: string;
  /** Its length, in seconds. */
  readonly total: number;
  readonly state: "running" | "paused" | "ended";
  /** Running: the second of the day it rings. */
  readonly ends?: number;
  /** Paused: the seconds left. */
  readonly left?: number;
  /** Ended: the second of the day it rang. */
  readonly rang?: number;
}

export interface Alarm {
  readonly kind: "alarm";
  readonly id: number;
  /** A name typed with it; with none, its time is its name. */
  readonly name?: string;
  /** Its time, in seconds of the day. */
  readonly at: number;
  /** The weekdays it repeats on, Sunday 0; none for one day only. */
  readonly days?: readonly number[];
  /** The day a one-off rings, days from today. */
  readonly on_day?: number;
  readonly on: boolean;
  /** Snoozed: the second of the day it rings again. */
  readonly snoozed?: number;
}

export interface Countdown {
  readonly kind: "countdown";
  readonly id: number;
  readonly name: string;
  /** Days from today. */
  readonly day: number;
  /** A time of that day, in seconds, or none: the whole day. */
  readonly at?: number;
  readonly pinned: boolean;
}

export interface Stopwatch {
  readonly kind: "stopwatch";
  readonly id: number;
  readonly running: boolean;
  /** Running: the second of the day it would read 0 at. */
  readonly from?: number;
  /** Stopped: its time. */
  readonly elapsed?: number;
  /** Each lap's length, oldest first. */
  readonly laps: readonly number[];
}

export type Thing = Timer | Alarm | Countdown | Stopwatch;

/** What is ringing: which thing, and since when, in seconds of the day. */
export interface Ringing {
  readonly id: number;
  readonly since: number;
}

/** The most laps kept. */
export const MOST_LAPS = 20;

/** Snooze's length in minutes, Settings › Date & time's default. */
export const SNOOZE = 10;

/** The sketches' things: two countdowns and a passed one, three timers, three alarms, the stopwatch. */
export const THINGS: readonly Thing[] = [
  { kind: "stopwatch", id: 1, running: true, from: NOW - 252.36, laps: [78.77, 86.02, 81.4] },
  { kind: "timer", id: 2, name: "15 min timer", total: 900, state: "running", ends: NOW + 728 },
  { kind: "alarm", id: 3, at: 16 * 3600, on_day: 0, on: true },
  { kind: "alarm", id: 4, at: 7.5 * 3600, days: [1, 2, 3, 4, 5], on: true },
  { kind: "countdown", id: 5, name: "Release", day: 2, at: 17 * 3600, pinned: false },
  { kind: "countdown", id: 6, name: "Vacation", day: 52, pinned: true },
  { kind: "timer", id: 7, name: "1 h timer", total: 3600, state: "paused", left: 2300 },
  { kind: "alarm", id: 8, at: 6.75 * 3600, days: [6], on: false },
  { kind: "timer", id: 9, name: "Pasta", total: 600, state: "ended", rang: NOW - 720 },
  { kind: "countdown", id: 10, name: "Launch party", day: -2, pinned: false },
];

/** A name long enough to be cut. */
export const LONG_NAME = "The sourdough's second rise before it goes in the oven";

// ---------------------------------------------------------------- reading them --

/** When an alarm next rings, from `now`: days from today and its second of that day; none while off. */
export function nextRing(alarm: Alarm, now: number): { day: number; at: number } | null {
  if (!alarm.on) return null;
  if (alarm.snoozed !== undefined) return { day: 0, at: alarm.snoozed };
  if (alarm.days) {
    for (let ahead = 0; ahead < 8; ahead++) {
      const weekday = dayOf(ahead).getDay();
      if (alarm.days.includes(weekday) && (ahead > 0 || alarm.at > now)) return { day: ahead, at: alarm.at };
    }
    return null;
  }
  return { day: alarm.on_day ?? 0, at: alarm.at };
}

/** An alarm's repeat in words: Weekdays, Weekends, Every day, Saturdays; none for a one-off. */
export function repeatWords(days: readonly number[] | undefined): string | undefined {
  if (!days) return undefined;
  const key = [...days].sort().join("");
  if (key === "12345") return "Weekdays";
  if (key === "06") return "Weekends";
  if (key === "0123456") return "Every day";
  return days.map((each) => DAY_NAMES[each]!).join(", ");
}

/** The day `offset` from today, in words: Today, Tomorrow, Thu 10 Dec. */
function dayWords(offset: number): string {
  if (offset === 0) return "Today";
  if (offset === 1) return "Tomorrow";
  return dateWords(dayOf(offset));
}

/** The seconds from `now` to a countdown's moment; below zero once passed. */
export function countdownLeft(countdown: Countdown, now: number): number {
  return countdown.day * 86400 + (countdown.at ?? 0) - now;
}

/** What a countdown has left, as its row and the pill say it: 52 d, 2 d 2 h, 5 h 12 min. */
export function countdownWords(countdown: Countdown, now: number): string {
  const left = countdownLeft(countdown, now);
  if (left <= 0) return "0 d";
  if (countdown.at === undefined) return `${Math.max(1, countdown.day)} d`;
  const days = Math.floor(left / 86400);
  const hours = Math.floor((left % 86400) / 3600);
  if (days > 0) return `${days} d ${hours} h`;
  return `${hours} h ${Math.floor((left % 3600) / 60)} min`;
}

/** A timer's seconds left at `now`. */
export function timerLeft(timer: Timer, now: number): number {
  if (timer.state === "running") return Math.max(0, (timer.ends ?? now) - now);
  if (timer.state === "paused") return timer.left ?? 0;
  return 0;
}

/** A stopwatch's time at `now`. */
export function watchTime(watch: Stopwatch, now: number): number {
  return watch.running ? now - (watch.from ?? now) : (watch.elapsed ?? 0);
}

/** Whether `thing` holds a place in the bar's pill: pinned, running, or set for today. */
function inPill(thing: Thing, now: number): boolean {
  switch (thing.kind) {
    case "timer":
      return thing.state === "running";
    case "stopwatch":
      return thing.running;
    case "alarm":
      return nextRing(thing, now)?.day === 0;
    case "countdown":
      return thing.pinned && countdownLeft(thing, now) > 0;
  }
}

/** The pill's order: timer, stopwatch, alarm today, countdown; timers by when they ring. */
const PILL_ORDER: Record<Thing["kind"], number> = { timer: 0, stopwatch: 1, alarm: 2, countdown: 3 };

export function pillOrder(things: readonly Thing[], now: number): Thing[] {
  const when = (thing: Thing) => (thing.kind === "timer" ? (thing.ends ?? 0) : thing.kind === "alarm" ? (nextRing(thing, now)?.at ?? 0) : 0);
  return things.filter((each) => inPill(each, now)).sort((a, b) => PILL_ORDER[a.kind] - PILL_ORDER[b.kind] || when(a) - when(b));
}

/** The list's groups, in the order things ring: the stopwatch, then Today, Later and Paused. */
export interface Groups {
  readonly stopwatch: Stopwatch | null;
  readonly today: readonly Thing[];
  readonly later: readonly Thing[];
  readonly paused: readonly Thing[];
}

export function groups(things: readonly Thing[], now: number): Groups {
  const today: { thing: Thing; at: number }[] = [];
  const rang: Thing[] = [];
  const later: { thing: Thing; at: number }[] = [];
  const passed: Thing[] = [];
  const paused: Thing[] = [];
  let stopwatch: Stopwatch | null = null;
  for (const thing of things) {
    if (thing.kind === "stopwatch") {
      if (thing.running || watchTime(thing, now) > 0) stopwatch = thing;
    } else if (thing.kind === "timer") {
      if (thing.state === "running") today.push({ thing, at: thing.ends ?? now });
      else if (thing.state === "paused") paused.push(thing);
      else rang.push(thing);
    } else if (thing.kind === "alarm") {
      const next = nextRing(thing, now);
      if (!next) paused.push(thing);
      else (next.day === 0 ? today : later).push({ thing, at: next.day * 86400 + next.at });
    } else {
      const left = countdownLeft(thing, now);
      if (left <= 0) passed.push(thing);
      else (left < 86400 - now + NOW && thing.day === 0 ? today : later).push({ thing, at: now + left });
    }
  }
  const byTime = (a: { at: number }, b: { at: number }) => a.at - b.at;
  return {
    stopwatch,
    today: [...today.sort(byTime).map((each) => each.thing), ...rang],
    later: [...later.sort(byTime).map((each) => each.thing), ...passed],
    paused,
  };
}

// ---------------------------------------------------------------- the type box --

/** What the type box read from what is typed. */
export type Reading =
  | { readonly kind: "timer"; readonly name: string; readonly seconds: number; readonly length: string }
  | { readonly kind: "alarm"; readonly name?: string; readonly at: number; readonly days?: readonly number[]; readonly on_day?: number }
  | { readonly kind: "countdown"; readonly name: string; readonly day: number; readonly at?: number }
  | { readonly kind: "stopwatch" };

const UNITS: readonly [RegExp, number, string][] = [
  [/^(h|hr|hrs|hour|hours)$/, 3600, "h"],
  [/^(m|min|mins|minute|minutes)$/, 60, "min"],
  [/^(s|sec|secs|second|seconds)$/, 1, "s"],
];

const WEEKDAY_WORDS = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const MONTH_WORDS = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

/** `words` with its first letter upper-cased: a name as typed. */
function named(words: string): string {
  const trimmed = words.trim().replace(/\s+/g, " ");
  return trimmed.charAt(0).toUpperCase() + trimmed.slice(1);
}

/** A time in `words` that has a colon or a meridiem, as seconds of the day, and the words without it. */
function timeIn(words: string): { at: number; rest: string } | null {
  const found = words.match(/\b(\d{1,2})(?::(\d{2}))?\s*(am|pm)\b|\b(\d{1,2}):(\d{2})\b/);
  if (!found) return null;
  let hours = Number(found[1] ?? found[4]);
  const minutes = Number(found[2] ?? found[5] ?? 0);
  if (found[3] === "pm" && hours < 12) hours += 12;
  if (found[3] === "am" && hours === 12) hours = 0;
  if (hours > 23 || minutes > 59) return null;
  return { at: hours * 3600 + minutes * 60, rest: (words.slice(0, found.index) + " " + words.slice((found.index ?? 0) + found[0].length)).replace(/\bat\b/, " ") };
}

/** A date in `words` (30 jan, jan 30), as days from today, and the words without it. */
function dateIn(words: string): { day: number; rest: string } | null {
  const months = MONTH_WORDS.join("|");
  const found = words.match(new RegExp(`\\b(\\d{1,2})(?:st|nd|rd|th)?\\s+(${months})[a-z]*\\b|\\b(${months})[a-z]*\\s+(\\d{1,2})(?:st|nd|rd|th)?\\b`));
  if (!found) return null;
  const date = Number(found[1] ?? found[4]);
  const month = MONTH_WORDS.indexOf((found[2] ?? found[3])!);
  let target = new Date(2026, month, date);
  if (target.getMonth() !== month) return null;
  if (target < dayOf(0)) target = new Date(2027, month, date);
  const day = Math.round((target.getTime() - dayOf(0).getTime()) / 86400000);
  return { day, rest: words.slice(0, found.index) + " " + words.slice((found.index ?? 0) + found[0].length) };
}

/** The repeat or the day in `words`: weekdays, weekends, every day, a weekday's name, today, tomorrow. */
function daysIn(words: string): { days?: number[]; on_day?: number; rest: string } {
  const take = (pattern: RegExp) => words.replace(pattern, " ");
  if (/\bweekdays?\b/.test(words)) return { days: [1, 2, 3, 4, 5], rest: take(/\bweekdays?\b/) };
  if (/\bweekends?\b/.test(words)) return { days: [0, 6], rest: take(/\bweekends?\b/) };
  if (/\b(every ?day|daily)\b/.test(words)) return { days: [0, 1, 2, 3, 4, 5, 6], rest: take(/\b(every ?day|daily)\b/) };
  if (/\btomorrow\b/.test(words)) return { on_day: 1, rest: take(/\btomorrow\b/) };
  if (/\btoday\b/.test(words)) return { on_day: 0, rest: take(/\btoday\b/) };
  const weekday = words.match(/\b(every\s+)?(sun|mon|tue|wed|thu|fri|sat)[a-z]*\b/);
  if (weekday) {
    const index = WEEKDAY_WORDS.indexOf(weekday[2]!);
    const rest = words.slice(0, weekday.index) + " " + words.slice((weekday.index ?? 0) + weekday[0].length);
    if (weekday[1] || weekday[0].endsWith("s")) return { days: [index], rest };
    return { on_day: (index - dayOf(0).getDay() + 7) % 7 || 7, rest };
  }
  return { rest: words };
}

/**
 * What `typed` makes, read as the type box reads it, a stand-in for the reader `kubaos-clock` is to
 * have: a date makes a countdown, a time an alarm, a length a timer, "stopwatch" the stopwatch.
 * Null where it reads nothing.
 */
export function readTyped(typed: string, now = NOW): Reading | null {
  const words = typed.toLowerCase().trim().replace(/\s+/g, " ");
  if (!words) return null;
  if (words === "stopwatch") return { kind: "stopwatch" };
  const date = dateIn(words);
  if (date) {
    const time = timeIn(date.rest);
    const name = (time ? time.rest : date.rest).trim();
    if (date.day === 0 && (time?.at ?? 86400) <= now) return null;
    return { kind: "countdown", name: name ? named(name) : "Countdown", day: date.day, ...(time ? { at: time.at } : {}) };
  }
  const time = timeIn(words);
  if (time) {
    const days = daysIn(time.rest);
    const name = days.rest.trim();
    const on_day = days.days ? undefined : (days.on_day ?? (time.at > now ? 0 : 1));
    return { kind: "alarm", ...(name ? { name: named(name) } : {}), at: time.at, ...(days.days ? { days: days.days } : {}), ...(on_day !== undefined ? { on_day } : {}) };
  }
  const length = words.match(/^(.*?)\s*((?:\d+\s*[a-z]+\s*)+)$/);
  if (!length) return null;
  let seconds = 0;
  const parts: string[] = [];
  for (const piece of length[2]!.matchAll(/(\d+)\s*([a-z]+)/g)) {
    const unit = UNITS.find(([pattern]) => pattern.test(piece[2]!));
    if (!unit) return null;
    seconds += Number(piece[1]) * unit[1];
    parts.push(`${Number(piece[1])} ${unit[2]}`);
  }
  if (seconds <= 0 || seconds > 24 * 3600) return null;
  const said = parts.join(" ");
  const name = length[1]!.trim();
  return { kind: "timer", name: name ? named(name) : `${said} timer`, seconds, length: said };
}

/** The phrases the type box reads, as its Note offers them. */
export const EXAMPLES = ["10 min", "7:30 weekdays", "vacation 30 jan", "stopwatch"];

/** "Try …", the examples. */
export const TRY = `Try “${EXAMPLES.slice(0, -1).join("”, “")}” or “${EXAMPLES.at(-1)}”`;

/** What the Note says the box read, and when it rings. */
export function readingWords(reading: Reading, now = NOW): string {
  switch (reading.kind) {
    case "stopwatch":
      return "Stopwatch. Enter starts it";
    case "timer": {
      const rings = clockWords(now + reading.seconds);
      return reading.name === `${reading.length} timer` ? `Timer, ${reading.length}. Rings at ${rings}` : `Timer “${reading.name}”, ${reading.length}. Rings at ${rings}`;
    }
    case "alarm": {
      const at = clockWords(reading.at);
      const name = reading.name ? ` “${reading.name}”` : "";
      if (reading.days) {
        const next = nextRing({ kind: "alarm", id: 0, at: reading.at, days: reading.days, on: true }, now)!;
        return `Alarm${name} at ${at}, ${repeatWords(reading.days)!.toLowerCase()}. First: ${dateWords(dayOf(next.day))}`;
      }
      const day = reading.on_day ?? 0;
      return `Alarm${name} at ${at}, ${day === 0 ? "today" : day === 1 ? `tomorrow, ${dateWords(dayOf(1))}` : dateWords(dayOf(day))}`;
    }
    case "countdown": {
      const days = reading.day;
      return `Countdown “${reading.name}” to ${dateWords(dayOf(days))}: ${days} ${days === 1 ? "day" : "days"}`;
    }
  }
}

/** The Note's words while the box can be taken: what it read, or the examples. */
export function noteFor(typed: string, now = NOW): string {
  const read = readTyped(typed, now);
  return read ? readingWords(read, now) : TRY;
}

// ---------------------------------------------------------------- the pill --

/** A time that ticks, in tabular figures, so the pill keeps its width as it turns. */
function figures(words: string, style: "button_small" | "mono_large" | "hero_number", color: string): HTMLElement {
  const made = text(words, style, color);
  made.classList.add("tk-figures");
  return made;
}

/** A thing's symbol. */
export function symbolOf(thing: Thing): string {
  return thing.kind === "timer" ? "timer" : thing.kind === "alarm" ? "alarm" : thing.kind === "countdown" ? "hourglass_top" : "stopwatch";
}

/** The colour role a thing's symbol takes in the pill: a countdown's is cold. */
function inkOf(thing: Thing): string {
  return thing.kind === "countdown" ? "cold" : "on_surface";
}

/** A name in the pill, no wider than `size.bar_label`: past it, it ends in an ellipsis. */
function barName(name: string, color: string): HTMLElement {
  const made = declare(clamped(name, "button_small", color), { variable: true });
  made.classList.add("tk-bar-name");
  return made;
}

/** A thing in full in the pill: a ring or a symbol and its value; a countdown its name and days. */
function full(thing: Thing, now: number): Element {
  switch (thing.kind) {
    case "timer": {
      const left = timerLeft(thing, now);
      const made = ring({ size: "pill", left: left / thing.total });
      made.element.classList.add("tk-ring");
      return paired(made.element, figures(leftWords(left), "button_small", "on_surface"));
    }
    case "stopwatch":
      return paired(glyph("stopwatch", "on_surface"), figures(watchWords(watchTime(thing, now), true), "button_small", "on_surface"));
    case "alarm":
      return paired(glyph("alarm", "on_surface"), figures(clockWords(nextRing(thing, now)?.at ?? thing.at), "button_small", "on_surface"));
    case "countdown":
      return paired(barName(thing.name, "cold"), text(countdownWords(thing, now), "button_small", "cold"));
  }
}

/** The ringing one in the capsule: its symbol and the time since; an alarm its time first. */
function ringingFull(thing: Thing, since: number): Element {
  const words = thing.kind === "alarm" ? `${clockWords(thing.snoozed ?? thing.at)} ${sinceWords(since)}` : sinceWords(since);
  return capsule("ringing", glyph(symbolOf(thing), "on_primary"), figures(words, "button_small", "on_primary"));
}

/** The pill's content: the first in full, the rest by their symbols; the ringing one first, in its capsule. */
export function pillContent(things: readonly Thing[], now: number, ringing: Ringing | null = null): Element[] {
  const rung = ringing ? things.find((each) => each.id === ringing.id) : undefined;
  const ordered = pillOrder(things, now).filter((each) => each !== rung);
  const parts: Element[] = [];
  if (rung && ringing) parts.push(ringingFull(rung, now - ringing.since));
  ordered.forEach((thing, index) => {
    if (index === 0 && !rung) parts.push(full(thing, now));
    else parts.push(glyph(symbolOf(thing), inkOf(thing)));
  });
  return parts;
}

/** The pill: gone with nothing in it; while one rings, it alone in a `primary` capsule, the rest flat beside it. */
export function timePill(things: readonly Thing[], now = NOW, options: { ringing?: Ringing | null; state?: Shown } = {}): HTMLElement {
  return timePillMade(things, now, options).element;
}

export function timePillMade(things: readonly Thing[], now: number, options: { ringing?: Ringing | null; state?: Shown } = {}): Pill {
  const ringing = options.ringing ?? null;
  const made = makePill({ content: pillContent(things, now, ringing), lone: false, interactive: true, opens: true, tooltip: "Timers and alarms", ...stateOptions(options.state ?? "rest") });
  made.element.classList.add("tk-pill");
  made.element.hidden = made.element.querySelector(".k-pill-clip > *")?.childElementCount === 0;
  return made;
}

/** The bar's right end with `pill` before the twins' buttons, on a strip of wallpaper. */
export function barWith(pill: HTMLElement | null): HTMLElement {
  const room = screen({ width: CORNER, height: "var(--size-bar)", wallpaper, bar: [...(pill ? [pill] : []), ...barButtons(false)] });
  room.element.classList.add("tk-strip");
  return room.element;
}

// ---------------------------------------------------------------- rows --

export interface RowHooks {
  readonly onPause?: () => void;
  readonly onResume?: () => void;
  readonly onRestart?: () => void;
  readonly onRemove?: () => void;
  readonly onSwitch?: (on: boolean) => void;
  readonly onLap?: () => void;
  readonly onReset?: () => void;
}

/** A small button at a row's end whose press is its own, not the row's. */
function own(made: HTMLButtonElement, does: (() => void) | undefined): HTMLButtonElement {
  made.addEventListener("click", (event) => {
    event.stopPropagation();
    does?.();
  });
  made.addEventListener("dblclick", (event) => event.stopPropagation());
  return made;
}

/** The value at a row's end, in `mono_large`'s tabular figures. */
function value(words: string, color = "on_surface"): HTMLElement {
  const made = figures(words, "mono_large", color);
  made.classList.add("tk-value");
  return made;
}

/** A two-line row on its md tile, its value and controls at its end. */
function thingRow(spec: Parameters<typeof listRow>[0], ends: readonly Element[], current: boolean): HTMLElement {
  const made = listRow({ ...spec, tile: true }, current);
  made.classList.add("tk-row");
  (made.firstElementChild as HTMLElement).append(...ends);
  return made;
}

/** A timer's row: its ring in the tile's place, when it rings, the time left, pause or resume, remove. */
export function timerRow(timer: Timer, now: number, hooks: RowHooks = {}, current = false): HTMLElement {
  const left = timerLeft(timer, now);
  const subtitle = timer.state === "running" ? `Rings at ${clockWords(timer.ends ?? now)}` : timer.state === "paused" ? "Paused" : `Rang at ${clockWords(timer.rang ?? now)}`;
  const toggle =
    timer.state === "running"
      ? own(iconButton({ icon: "pause", label: "Pause", kind: "Tonal", size: "Sm" }), hooks.onPause)
      : timer.state === "paused"
        ? own(iconButton({ icon: "play_arrow", label: "Resume", kind: "Filled", size: "Sm" }), hooks.onResume)
        : own(iconButton({ icon: "restart_alt", label: "Restart", kind: "Filled", size: "Sm" }), hooks.onRestart);
  const remove = own(iconButton({ icon: "close", label: "Remove", kind: "Text", size: "Sm" }), hooks.onRemove);
  const made = thingRow({ title: timer.name, named: true, subtitle, icon: "timer" }, [value(leftWords(left), timer.state === "ended" ? "on_surface_variant" : "on_surface"), row("s8", "centre", toggle, remove)], current);
  const shown = ring({ size: "lead", left: left / timer.total, state: timer.state });
  shown.element.classList.add("k-list-lead");
  made.querySelector(".k-list-lead")?.replaceWith(shown.element);
  if (timer.state === "running") shown.run(left * 1000, timer.total * 1000);
  made.dataset.thing = String(timer.id);
  return made;
}

/** An alarm's row: its time the title, the repeat under it, a Switch at its end. */
export function alarmRow(alarm: Alarm, now: number, hooks: RowHooks = {}, current = false): HTMLElement {
  const repeat = repeatWords(alarm.days);
  const next = nextRing(alarm, now);
  const when = alarm.snoozed !== undefined ? `Snoozed until ${clockWords(alarm.snoozed)}` : !alarm.on ? `Off · ${repeat ?? dayWords(alarm.on_day ?? 0)}` : repeat ? `${repeat} · next ${(next?.day ?? 0) === 0 ? "today" : dateWords(dayOf(next?.day ?? 0))}` : dayWords(alarm.on_day ?? 0);
  const subtitle = alarm.name ? `${alarm.name} · ${when}` : when;
  const made = thingRow({ title: clockWords(alarm.at), subtitle, ...(repeat ? { subtitleIcon: "repeat" } : {}), icon: "alarm", toggle: alarm.on }, [], current);
  // The row is the control: a click anywhere on it turns the Switch, as Settings' rows do.
  made.addEventListener("click", () => hooks.onSwitch?.(!alarm.on));
  made.dataset.thing = String(alarm.id);
  return made;
}

/** A countdown's row: its name, its date, what is left in `cold`; pinned, a pin; passed, dimmed. */
export function countdownRow(countdown: Countdown, now: number, current = false): HTMLElement {
  const passed = countdownLeft(countdown, now) <= 0;
  const date = `${dateWords(dayOf(countdown.day))}${countdown.at !== undefined ? `, ${clockWords(countdown.at)}` : ""}${passed ? " · passed" : ""}`;
  const made = thingRow({ title: countdown.name, named: true, subtitle: date, ...(countdown.pinned ? { subtitleIcon: "push_pin" } : {}), icon: "hourglass_top" }, [value(countdownWords(countdown, now), passed ? "on_surface_variant" : "cold")], current);
  made.toggleAttribute("data-passed", passed);
  made.dataset.thing = String(countdown.id);
  return made;
}

/** The stopwatch's row: its time, lap and pause; stopped, reset and resume. Its laps go under it. */
export function stopwatchRow(watch: Stopwatch, now: number, hooks: RowHooks = {}, current = false): HTMLElement {
  const buttons = watch.running
    ? [own(iconButton({ icon: "flag", label: "Lap", kind: "Tonal", size: "Sm", disabled: watch.laps.length >= MOST_LAPS }), hooks.onLap), own(iconButton({ icon: "pause", label: "Pause", kind: "Tonal", size: "Sm" }), hooks.onPause)]
    : [own(iconButton({ icon: "restart_alt", label: "Reset", kind: "Tonal", size: "Sm" }), hooks.onReset), own(iconButton({ icon: "play_arrow", label: "Resume", kind: "Filled", size: "Sm" }), hooks.onResume)];
  const made = thingRow({ title: "Stopwatch", subtitle: watch.running ? "Running" : "Stopped", icon: "stopwatch" }, [value(watchWords(watchTime(watch, now))), row("s8", "centre", ...buttons)], current);
  made.dataset.thing = String(watch.id);
  return made;
}

/** The laps shown before the rest scroll. */
export const LAPS_SHOWN = 4;

/** The laps under the stopwatch's row, newest first, the fastest and the slowest marked. */
export function lapsBlock(laps: readonly number[]): HTMLElement | null {
  if (laps.length === 0) return null;
  const fastest = laps.length > 1 ? Math.min(...laps) : -1;
  const slowest = laps.length > 1 ? Math.max(...laps) : -1;
  const lines = laps
    .map((lap, index) => {
      const mark = lap === fastest ? "Fastest" : lap === slowest ? "Slowest" : "";
      const line = row("s12", "centre", text(`Lap ${index + 1}`, "small", "on_surface_variant"), fill(), ...(mark ? [text(mark, "small", "on_surface_variant")] : []), figures(watchWords(lap), "mono_large", "on_surface"));
      line.classList.add("tk-lap");
      return line;
    })
    .reverse();
  const column = stack(0, "start", ...lines.map((each) => filling(each)));
  column.classList.add("tk-laps");
  if (laps.length <= LAPS_SHOWN) return column;
  const made = scrolled("Laps", column, { height: `calc(${LAPS_SHOWN} * var(--size-row_compact))` });
  made.box.classList.add("tk-laps-scroll");
  return made.box;
}

// ---------------------------------------------------------------- the list --

/** The most rows the sheet shows before its list scrolls. */
export const MOST_ROWS = 7;

export interface ListHooks {
  readonly row: (thing: Thing) => RowHooks;
  readonly onMenu?: (thing: Thing, at: { x: number; y: number }, row: HTMLElement) => void;
}

/** The list, in the order things ring, flush on the sheet; past `MOST_ROWS` rows it scrolls. */
/**
 * The list. `current` is the keyboard's row by its place; `currentId` by its thing, which keeps
 * the keyboard on that thing when the list is drawn again in another order.
 */
export function thingsList(things: readonly Thing[], now: number, options: { hooks?: ListHooks; current?: number; currentId?: number; down?: number; menuOpen?: number } = {}): HTMLElement {
  const parts = groups(things, now);
  const rows: HTMLElement[] = [];
  const shown: Thing[] = [];
  const children: Element[] = [];
  const rowOf = (thing: Thing): HTMLElement => {
    const hooks = options.hooks?.row(thing) ?? {};
    const current = options.currentId !== undefined ? thing.id === options.currentId : options.current === rows.length;
    const made = thing.kind === "timer" ? timerRow(thing, now, hooks, current) : thing.kind === "alarm" ? alarmRow(thing, now, hooks, current) : thing.kind === "countdown" ? countdownRow(thing, now, current) : stopwatchRow(thing, now, hooks, current);
    if (options.menuOpen === thing.id) made.dataset.menu = "";
    if (options.hooks?.onMenu && thing.kind !== "stopwatch") {
      const onMenu = options.hooks.onMenu;
      made.addEventListener("contextmenu", (event) => {
        event.preventDefault();
        onMenu(thing, { x: event.clientX, y: event.clientY }, made);
      });
    }
    rows.push(made);
    shown.push(thing);
    return made;
  };
  if (parts.stopwatch) {
    children.push(rowOf(parts.stopwatch));
    const laps = lapsBlock(parts.stopwatch.laps);
    if (laps) children.push(filling(laps));
  }
  const labelled: [string, readonly Thing[]][] = [
    ["Today", parts.today],
    ["Later", parts.later],
    ["Paused", parts.paused],
  ];
  for (const [label, members] of labelled) {
    if (members.length === 0) continue;
    children.push(listLabel(label, children.length > 0));
    for (const thing of members) children.push(rowOf(thing));
  }
  const column = stack("s4", "start", ...children);
  column.classList.add("k-list-rows");
  let box: HTMLElement;
  let pane: HTMLElement | null = null;
  if (rows.length > MOST_ROWS) {
    const made = scrolled("ScrollingList", column, { height: "var(--tk-list-height)" });
    box = made.box;
    pane = made.pane;
    if (options.down !== undefined) {
      const down = options.down;
      requestAnimationFrame(() => {
        made.pane.scrollTop = Math.round((made.pane.scrollHeight - made.pane.clientHeight) * down);
        made.thumb();
      });
    }
  } else box = well("List", column);
  flush(box);
  const at = options.currentId !== undefined ? shown.findIndex((each) => each.id === options.currentId) : (options.current ?? -1);
  const keys = listRows(box, pane, () => rows, { ...(at >= 0 ? { current: at } : {}), vimKeys: true });
  // Space turns the keyboard's alarm on or off, as its row's press does; Menu or Shift+F10 opens
  // the keyboard's row's menu under it, as a right click does under the pointer.
  box.addEventListener("keydown", (event) => {
    const at = rows.findIndex((each) => each === keys.current());
    const made = rows[at];
    const thing = shown[at];
    if (!made || !thing) return;
    if (event.key === " " && thing.kind === "alarm") {
      if (!event.repeat) made.click();
    } else if ((event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey)) && options.hooks?.onMenu && thing.kind !== "stopwatch") {
      const edge = made.getBoundingClientRect();
      options.hooks.onMenu(thing, { x: edge.left + edge.width / 2, y: edge.bottom }, made);
    } else return;
    event.preventDefault();
    event.stopPropagation();
  });
  box.classList.add("tk-list");
  return box;
}

// ---------------------------------------------------------------- the type box --

/** The box's hint while empty: what it reads. */
export const PLACEHOLDER = "10 min, 7:30 weekdays, vacation 30 jan";

/** The quick chips under the empty box. */
export const QUICK: readonly { readonly label: string; readonly seconds: number }[] = [
  { label: "5 min", seconds: 300 },
  { label: "10 min", seconds: 600 },
  { label: "25 min", seconds: 1500 },
  { label: "1 h", seconds: 3600 },
];

export interface BoxOptions {
  readonly typed?: string;
  /** The keyboard in it. */
  readonly lit?: boolean;
  /** Drawn after Enter on what it can't read. */
  readonly invalid?: boolean;
  readonly now?: number;
  readonly onMake?: (reading: Reading) => void;
  readonly onQuick?: (seconds: number, label: string) => void;
}

/** The type box: a Field, the Note under it saying what it read, and the quick chips while it is empty. */
export function typeBox(options: BoxOptions = {}): HTMLElement {
  let typed = options.typed ?? "";
  let invalid = options.invalid ?? false;
  const now = options.now ?? NOW;
  const box = field({ placeholder: PLACEHOLDER, icon: "add", value: typed, ...(invalid ? { state: "Invalid" as const } : {}), ...(options.lit ? { pinned: "lit" as const } : {}), onInput: (words) => {
    typed = words;
    if (invalid && readTyped(words, now)) {
      invalid = false;
      setInvalid(box, false);
    }
    say();
  } });
  box.classList.add("tk-box");
  const holder = stack("s8", "start", filling(box));
  holder.classList.add("tk-make");
  let line: HTMLElement | null = null;
  let chips: HTMLElement | null = null;
  function say(): void {
    const fresh = filling(note(invalid ? `Can't read that. ${TRY}` : noteFor(typed, now), invalid));
    if (line) line.replaceWith(fresh);
    else holder.append(fresh);
    line = fresh;
    const empty = typed.trim() === "";
    if (empty && !chips) {
      chips = row("s8", "centre", ...QUICK.map((each) => {
        const made = chip({ label: each.label, press: "press" });
        made.addEventListener("click", () => options.onQuick?.(each.seconds, each.label));
        return made;
      }));
      chips.classList.add("tk-chips");
      holder.append(chips);
    } else if (!empty && chips) {
      chips.remove();
      chips = null;
    }
  }
  say();
  box.addEventListener("keydown", (event) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    const read = readTyped(typed, now);
    if (!read) {
      invalid = true;
      setInvalid(box, true);
      say();
      return;
    }
    options.onMake?.(read);
    typed = "";
    setValue(box, "");
    say();
  });
  return holder;
}

// ---------------------------------------------------------------- ringing --

export interface RingActions {
  readonly onStop?: () => void;
  readonly onSnooze?: () => void;
  readonly onAdd?: (seconds: number) => void;
  readonly onRestart?: () => void;
}

/**
 * What rings, in its block: its symbol, its name and when it rang, the time since in `hero_number`,
 * then its actions, Stop last and filled. On the lock (`locked`), only Snooze and Stop.
 */
export function ringBlock(thing: Thing, since: number, options: { locked?: boolean; actions?: RingActions; snooze?: number } = {}): HTMLElement {
  const actions = options.actions ?? {};
  const snooze = options.snooze ?? SNOOZE;
  const title = thing.kind === "alarm" ? (thing.name ?? clockWords(thing.snoozed ?? thing.at)) : thing.kind === "stopwatch" ? "Stopwatch" : thing.name;
  const rang = thing.kind === "timer" ? (thing.rang ?? NOW) : thing.kind === "alarm" ? (thing.snoozed ?? thing.at) : NOW;
  const subtitle = thing.kind === "alarm" ? (repeatWords(thing.days) ?? `Rang at ${clockWords(rang)}`) : `Rang at ${clockWords(rang)}`;
  const head = row("s12", "centre", iconTile({ glyph: symbolOf(thing), size: "Md", accent: true }), filling(stack("s4", "start", clamped(title, "body_strong"), text(subtitle, "small", "on_surface_variant"))));
  const time = figures(sinceWords(since), "hero_number", "primary");
  time.classList.add("tk-since");
  const press = (made: HTMLButtonElement, does: (() => void) | undefined) => {
    made.addEventListener("click", (event) => {
      event.stopPropagation();
      does?.();
    });
    return made;
  };
  const quiet: HTMLButtonElement[] = [];
  if (thing.kind === "alarm") quiet.push(press(button({ label: `Snooze ${snooze} min`, kind: "Tonal", size: "Sm" }), actions.onSnooze));
  else if (thing.kind === "timer" && !options.locked) {
    quiet.push(press(button({ label: "+1 min", kind: "Tonal", size: "Sm" }), () => actions.onAdd?.(60)));
    quiet.push(press(button({ label: "+5 min", kind: "Tonal", size: "Sm" }), () => actions.onAdd?.(300)));
    quiet.push(press(button({ label: "Restart", icon: "restart_alt", kind: "Tonal", size: "Sm" }), actions.onRestart));
  }
  const stop = press(button({ label: "Stop", icon: "stop", kind: "Filled", size: "Sm" }), actions.onStop);
  const buttons = row("s8", "centre", ...quiet, fill(), stop);
  const block = stack("s12", "start", filling(head), time, filling(buttons));
  block.classList.add("tk-ringing");
  block.dataset.thing = String(thing.id);
  return block;
}

// ---------------------------------------------------------------- the sheet --

/** The sheet's content box: `size.panel` wide, `space.s8` inside, as Counters'. */
export function sheetBox(...content: Element[]): HTMLElement {
  const box = document.createElement("span");
  box.className = "tk-sheet";
  box.append(...content);
  return box;
}

/** What the sheet holds with nothing running or set: the box, then the empty state. */
export function emptyBody(): HTMLElement {
  return emptyState({ icon: "timer", title: "Nothing running or set", body: `Type “10 min”, “7:30 weekdays”, “vacation 30 jan” or “stopwatch”.` });
}

export interface SheetBodyOptions {
  readonly now?: number;
  readonly ringing?: Ringing | null;
  readonly box?: BoxOptions;
  readonly list?: Parameters<typeof thingsList>[2];
  readonly ringActions?: RingActions;
}

/** The sheet's whole content: the ringing block, the type box, then the list or the empty state. */
export function sheetBody(things: readonly Thing[], options: SheetBodyOptions = {}): HTMLElement {
  const now = options.now ?? NOW;
  const parts: Element[] = [];
  const rung = options.ringing ? things.find((each) => each.id === options.ringing!.id) : undefined;
  if (rung && options.ringing) parts.push(filling(ringBlock(rung, now - options.ringing.since, options.ringActions ? { actions: options.ringActions } : {})), filling(divider()));
  parts.push(filling(typeBox({ now, ...(options.box ?? {}) })));
  const listed = groups(things, now);
  const any = listed.stopwatch || listed.today.length || listed.later.length || listed.paused.length;
  parts.push(filling(any ? thingsList(things, now, options.list ?? {}) : emptyBody()));
  const body = stack("s12", "start", ...parts);
  body.classList.add("tk-body");
  return sheetBox(body);
}

/** The screen's corner the sheet is drawn in, and its height. */
export const CORNER = "calc(var(--size-panel) + var(--space-s64) * 3)";
export const TALL = "calc(var(--size-app_min_height) + var(--space-s64) * 3)";

export interface OnScreenOptions {
  readonly things?: readonly Thing[];
  readonly now?: number;
  readonly ringing?: Ringing | null;
  /** The sheet's content; null, shut. */
  readonly content?: HTMLElement | null;
  readonly height?: string;
  readonly pill?: Shown;
  /** A popover over the sheet at its place in the screen. */
  readonly over?: { readonly card: HTMLElement; readonly x: string; readonly y: string };
}

/** The bar with the pill, and the sheet open under the corner holding `content`. */
export function onScreen(options: OnScreenOptions = {}): HTMLElement {
  const things = options.things ?? THINGS;
  const now = options.now ?? NOW;
  const opener = timePill(things, now, { ringing: options.ringing ?? null, state: options.pill ?? "rest" });
  // With nothing to show there is no pill at all, not an empty one held out of sight.
  const room = screen({ width: CORNER, height: options.height ?? TALL, wallpaper, bar: [...(opener.hidden ? [] : [opener]), ...barButtons(false)] });
  if (options.content !== null) {
    room.element.dataset.open = "";
    hang(room, sheet({ content: options.content ?? sheetBody(things, { now, ringing: options.ringing ?? null }), edge: "top", corner: true, ...(opener.hidden ? {} : { under: opener }) }));
  }
  if (options.over) {
    const card = options.over.card;
    card.style.setProperty("--tk-x", options.over.x);
    card.style.setProperty("--tk-y", options.over.y);
    card.classList.add("tk-placed");
    room.over.append(card);
  }
  return room.element;
}

// ---------------------------------------------------------------- a row's menu --

/** A row's menu: Rename, Pin or Unpin for a countdown, then Remove. */
export function menuEntries(thing: Thing): MenuEntry[] {
  const entries: MenuEntry[] = [{ label: "Rename", icon: "draw" }];
  if (thing.kind === "countdown") entries.push({ label: thing.pinned ? "Unpin from the bar" : "Pin to the bar", icon: "push_pin" });
  entries.push("separator", { label: "Remove", icon: "delete", danger: true });
  return entries;
}

export type MenuTake = "rename" | "pin" | "remove";

/** A row's menu on its popover. */
export function rowMenu(thing: Thing, options: { current?: number; onTake?: (what: MenuTake) => void; onLeave?: () => void } = {}): HTMLElement {
  const takes: (MenuTake | "")[] = thing.kind === "countdown" ? ["rename", "pin", "", "remove"] : ["rename", "", "remove"];
  const list = menu(menuEntries(thing), {
    ...(options.current !== undefined ? { current: options.current } : {}),
    ...(options.onTake ? { onTake: (index: number) => {
      const what = takes[index];
      if (what) options.onTake!(what);
    } } : {}),
    ...(options.onLeave ? { onLeave: options.onLeave } : {}),
  });
  const card = popover(2, list);
  card.classList.add("tk-menu");
  return card;
}

// ---------------------------------------------------------------- the lock --

/** The lock at rest with the ringing block on glass under its clock: Stop and Snooze alone. */
export function lockRinging(thing: Thing, since: number, time = "14:44"): HTMLElement {
  const shown = still({ phase: "rest", time, kicker: kickerFor("Wednesday, 9 December") });
  const card = glass(document.createElement("span"));
  card.classList.add("tk-lock-card");
  card.append(ringBlock(thing, since, { locked: true }));
  const subject = document.createElement("span");
  subject.className = "tk-lock-subject";
  shown.querySelector(".k-screen-over")?.append(card, subject);
  const clock = shown.querySelector<HTMLElement>(".k-lock-clock");
  // Under the clock's digits wherever the lock has placed them, which only layout knows.
  const place = () => {
    const digits = shown.querySelector<HTMLElement>(".k-lock-digits") ?? clock;
    if (!digits) return;
    const zoom = shown.getBoundingClientRect().width / Math.max(1, shown.offsetWidth) || 1;
    // The digits' baseline, where their ink ends: a mark with no size sits on it; their line box
    // runs far past it.
    const mark = document.createElement("span");
    mark.className = "tk-baseline";
    digits.append(mark);
    const origin = shown.getBoundingClientRect();
    const top = (mark.getBoundingClientRect().bottom - origin.top) / zoom;
    mark.remove();
    card.style.setProperty("--tk-top", `${Math.round(top)}px`);
    // The subject a frame cuts the lock to: the kicker, the digits and the block under them,
    // centred on the block, so a frame cut narrower than the digits still holds the block in its
    // middle.
    const ink = digits.getBoundingClientRect();
    const block = card.getBoundingClientRect();
    const kicker = shown.querySelector(".k-lock-kicker")?.getBoundingClientRect();
    const head = Math.min(ink.top, kicker?.top ?? ink.top);
    const middle = (block.left + block.right) / 2;
    const half = Math.max(middle - ink.left, ink.right - middle, block.width / 2);
    subject.style.left = `${Math.round((middle - half - origin.left) / zoom)}px`;
    subject.style.top = `${Math.round((head - origin.top) / zoom)}px`;
    subject.style.width = `${Math.round((2 * half) / zoom)}px`;
    subject.style.height = `${Math.round((block.bottom - head) / zoom)}px`;
  };
  new ResizeObserver(place).observe(shown);
  requestAnimationFrame(() => requestAnimationFrame(place));
  return shown;
}

// ---------------------------------------------------------------- the Command menu --

/** A Result of the time-keeping Items: its symbol on its tile, its answer at its end. */
function timeResult(title: string, subtitle: string, symbol: string, answer: string | undefined, actions: Result["actions"]): Result {
  return {
    row: { title, subtitle, icon: symbol, tile: true, tall: true, clear: true, tight: true, ...(answer ? { detail: answer } : {}) },
    kind: "Clock",
    actions,
    hints: [
      ["↵", "Make it"],
      ["⌃K", "Actions"],
    ],
  };
}

/** The plain Item under each answer: it opens the sheet. */
const OPEN_SHEET = (symbol: string) => timeResult("Timers and alarms", "Countdowns, timers, alarms, stopwatch", symbol, undefined, [{ title: "Open", keys: "↵" }]);

/** The Command menu's Results for `typed`: the reading on top, Enter makes it, then the plain Item. */
export function menuResults(typed: string, now = NOW): Result[] {
  const words = typed.replace(/^(timer|alarm|countdown)\s+/i, "");
  const read = readTyped(words, now);
  if (!read) return [OPEN_SHEET("timer")];
  if (read.kind === "timer") return [timeResult(`Timer for ${read.length}`, `Rings at ${clockWords(now + read.seconds)}`, "timer", clockWords(now + read.seconds), [{ title: "Start", keys: "↵" }]), OPEN_SHEET("timer")];
  if (read.kind === "alarm") {
    const next = nextRing({ kind: "alarm", id: 0, at: read.at, ...(read.days ? { days: read.days } : {}), ...(read.on_day !== undefined ? { on_day: read.on_day } : {}), on: true }, now)!;
    const when = next.day === 1 ? `Tomorrow, ${dateWords(dayOf(1))}` : next.day === 0 ? "Today" : dateWords(dayOf(next.day));
    return [timeResult(`Alarm at ${clockWords(read.at)}`, when, "alarm", `${DAYS[dayOf(next.day).getDay()]} ${clockWords(read.at)}`, [{ title: "Set", keys: "↵" }]), OPEN_SHEET("alarm")];
  }
  if (read.kind === "countdown") return [timeResult(`Countdown to ${dateWords(dayOf(read.day))}`, read.name, "hourglass_top", `${read.day} d`, [{ title: "Add", keys: "↵" }]), OPEN_SHEET("hourglass_top")];
  return [timeResult("Stopwatch", "Start it", "stopwatch", undefined, [{ title: "Start", keys: "↵" }]), OPEN_SHEET("stopwatch")];
}

/** A running timer's Item, as a query for its name finds it, with its own Actions. */
export function timerResult(timer: Timer, now = NOW): Result {
  return timeResult(timer.name, `Rings at ${clockWords(timer.ends ?? now)}`, "timer", leftWords(timerLeft(timer, now)), [
    { title: "Pause", keys: "↵" },
    { title: "Stop", keys: "⌃⌫" },
    { title: "Remove", keys: "⌃⇧⌫" },
  ]);
}

/** The Command menu, narrow, two rows shown, `typed` in its field. */
export function menuWith(typed: string, results: readonly Result[]): HTMLElement {
  return commandMenu({ results, query: typed, rows: 3 }, menuMeasures(1280, 800));
}

// ---------------------------------------------------------------- a still prompt --

/** The rename prompt for `thing`, floating under its row's name. */
export function renamePrompt(thing: Thing, options: { onSave?: (name: string) => void; onCancel?: () => void; pinned?: "lit" } = {}): HTMLElement {
  const current = thing.kind === "alarm" ? (thing.name ?? "") : thing.kind === "stopwatch" ? "Stopwatch" : thing.name;
  return prompt({
    label: "Rename",
    value: current,
    check: (typed) => (thing.kind !== "alarm" && typed.trim() === "" ? "A name can't be empty." : null),
    ...(options.pinned ? { pinned: options.pinned } : {}),
    ...(options.onSave ? { onSave: options.onSave } : {}),
    ...(options.onCancel ? { onCancel: options.onCancel } : {}),
  }).element;
}

