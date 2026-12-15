// Time-keeping, live: the pill in the bar counting down and running on the page's own clock, the
// sheet it opens with the type box, the list and a row's menu, and ringing: a timer reaching zero
// (or ended from the stage's controls) opens the sheet by itself with its block on top, without
// taking the keyboard. The sound is only described: the site plays none. This file is no page.

import { button } from "../../lib/button.ts";
import { tick as turn } from "../../lib/figure.ts";
import { divider, filling, row, stack } from "../../lib/layout.ts";
import { floatUnder } from "../../lib/prompt.ts";
import { hang, screen, sheet } from "../../lib/sheet.ts";
import { CHROME } from "../../site/settings.ts";
import { barButtons } from "../templates/panels.ts";
import { wallpaper } from "./bar-parts.ts";
import {
  type Alarm,
  CORNER,
  countdownLeft,
  countdownWords,
  leftWords,
  MOST_LAPS,
  nextRing,
  NOW,
  pillContent,
  pillOrder,
  type Reading,
  ringBlock,
  type Ringing,
  renamePrompt,
  type RowHooks,
  rowMenu,
  SNOOZE,
  type Stopwatch,
  sinceWords,
  TALL,
  type Thing,
  THINGS,
  thingsList,
  type Timer,
  timePillMade,
  timerLeft,
  typeBox,
  watchTime,
  watchWords,
  emptyBody,
  groups,
} from "./time-keeping-parts.ts";

export interface LiveOptions {
  readonly things?: readonly Thing[];
  /** The sheet open from the start. */
  readonly open?: boolean;
  /** The stage's controls under the screen: end a timer now, ring an alarm now. */
  readonly controls?: boolean;
}

/** The whole surface, live. */
export function liveTimeKeeping(options: LiveOptions = {}): HTMLElement {
  let things: Thing[] = [...(options.things ?? THINGS)];
  let ringing: Ringing | null = null;
  let nextId = 100;
  const started = performance.now();
  const now = () => NOW + (performance.now() - started) / 1000;
  const rung = new Set<number>();

  const pill = timePillMade(things, now());
  const room = screen({ width: CORNER, height: TALL, wallpaper, bar: [pill.element, ...barButtons(false)] });
  const content = document.createElement("span");
  content.className = "tk-sheet";
  const body = stack("s12", "start");
  body.classList.add("tk-body");
  content.append(body);
  const ringSlot = document.createElement("span");
  ringSlot.className = "tk-ring-slot";
  const listSlot = document.createElement("span");
  listSlot.className = "tk-list-slot";
  const box = typeBox({ now: now(), onMake: make, onQuick: (seconds, label) => makeTimer(`${label} timer`, seconds) });
  body.append(filling(ringSlot), filling(box), filling(listSlot));
  const made = sheet({ content, edge: "top", corner: true, under: pill.element });
  hang(room, made);
  for (const part of made.parts) part.dataset.live = "";
  let card: HTMLElement | null = null;
  let asking: HTMLElement | null = null;

  const open = () => made.parts.some((part) => part.hasAttribute("data-shown"));
  function show(): void {
    room.element.dataset.open = "";
    for (const part of made.parts) part.dataset.shown = "";
    requestAnimationFrame(() => made.parts.forEach((part) => (part.dataset.settled = "")));
    frames();
  }
  function hide(): void {
    closeMenu();
    closeAsk();
    delete room.element.dataset.open;
    for (const part of made.parts) {
      delete part.dataset.shown;
      delete part.dataset.settled;
    }
  }

  // ------------------------------------------------------------ changing things --

  const find = (id: number) => things.find((each) => each.id === id);
  const swap = (fresh: Thing) => {
    things = things.map((each) => (each.id === fresh.id ? fresh : each));
  };

  function make(read: Reading): void {
    const t = now();
    if (read.kind === "timer") return makeTimer(read.name, read.seconds);
    if (read.kind === "alarm") things.push({ kind: "alarm", id: nextId++, ...(read.name ? { name: read.name } : {}), at: read.at, ...(read.days ? { days: read.days } : {}), ...(read.on_day !== undefined ? { on_day: read.on_day } : {}), on: true });
    else if (read.kind === "countdown") things.push({ kind: "countdown", id: nextId++, name: read.name, day: read.day, ...(read.at !== undefined ? { at: read.at } : {}), pinned: false });
    else {
      const watch = things.find((each): each is Stopwatch => each.kind === "stopwatch");
      const fresh: Stopwatch = { kind: "stopwatch", id: watch?.id ?? nextId++, running: true, from: t, laps: [] };
      if (watch) swap(fresh);
      else things.push(fresh);
    }
    redraw();
  }

  function makeTimer(name: string, seconds: number): void {
    things.push({ kind: "timer", id: nextId++, name, total: seconds, state: "running", ends: now() + seconds });
    redraw();
  }

  function hooksOf(thing: Thing): RowHooks {
    const t = now();
    const remove = () => {
      things = things.filter((each) => each.id !== thing.id);
      if (ringing?.id === thing.id) ringing = null;
      redraw();
    };
    if (thing.kind === "timer")
      return {
        onPause: () => (swap({ ...thing, state: "paused", left: timerLeft(thing, now()) }), redraw()),
        onResume: () => (swap({ ...thing, state: "running", ends: now() + (thing.left ?? 0) }), redraw()),
        onRestart: () => (swap({ ...thing, state: "running", ends: now() + thing.total }), redraw()),
        onRemove: remove,
      };
    if (thing.kind === "alarm")
      return {
        onSwitch: (on) => {
          const { snoozed: _snoozed, ...rest } = thing;
          swap({ ...rest, on });
          redraw();
        },
      };
    if (thing.kind === "stopwatch")
      return {
        onLap: () => {
          const elapsed = watchTime(thing, now());
          const done = thing.laps.reduce((sum, each) => sum + each, 0);
          if (thing.laps.length < MOST_LAPS) swap({ ...thing, laps: [...thing.laps, elapsed - done] });
          redraw();
        },
        onPause: () => (swap({ kind: "stopwatch", id: thing.id, running: false, elapsed: watchTime(thing, now()), laps: thing.laps }), redraw()),
        onResume: () => (swap({ kind: "stopwatch", id: thing.id, running: true, from: now() - watchTime(thing, t), laps: thing.laps }), redraw()),
        onReset: () => (swap({ kind: "stopwatch", id: thing.id, running: false, elapsed: 0, laps: [] }), redraw()),
      };
    return {};
  }

  // ------------------------------------------------------------ ringing --

  function ring(thing: Thing, since: number): void {
    if (ringing && ringing.id !== thing.id) stop();
    ringing = { id: thing.id, since };
    rung.add(thing.id);
    redraw();
    // It opens by itself and leaves the keyboard where it was.
    if (!open()) show();
  }

  function stop(): void {
    if (!ringing) return;
    const thing = find(ringing.id);
    ringing = null;
    if (thing?.kind === "alarm") {
      const { snoozed: _snoozed, ...rest } = thing;
      swap(rest.days ? rest : { ...rest, on: false });
    }
    redraw();
  }

  function snooze(): void {
    const thing = ringing ? find(ringing.id) : undefined;
    if (thing?.kind !== "alarm") return stop();
    ringing = null;
    swap({ ...thing, snoozed: now() + SNOOZE * 60 });
    rung.delete(thing.id);
    redraw();
  }

  function add(seconds: number): void {
    const thing = ringing ? find(ringing.id) : undefined;
    ringing = null;
    if (thing?.kind === "timer") swap({ ...thing, state: "running", ends: now() + seconds });
    redraw();
  }

  function restart(): void {
    const thing = ringing ? find(ringing.id) : undefined;
    ringing = null;
    if (thing?.kind === "timer") swap({ ...thing, state: "running", ends: now() + thing.total });
    redraw();
  }

  /** Ends the timer that rings first now, or a new 10 min one: the stage's control. */
  function endTimer(): void {
    const t = now();
    const running = pillOrder(things, t).find((each): each is Timer => each.kind === "timer");
    const timer: Timer = running ? { ...running, state: "ended", rang: t } : { kind: "timer", id: nextId++, name: "10 min timer", total: 600, state: "ended", rang: t };
    if (running) swap(timer);
    else things.push(timer);
    ring(timer, t);
  }

  /** Rings today's alarm now, or a new one at this minute: the stage's control. */
  function ringAlarm(): void {
    const t = now();
    const today = things.find((each): each is Alarm => each.kind === "alarm" && each.on && nextRing(each, t)?.day === 0);
    const alarm: Alarm = today ?? { kind: "alarm", id: nextId++, at: Math.floor(t / 60) * 60, on_day: 0, on: true };
    if (!today) things.push(alarm);
    ring(alarm, t);
  }

  // ------------------------------------------------------------ drawing --

  let pillKey = "";
  function drawPill(): void {
    const t = now();
    const order = pillOrder(things, t);
    const key = [ringing?.id ?? "", ...order.map((each) => `${each.id}:${each.kind === "countdown" ? countdownWords(each, t) : ""}`)].join(",");
    const fresh = pillContent(things, t, ringing);
    pill.element.hidden = fresh.length === 0;
    if (key !== pillKey) {
      pillKey = key;
      pill.change(fresh);
      return;
    }
    // The same things: only their figures turn, in place.
    const shown = [...pill.element.querySelectorAll<HTMLElement>(".k-figure")];
    const next = fresh.flatMap((each) => [...(each.classList.contains("k-figure") ? [each] : each.querySelectorAll(".k-figure"))]);
    shown.forEach((each, index) => {
      const words = next[index]?.textContent;
      if (words !== undefined && words !== null && each.textContent !== words) turn(each, "button_small", words);
    });
  }

  function drawRinging(): void {
    const thing = ringing ? find(ringing.id) : undefined;
    if (!thing || !ringing) {
      ringSlot.replaceChildren();
      return;
    }
    ringSlot.replaceChildren(
      stack("s12", "start", filling(ringBlock(thing, now() - ringing.since, { actions: { onStop: stop, onSnooze: snooze, onAdd: add, onRestart: restart } })), filling(divider())),
    );
  }

  function drawList(): void {
    const t = now();
    const listed = groups(things, t);
    const any = listed.stopwatch || listed.today.length || listed.later.length || listed.paused.length;
    const pane = listSlot.querySelector<HTMLElement>(".k-scroll-view, [data-scroll-probe]");
    const down = pane?.scrollTop ?? 0;
    // The keyboard stays in the list, on the same thing, as it is drawn again.
    const focused = listSlot.contains(document.activeElement);
    const on = listSlot.querySelector<HTMLElement>(".tk-row[data-current]")?.dataset.thing;
    const currentId = focused && on !== undefined ? { currentId: Number(on) } : {};
    listSlot.replaceChildren(any ? thingsList(things, t, { hooks: { row: hooksOf, onMenu: place }, ...currentId }) : emptyBody());
    const fresh = listSlot.querySelector<HTMLElement>(".k-scroll-view, [data-scroll-probe]");
    if (fresh) fresh.scrollTop = down;
    if (focused) listSlot.querySelector<HTMLElement>(".tk-list")?.focus({ preventScroll: true });
  }

  function redraw(): void {
    closeMenu();
    drawPill();
    drawRinging();
    drawList();
  }

  /** The figures that turn each second: the rows' values and the time since the ring. */
  function tickFigures(): void {
    const t = now();
    for (const each of listSlot.querySelectorAll<HTMLElement>("[data-thing]")) {
      const thing = find(Number(each.dataset.thing));
      const value = each.querySelector<HTMLElement>(".tk-value");
      if (!thing || !value) continue;
      const words = thing.kind === "timer" ? leftWords(timerLeft(thing, t)) : thing.kind === "countdown" ? countdownWords(thing, t) : thing.kind === "stopwatch" ? watchWords(watchTime(thing, t)) : null;
      if (words !== null && value.textContent !== words) turn(value, "mono_large", words);
    }
    const since = ringSlot.querySelector<HTMLElement>(".tk-since");
    if (since && ringing) turn(since, "hero_number", sinceWords(t - ringing.since));
  }

  /** What has come due since the last tick: timers at zero, alarms at their time, countdowns passing. */
  function due(): void {
    const t = now();
    for (const thing of things) {
      if (thing.kind === "timer" && thing.state === "running" && (thing.ends ?? t) <= t) {
        const ended: Timer = { ...thing, state: "ended", rang: thing.ends ?? t };
        swap(ended);
        ring(ended, ended.rang!);
        return;
      }
      if (thing.kind === "alarm" && !rung.has(thing.id)) {
        const next = nextRing(thing, t - 1);
        if (next?.day === 0 && next.at <= t) return ring(thing, next.at);
      }
      if (thing.kind === "countdown" && !rung.has(thing.id) && countdownLeft(thing, t) <= 0 && countdownLeft(thing, NOW) > 0) return ring(thing, t);
    }
  }

  // Each second on the second, the pill and the rows turn; the stopwatch's hundredths run a frame at a time while the sheet shows them.
  let timer = 0;
  function tick(): void {
    // A shot holds the clock still: the things stand as they are at 14:32.
    if ((!room.element.isConnected && timer) || !CHROME) return;
    due();
    drawPill();
    tickFigures();
    const t = (performance.now() - started) % 1000;
    timer = window.setTimeout(tick, 1000 - t);
  }
  let framing = false;
  function frames(): void {
    if (framing || !CHROME) return;
    const watch = () => things.find((each): each is Stopwatch => each.kind === "stopwatch" && each.running);
    if (!watch()) return;
    framing = true;
    const step = () => {
      const running = watch();
      if (!open() || !running || !room.element.isConnected) {
        framing = false;
        return;
      }
      const value = listSlot.querySelector<HTMLElement>(`[data-thing="${running.id}"] .tk-value`);
      const words = watchWords(watchTime(running, now()));
      if (value && value.textContent !== words) turn(value, "mono_large", words);
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }

  // ------------------------------------------------------------ the menu and renaming --

  /** The list the menu was opened from with the keyboard, which takes the keyboard back. */
  let menuFrom: HTMLElement | null = null;
  function closeMenu(): void {
    card?.remove();
    card = null;
    room.element.querySelector("[data-menu]")?.removeAttribute("data-menu");
    const back = menuFrom;
    menuFrom = null;
    if (back?.isConnected) back.focus({ preventScroll: true });
  }
  function closeAsk(): void {
    asking?.remove();
    asking = null;
  }

  function place(thing: Thing, at: { x: number; y: number }, target: HTMLElement): void {
    closeMenu();
    const list = target.closest<HTMLElement>(".tk-list");
    menuFrom = list && list.contains(document.activeElement) ? list : null;
    target.dataset.menu = "";
    const screenBox = room.element.getBoundingClientRect();
    const scale = screenBox.width / room.element.offsetWidth || 1;
    const x = (at.x - screenBox.left) / scale;
    const y = (at.y - screenBox.top) / scale;
    const fresh = rowMenu(thing, {
      onLeave: closeMenu,
      onTake: (what) => {
        closeMenu();
        if (what === "remove") hooksOf(thing).onRemove?.() ?? ((things = things.filter((each) => each.id !== thing.id)), redraw());
        else if (what === "pin" && thing.kind === "countdown") {
          // One countdown is pinned at a time: pinning another takes the pin from it.
          things = things.map((each) => (each.kind === "countdown" ? { ...each, pinned: each.id === thing.id ? !thing.pinned : false } : each));
          redraw();
        } else if (what === "rename") rename(thing, target);
      },
    });
    fresh.style.setProperty("--tk-x", `${x}px`);
    fresh.style.setProperty("--tk-y", `${y}px`);
    fresh.classList.add("tk-placed");
    room.over.append(fresh);
    card = fresh;
    requestAnimationFrame(() => {
      const inside = room.element.offsetWidth - fresh.offsetWidth - fresh.offsetLeft;
      if (inside < 0) fresh.style.setProperty("--tk-x", `${x + inside}px`);
      fresh.querySelector<HTMLElement>(".k-menu")?.focus({ preventScroll: true });
    });
  }

  function rename(thing: Thing, target: HTMLElement): void {
    closeAsk();
    const done = () => {
      closeAsk();
      listSlot.querySelector<HTMLElement>(".k-list, [role=listbox]")?.focus({ preventScroll: true });
    };
    const made = renamePrompt(thing, {
      onCancel: done,
      onSave: (name) => {
        done();
        const words = name.trim();
        if (thing.kind === "alarm") {
          const { name: _name, ...rest } = thing;
          swap(words ? { ...rest, name: words } : rest);
        } else if (thing.kind !== "stopwatch") swap({ ...thing, name: words });
        redraw();
      },
    });
    asking = made;
    floatUnder(made, target.querySelector<HTMLElement>(".k-list-title") ?? target, room.over, { held: "start" });
    requestAnimationFrame(() => made.querySelector<HTMLElement>(".k-field")?.focus({ preventScroll: true }));
  }

  // ------------------------------------------------------------ the pointer and keys --

  pill.element.addEventListener("click", (event) => {
    event.stopPropagation();
    if (open()) {
      stop();
      hide();
    } else show();
  });
  room.element.addEventListener("pointerdown", (event) => {
    const target = event.target as Node;
    if (asking && !asking.contains(target)) closeAsk();
    if (card && !card.contains(target)) closeMenu();
    if (!open() || made.box.contains(target) || pill.element.contains(target) || card?.contains(target)) return;
    // A click outside answers a ring as Stop does, and shuts the sheet.
    stop();
    hide();
  });
  room.element.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    if (card) closeMenu();
    else {
      stop();
      hide();
    }
  });

  redraw();
  if (options.open ?? true) show();
  tick();

  if (!options.controls) return room.element;
  const end = button({ label: "End a timer now", icon: "timer", kind: "Tonal", size: "Sm" });
  end.addEventListener("click", endTimer);
  const alarm = button({ label: "Ring an alarm now", icon: "alarm", kind: "Tonal", size: "Sm" });
  alarm.addEventListener("click", ringAlarm);
  const controls = row("s8", "centre", end, alarm);
  controls.classList.add("tk-controls");
  return stack("s16", "centre", room.element, controls);
}
