// The bell's peek: `config/quickshell/modules/notifications/Peek.qml`. The most recent unread
// notifications on a glass card under the bell while the bar asks for it, placed as the toasts are,
// with one-click actions on them.

import { glide, scroll } from "../../lib/scroll.ts";
import { length } from "../../lib/tokens.ts";
import { powerMoves } from "../../site/moves.ts";
import { doesntApply, type Move, nonEmpty, page } from "../../site/page.ts";
import type { Note } from "../../lib/notification-card.ts";
import { group, type GroupElement } from "../../lib/notification-group.ts";
import { BUILD, SIGNAL, SLACK } from "../notifications.ts";
import { cornerOnScreen, peekFooter, recedeBehind, stackOf } from "./notification-parts.ts";

type Shown = "rest" | "lit" | "open";

const GROUPS: readonly (readonly Note[])[] = [SLACK, [BUILD], SIGNAL.map((each) => ({ ...each, unread: true }))];

interface PeekOptions {
  readonly groups?: readonly (readonly Note[])[];
  readonly more?: number;
  readonly fan?: boolean;
  /** Which group is open, by index: the first where `true`. */
  readonly open?: boolean | number;
  readonly live?: boolean;
  /** The screen's height, a length's CSS: a short one leaves an open group less room. */
  readonly height?: string;
  /** Scrolled this share of the way down its groups. */
  readonly down?: number;
}

/**
 * The peek under the bell: its groups, then its footer. The groups scroll, by the wheel and the
 * thumb, where they are taller than the room under the bar; the footer stays under them.
 */
function peek(options: PeekOptions = {}): HTMLElement {
  const groups = options.groups ?? GROUPS;
  const opened = options.open === true ? 0 : options.open === false ? -1 : (options.open ?? -1);
  const column = document.createElement("span");
  column.className = "k-notif-groups";
  const { box: scroller, view } = scroll(column, {
    height: "var(--natural)",
    // Scrolled, the groups stop at the card's top and fade out above the footer, which stands where
    // its foot would, on the same glass.
    above: "s16",
    startsCard: true,
    below: "s8",
    endsCard: true,
    // Groups that fit cut nothing: a preview spreads, and the edges' shadow falls, past their end.
    fitsUncut: true,
    footFade: true,
    noGutter: true,
  });
  const footer = peekFooter(options.more ?? 1);
  footer.classList.add("k-notif-behind");
  let box: HTMLElement | null = null;
  // Every other group and the footer sit back behind a group's preview, and go where it covers them.
  const recede = (lifted: HTMLElement | null, still = false) => {
    recedeBehind(column, lifted, still);
    box?.toggleAttribute("data-receding", lifted !== null);
    footer.toggleAttribute("data-covered", lifted !== null && reaches(lifted, footer));
    if (still && lifted) footer.style.setProperty("--recede", "1");
  };
  const made = groups.map((notes, index) => {
    const element: GroupElement = group(notes, {
      live: options.live ?? false,
      fan: index === 0 && options.fan ? 1 : 0,
      open: index === opened,
      onRaise: (raised) => recede(raised ? element : null),
      onOpen: (open) => open && intoView(view, element),
    });
    element.classList.add("k-notif-behind");
    return element;
  });
  column.append(...made);
  box = stackOf(scroller, footer);
  box.classList.add("k-notif-peek");
  // The scroll is as tall as its groups until the card reaches its room: their height is what only
  // layout knows, and the card's flex column shrinks the scroll below it.
  new ResizeObserver(() => {
    scroller.style.setProperty("--natural", `${column.offsetHeight}px`);
    // A sample scrolled part of the way is placed once the card has its height, which this sets.
    const down = options.down;
    if (down !== undefined) requestAnimationFrame(() => (view.scrollTop = Math.round((view.scrollHeight - view.clientHeight) * down)));
  }).observe(column);
  const lifted = made[0];
  if (options.fan && lifted) {
    // A frame later, once the group has laid its cards out.
    requestAnimationFrame(() => requestAnimationFrame(() => recede(lifted, true)));
  }
  return cornerOnScreen(box, options.height);
}

/** Whether `lifted`'s preview, spread as far as its hover catcher, reaches down over `part`. */
function reaches(lifted: HTMLElement, part: HTMLElement): boolean {
  const catcher = lifted.querySelector<HTMLElement>(":scope > .k-notif-catcher");
  const cover = Math.max(lifted.offsetHeight, Number.parseFloat(catcher?.style.getPropertyValue("--k-h") ?? "") || 0);
  const at = lifted.getBoundingClientRect();
  // Its height is in its own pixels, which the page's zoom shrinks in the viewport's.
  const zoom = at.height / (lifted.offsetHeight || 1);
  return at.top + cover * zoom > part.getBoundingClientRect().top;
}

/**
 * Brings a group just opened into `view` once it has opened: its foot clear of the foot fade, or
 * its top where it is taller than the view, scrolled to over `medium`, and nothing moved where it
 * shows whole.
 */
function intoView(view: HTMLElement, opened: HTMLElement): void {
  const bring = () => {
    const box = view.getBoundingClientRect();
    const at = opened.getBoundingClientRect();
    // The view reaches past the scroll's box: the room it shows its content in is the box's.
    const shown = view.parentElement!.getBoundingClientRect();
    const zoom = view.clientHeight / box.height || 1;
    const clear = shown.bottom - length("space-s16") / zoom;
    const by = at.top < shown.top ? at.top - shown.top : at.bottom > clear ? Math.min(at.bottom - clear, at.top - shown.top) : 0;
    if (by === 0) return;
    if (opened.closest("[data-reduced]") !== null) view.scrollTop += by * zoom;
    else glide(view, view.scrollTop + by * zoom);
  };
  if (opened.closest("[data-reduced]") !== null) requestAnimationFrame(bring);
  else
    opened.addEventListener("transitionend", function settled(event) {
      if (event.propertyName !== "--opening") return;
      opened.removeEventListener("transitionend", settled);
      bring();
    });
}

/** A short screen, where an opened group is taller than the room under the bar. */
const SHORT = "var(--size-app_min_height)";

const ON = "the peek";

const OPENS: Move = {
  name: "Opens",
  what: "The bar asks for it: the card fades in under the bell as it comes down `space.s8`.",
  tracks: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "--reveal", from: 0, to: 1, duration: "long", curve: "emphasized_decel" }],
  reduced: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "opacity", from: 0, to: 1, duration: "short", curve: "emphasized_decel" }],
  back: "cuts",
  sample: () => peek(),
};

const CLOSES: Move = {
  name: "Closes",
  what: "The pointer leaves it and the bell: it goes with its last cards on it.",
  tracks: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "--reveal", from: 1, to: 0, duration: "medium", curve: "emphasized_accel" }],
  reduced: [{ part: "the sheet", on: ON, target: ".k-sheet-part", property: "opacity", from: 1, to: 0, duration: "short", curve: "emphasized_accel" }],
  back: "cuts",
  sample: () => peek(),
};

export default page<Shown>({
  level: "shell",
  slug: "notification-peek",
  title: "Notification peek",
  lede: "The bell's peek: the latest unread on a card under the bell, with Mark all read and Clear.",
  code: { qml: "Peek" },
  stage: {
    live: () => peek({ live: true }),
    hint: "rest on a stack; click opens or unfolds",
    daylight: true,
  },
  variants: [
    { name: "Three apps and more", for: "+N more opens the panel", sample: () => peek() },
    { name: "Nothing past it", for: "no +N more", sample: () => peek({ groups: [[BUILD]], more: 0 }) },
  ],
  sizes: doesntApply("`size.panel` wide; at most three groups tall."),
  states: {
    shown: ["rest", "lit", "open"],
    absent: {
      pressed: "the press is its cards' and buttons'",
      disabled: "shown or gone",
      selected: "it never takes the keyboard",
      loading: "the history is there",
      empty: "nothing unread: the bell shows no peek",
      error: "nothing it shows can fail",
    },
    rows: [{ name: "The peek", cell: (state) => peek({ fan: state === "lit", open: state === "open" }) }],
    looks: {
      rest: "up to three groups, the footer under them",
      lit: "a group previewed; the rest sit back",
      open: "a group opened in place",
    },
  },
  focus: doesntApply("it never takes the keyboard."),
  content: {
    text: doesntApply("its words are its cards' and its footer's fixed three."),
    missingPicture: doesntApply("its pictures are its cards' tiles."),
    counts: [
      { name: "One", for: "one group, Mark all read, Clear", sample: () => peek({ groups: [[BUILD]], more: 0 }) },
      { name: "Many", for: "three groups and +N more", sample: () => peek({ more: 4 }) },
      { name: "Opened past its room", for: "its groups scroll; the footer stays", sample: () => peek({ open: 0, height: SHORT }) },
      { name: "Scrolled to its end", for: "the last group over the footer", sample: () => peek({ open: 0, height: SHORT, down: 1 }) },
    ],
  },
  motion: {
    arrives: [OPENS],
    leaves: [CLOSES],
    between: powerMoves(() => peek()),
  },
  keyboard: doesntApply("pointer only: looking marks nothing read; its buttons do."),
  measures: {
    samples: nonEmpty([{ name: "The peek", for: "padding, gaps, the footer", sample: () => peek() }]),
    measures: [
      { part: "Width", token: "size-panel" },
      { part: "Inside", token: "space-s16" },
      { part: "Between groups", token: "space-s8" },
      { part: "Between footer buttons", token: "space-s4" },
      { part: "Footer buttons", token: "size-control_sm" },
    ],
    reflow: doesntApply("under the bell, `size.panel` wide, on every screen."),
  },
});
