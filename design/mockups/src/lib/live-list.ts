// A list a scan updates while it shows, which never jumps: `KubaOS.Components`' `LiveList` and
// `LiveRow` (`docs/design/components/list.md`), in a scrolling list's well. Its rows, and the
// section labels between them, are kept by their key, so only what changed changes: a row that arrives opens its room over `medium` on
// `standard_decel` and fades in over `slow`; one that leaves fades and gives its room back over
// `medium` on `standard_accel`, taking no press while it goes; one that changes place glides there
// over `medium` on `standard_decel`. With reduced motion a row arrives in its room and fades in over
// `short`, leaves by fading over `short` and giving its room back at once, and changes place at once.
//
// The row under the pointer is held still: an update that would move it plays with the list
// scrolling by the same amount as the rows above it open or close, so it stays where it is on
// screen; where the list can't scroll that far (it fits its well, or is at its top), or the row
// itself would change place, the update waits until the pointer leaves it, then plays. The
// keyboard holds nothing: it stays on its row, wherever an update takes that.
//
// What the person's own press changed shows at once: the update that takes away the row last
// pressed, or moves it to another place or under another label, is the press's answer (its × forgot
// it, or its network connected and goes to the top), and holds no row still.

import { type ListOptions, type ListRowSpec, listLabel, listRow, listRows, scaleOf, scrolled, twoLines, well } from "./list.ts";
import { length } from "./tokens.ts";

export type LiveRowSpec = ListRowSpec & {
  /** What the row stands for across updates: a network's name, a device's address. */
  readonly key: string;
};

/** A section's label among the rows, kept by its key as a row is: it arrives and leaves as they do. */
export interface LiveLabelSpec {
  readonly key: string;
  readonly label: string;
}

/** What a live list holds: rows, and the labels of the sections they fall in. */
export type LiveItem = LiveRowSpec | LiveLabelSpec;

function isLabel(item: LiveItem): item is LiveLabelSpec {
  return "label" in item;
}

export interface LiveOptions extends Omit<ListOptions, "onTake"> {
  /** What taking a row does, by its key: its place changes as rows come and go. */
  readonly onPress?: (key: string) => void;
  /**
   * The well's height, a length's CSS, its rows scrolling in it; none for a well as tall as its
   * rows, a `List`'s, which grows and shrinks with them and leaves the scrolling to its page.
   */
  readonly height?: string;
}

/** A live list, and what updates it. */
export interface LiveList {
  readonly element: HTMLElement;
  /** Brings the list to `rows`, now or once the row held still is let go. */
  readonly update: (rows: readonly LiveItem[]) => void;
  /** Called with whether an update is waiting for the held row to be let go. */
  onWaiting: (waiting: boolean) => void;
}

/**
 * A row's room: the row and the `space.s4` after it, which it gives back with it as it leaves. A
 * label's room is its line with `space.s12` above it, as a label after rows stands, which the first
 * room of the list leaves out (`lists.css`).
 */
function liveRow(spec: LiveItem): HTMLElement {
  const room = document.createElement("span");
  room.className = "k-live-row";
  room.dataset.key = spec.key;
  if (isLabel(spec)) {
    room.dataset.label = "";
    room.append(listLabel(spec.label, false));
    return room;
  }
  room.style.setProperty("--row-height", twoLines(spec) ? "var(--size-row_two_line)" : "var(--size-row)");
  room.append(listRow(spec));
  return room;
}

/** The height an item's room takes in the list once it has settled, in the page's pixels. */
function settled(spec: LiveItem, scale: number): number {
  const own = isLabel(spec) ? length("type-label-line") + length("space-s12") : length(twoLines(spec) ? "size-row_two_line" : "size-row");
  return (own + length("space-s4")) * scale;
}

export function liveList(initial: readonly LiveItem[], options: LiveOptions): LiveList {
  const column = document.createElement("span");
  column.className = "k-live-rows";
  let specs = [...initial];
  const rooms = new Map<string, HTMLElement>();
  for (const spec of specs) {
    const room = liveRow(spec);
    rooms.set(spec.key, room);
    column.append(room);
  }
  const grows = options.height === undefined;
  const { box, pane } = options.height === undefined ? { box: well("List", column), pane: null } : scrolled("ScrollingList", column, { height: options.height });
  box.classList.add("k-live");
  box.toggleAttribute("data-grows", grows);
  const rows = () => [...column.querySelectorAll<HTMLElement>(".k-live-row:not([data-leaving]) > .k-list-row")];
  const keyOf = (row: HTMLElement) => row.parentElement!.dataset.key!;
  const keys = listRows(box, pane, rows, { ...options, onTake: (index) => options.onPress?.(keyOf(rows()[index]!)) });
  let waiting: readonly LiveItem[] | null = null;
  // The row last pressed, until an update answers it.
  let pressed: string | null = null;

  const live: LiveList = { element: box, update, onWaiting: () => undefined };

  /** The room held still, if any: the one under the pointer, a row's. */
  function held(): HTMLElement | null {
    return column.querySelector<HTMLElement>(".k-live-row:not([data-label], [data-leaving]):hover");
  }

  /** The keys of `list`'s items that `other` has too, in order. */
  function shared(list: readonly LiveItem[], other: readonly LiveItem[]): string[] {
    return list.filter((each) => other.some((kept) => kept.key === each.key)).map((each) => each.key);
  }

  /** Whether `next` takes the row `key` away, or to another place among the items it keeps. */
  function displaces(key: string, next: readonly LiveItem[]): boolean {
    return !next.some((each) => each.key === key) || shared(specs, next).indexOf(key) !== shared(next, specs).indexOf(key);
  }

  /** The label `key` falls under in `list`, if any. */
  function section(list: readonly LiveItem[], key: string): string | undefined {
    const above = list.slice(0, list.findIndex((each) => each.key === key));
    return above.findLast(isLabel)?.key;
  }

  /** Whether `next` is what the last press did: the row pressed leaves or changes place. */
  function answers(next: readonly LiveItem[]): boolean {
    if (pressed === null || !specs.some((each) => each.key === pressed)) return false;
    return displaces(pressed, next) || section(specs, pressed) !== section(next, pressed);
  }

  function reduced(): boolean {
    return box.closest("[data-reduced]") !== null;
  }

  function update(next: readonly LiveItem[]): void {
    // A well as tall as its rows has nothing of its own to scroll: the rows above the held one
    // move it as they would any other.
    const answered = answers(next);
    if (answered) pressed = null;
    const anchor = pane && !answered ? held() : null;
    const scale = scaleOf(box);
    if (anchor && pane) {
      const key = anchor.dataset.key!;
      const before = specs.findIndex((each) => each.key === key);
      const after = next.findIndex((each) => each.key === key);
      const above = (list: readonly LiveItem[], end: number) => list.slice(0, Math.max(0, end)).reduce((sum, each) => sum + settled(each, scale), 0);
      const shift = after < 0 ? 0 : above(next, after) - above(specs, before);
      const total = (list: readonly LiveItem[]) => list.reduce((sum, each) => sum + settled(each, scale), 0);
      const height = pane.scrollHeight + total(next) - total(specs);
      const room = pane.scrollTop + shift;
      if (displaces(key, next) || (shift !== 0 && (room < 0 || room > height - pane.clientHeight))) {
        wait(next);
        return;
      }
      wait(null);
      play(next);
      if (shift !== 0) follow(anchor, pane);
      return;
    }
    wait(null);
    play(next);
  }

  /** Keeps `next` waiting for the held row to be let go, or nothing. */
  function wait(next: readonly LiveItem[] | null): void {
    waiting = next;
    live.onWaiting(next !== null);
  }

  /** Plays what waited, unless a row the pointer is on now holds it too. */
  function release(): void {
    if (waiting) update(waiting);
  }

  /** Scrolls the list with `anchor` while the rows above it open and close, so it stays still. */
  function follow(anchor: HTMLElement, pane: HTMLElement): void {
    const from = anchor.offsetTop - pane.scrollTop;
    const until = performance.now() + 1000 * 2;
    const frame = () => {
      pane.scrollTop = anchor.offsetTop - from;
      if (performance.now() < until && column.querySelector("[data-moving]")) requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  }

  /** Brings the rows to `next`: the fewest removes, inserts and moves, each with its motion. */
  function play(next: readonly LiveItem[]): void {
    const wanted = new Set(next.map((each) => each.key));
    const keyed = keys.current()?.parentElement?.dataset.key;
    const tops = new Map<string, number>();
    for (const [key, room] of rooms) tops.set(key, room.offsetTop);
    for (const [key, room] of rooms) {
      if (wanted.has(key)) continue;
      rooms.delete(key);
      leave(room);
    }
    let after: Element | null = null;
    for (const spec of next) {
      let room = rooms.get(spec.key);
      if (!room) {
        room = liveRow(spec);
        rooms.set(spec.key, room);
        arrive(room);
      } else if (JSON.stringify(specs.find((each) => each.key === spec.key)) !== JSON.stringify(spec)) {
        const old = room.firstElementChild as HTMLElement;
        if (isLabel(spec)) room.replaceChildren(listLabel(spec.label, false));
        else {
          const fresh = listRow(spec);
          room.replaceChildren(fresh);
          keys.swap(old, fresh);
        }
      }
      // Each row goes after the one before it in `next`, a leaving row left where it was.
      const place: ChildNode | null = after ? after.nextSibling : column.firstChild;
      let skip: ChildNode | null = place;
      while (skip instanceof HTMLElement && skip.hasAttribute("data-leaving") && skip !== room) skip = skip.nextSibling;
      if (skip !== room) column.insertBefore(room, skip);
      after = room;
    }
    for (const [key, room] of rooms) {
      const was = tops.get(key);
      if (was === undefined || room.hasAttribute("data-arriving")) continue;
      glide(room, was - room.offsetTop);
    }
    if (keyed !== undefined && !wanted.has(keyed)) {
      const old = specs.findIndex((each) => each.key === keyed);
      const heir = next.find((each, index) => index >= old && specs.some((kept) => kept.key === each.key)) ?? next[next.length - 1];
      const room = heir ? rooms.get(heir.key) : undefined;
      if (room?.firstElementChild instanceof HTMLElement && keys.current()) keys.swap(keys.current()!, room.firstElementChild);
    }
    specs = [...next];
    keys.refresh();
  }

  function arrive(room: HTMLElement): void {
    room.dataset.arriving = "";
    room.dataset.opening = "";
    room.dataset.moving = "";
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        delete room.dataset.arriving;
        settle(room);
      }),
    );
  }

  function leave(room: HTMLElement): void {
    room.dataset.leaving = "";
    room.dataset.moving = "";
    room.firstElementChild?.removeAttribute("data-current");
    // With reduced motion only its fade is a move; its room goes once it has faded.
    const last = reduced() ? "opacity" : "--grow";
    room.addEventListener("transitionend", (event) => {
      if (event.target === room && event.propertyName === last) room.remove();
    });
  }

  /** A kept row moved `by` pixels: it starts where it was and glides to its place. */
  function glide(room: HTMLElement, by: number): void {
    if (by === 0 || reduced()) return;
    room.dataset.still = "";
    room.style.setProperty("--from-y", `${by}px`);
    room.style.setProperty("--glide", "1");
    room.dataset.moving = "";
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        delete room.dataset.still;
        room.style.setProperty("--glide", "0");
        settle(room);
      }),
    );
  }

  function settle(room: HTMLElement): void {
    const end = (event: TransitionEvent) => {
      if (event.target !== room) return;
      room.removeEventListener("transitionend", end);
      delete room.dataset.moving;
      delete room.dataset.opening;
    };
    room.addEventListener("transitionend", end);
  }

  // Ahead of the press itself, which may change the rows at once. Enter presses a row as a click does.
  column.addEventListener(
    "click",
    (event) => {
      pressed = (event.target as Element).closest<HTMLElement>(".k-live-row:not([data-label])")?.dataset.key ?? null;
    },
    { capture: true },
  );
  // The row the pointer moves onto next is under it by the next frame.
  box.addEventListener("pointerout", () => requestAnimationFrame(release));
  return live;
}
