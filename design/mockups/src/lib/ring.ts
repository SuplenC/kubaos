// The Ring, a DRAFT part with no twin yet (`docs/design/components/ring.md`): how much of a timer
// is left, as an arc that empties clockwise from the top over a faint full track, the Spinner's
// ring and stroke. Running, its arc is the tone, its core lit at night; paused, the arc is dimmed
// and still; ended, only the track is left. It glides as the time goes; with reduced motion it
// steps once a second.

import "./ring.css";
import { probe } from "./probe.ts";
import { CHROME, settings } from "../site/settings.ts";

/** Its sizes: the bar pill's symbol place, and a two-line row's lead, where the tile would be. */
export const RING_SIZES = ["pill", "lead"] as const;
export type RingSize = (typeof RING_SIZES)[number];

/** The length each size names. */
export const RING_MEASURES: Record<RingSize, string> = { pill: "icon-s16", lead: "size-control_md" };

export const RING_STATES = ["running", "paused", "ended"] as const;
export type RingState = (typeof RING_STATES)[number];

export interface RingOptions {
  readonly size: RingSize;
  /** The share of the time left, 1 to 0. */
  readonly left: number;
  readonly state?: RingState;
  /** Its tone, a colour role with a core: `primary` by default. */
  readonly color?: string;
}

export interface Ring {
  readonly element: HTMLElement;
  /** Runs it down from `leftMs` of `totalMs` to empty, gliding, or a step a second with reduced motion. */
  readonly run: (leftMs: number, totalMs: number) => void;
  /** Holds it where it is, dimmed. */
  readonly pause: () => void;
  /** Shows `left` still, in `state`. */
  readonly set: (left: number, state: RingState) => void;
}

const SVG = "http://www.w3.org/2000/svg";

export function ring(options: RingOptions): Ring {
  const box = document.createElement("span");
  box.className = "k-time-ring";
  box.style.setProperty("--time-ring-size", `var(--${RING_MEASURES[options.size]})`);
  const color = options.color ?? "primary";
  box.style.setProperty("--tone", `var(--color-${color})`);
  box.style.setProperty("--core", `var(--color-${color}_core)`);
  const drawing = document.createElementNS(SVG, "svg");
  for (const part of ["k-time-ring-track", "k-time-ring-arc"]) {
    const circle = document.createElementNS(SVG, "circle");
    circle.setAttribute("class", part);
    // The arc's length in degrees, so its dash is its sweep.
    circle.setAttribute("pathLength", "360");
    drawing.append(circle);
  }
  box.append(drawing);
  let move: Animation | null = null;

  function show(left: number, state: RingState): void {
    move?.cancel();
    move = null;
    box.dataset.state = state;
    box.style.setProperty("--time-ring-left", String(state === "ended" ? 0 : left));
    probe(box, { role: "component", name: "Ring", variant: `${options.size} ${state}`, fixed: { width: true, height: true } });
  }

  function run(leftMs: number, totalMs: number): void {
    const left = Math.max(0, Math.min(1, leftMs / totalMs));
    show(left, "running");
    // A shot holds it still where it stands, as it holds a spinner.
    if (leftMs <= 0 || !CHROME) return;
    // A timer's own length, not a design duration: the arc reaches the top as it rings.
    const seconds = Math.max(1, Math.ceil(leftMs / 1000));
    move = box.animate([{ "--time-ring-left": left }, { "--time-ring-left": 0 }], { duration: leftMs, easing: settings().reduced ? `steps(${seconds}, jump-end)` : "linear", fill: "forwards" });
  }

  function pause(): void {
    const now = Number.parseFloat(getComputedStyle(box).getPropertyValue("--time-ring-left")) || 0;
    show(now, "paused");
  }

  show(options.left, options.state ?? "running");
  return { element: box, run, pause, set: show };
}
