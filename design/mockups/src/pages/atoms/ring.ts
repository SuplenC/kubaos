// The Ring page: `docs/design/components/ring.md`, a DRAFT part with no twin yet: how much of a
// timer is left, an arc that empties clockwise from the top over a faint track, at the pill's
// symbol size and at a row lead's. It isn't a control: it runs while its timer does, dims while it
// is paused and is empty once it has rung.

import { row, stack } from "../../lib/layout.ts";
import { ring, RING_SIZES, RING_STATES, type RingSize, type RingState } from "../../lib/ring.ts";
import { text } from "../../lib/text.ts";
import { powerMoves } from "../../site/moves.ts";
import { doesntApply, type Move, nonEmpty, page } from "../../site/page.ts";

/** What each size is for. */
const FOR: Record<RingSize, string> = {
  pill: "the bar's pill, before the time left",
  lead: "a timer's row, in its tile's place",
};

/** A ring `left` of the way full in `state`; running, it runs down a 15 min timer's last `left`. */
function drawn(size: RingSize, state: RingState = "running", left = 0.8, live = false): HTMLElement {
  const made = ring({ size, left, state });
  if (live && state === "running") made.run(left * 900_000, 900_000);
  return made.element;
}

/** Each state at both sizes, a lead beside a pill, over its name. */
function specimen(live = false): HTMLElement {
  return row(
    "s32",
    "end",
    ...RING_STATES.map((state) => stack("s12", "centre", row("s16", "centre", drawn("lead", state, 0.8, live), drawn("pill", state, 0.8, live)), text(state, "small", "on_surface_variant"))),
  );
}

/** A one-minute timer's ring, running down from full, so the glide shows. */
function minute(): HTMLElement {
  const made = ring({ size: "lead", left: 1 });
  made.run(60_000, 60_000);
  return made.element;
}

const PAUSES: Move = {
  name: "Pauses",
  what: "Paused: the arc dims to `opacity.disabled_content` and stops; resumed, back.",
  tracks: [{ part: "the arc", on: "a running ring", target: ".k-time-ring-arc", property: "opacity", from: 1, to: { opacity: "disabled_content" }, duration: "short", curve: "standard" }],
  reduced: "same",
  back: "plays",
  sample: () => drawn("lead"),
};

export default page<"rest" | "disabled" | "empty">({
  level: "atoms",
  slug: "ring",
  title: "Ring",
  lede: "A timer's time left: an arc emptying clockwise from the top over a faint track.",
  code: { unbuilt: "Rust and QML: not built yet" },
  stage: {
    live: () => row("s48", "centre", specimen(true), minute()),
    hint: "the last ring is a one-minute timer",
    daylight: true,
  },
  variants: [
    { name: "Running", for: "the arc in `primary`, its core lit at night", sample: () => drawn("lead") },
    { name: "Paused", for: "dimmed and still", sample: () => drawn("lead", "paused") },
    { name: "Ended", for: "the track alone", sample: () => drawn("lead", "ended") },
  ],
  sizes: nonEmpty(RING_SIZES.map((size) => ({ name: size, for: FOR[size], sample: () => drawn(size) }))),
  states: {
    shown: ["rest", "disabled", "empty"],
    absent: {
      lit: "not a control: no focus",
      pressed: "it takes no press",
      selected: "it holds no choice",
      loading: "a timer always knows its time",
      error: "a timer has no error",
    },
    rows: [
      { name: "Lead", cell: (state) => drawn("lead", state === "rest" ? "running" : state === "disabled" ? "paused" : "ended") },
      { name: "Pill", cell: (state) => drawn("pill", state === "rest" ? "running" : state === "disabled" ? "paused" : "ended") },
    ],
    looks: {
      rest: "running: the time left in `primary`",
      disabled: "paused: the arc at `opacity.disabled_content`",
      empty: "ended: the track alone",
    },
  },
  focus: doesntApply("not a control: no focus; its arc is lit while it runs."),
  content: {
    text: doesntApply("it has no words; the time left stands beside it."),
    missingPicture: doesntApply("it is drawn."),
    counts: [
      { name: "Full", for: "a timer just started", sample: () => drawn("lead", "running", 1) },
      { name: "A sliver", for: "seconds left: a dot of arc", sample: () => drawn("lead", "running", 0.02) },
    ],
  },
  motion: {
    arrives: doesntApply("it shows at once with its timer, already running."),
    leaves: doesntApply("it goes with its timer's row or pill."),
    between: [PAUSES, ...powerMoves(() => specimen())],
  },
  keyboard: doesntApply("no focus and no key; its time left beside it is read out."),
  measures: {
    samples: nonEmpty([
      { name: "Lead", for: "a row's tile's place", sample: () => drawn("lead") },
      { name: "Pill", for: "the bar's symbol size", sample: () => drawn("pill") },
    ]),
    measures: [
      { part: "Lead", token: "size-control_md" },
      { part: "Pill", token: "icon-s16" },
      { part: "Track and arc stroke", token: "stroke-thin" },
      { part: "Track", token: "opacity-spinner_track" },
    ],
    reflow: doesntApply("its size at every window size."),
  },
});
