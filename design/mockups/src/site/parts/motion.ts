// The motion player: a section's moves listed by when they play (arriving, leaving, between
// states), the one picked live on its sample, looping (its first state held, the move, its last
// state held, then back), with pause, restart and slow motion, a plot of its tracks' curves over
// the loop to seek it on frame by frame, each part alone, and its recipe under it: every part,
// property, value, timing, curve and keyframe, what reduced motion and the speed make of it, as
// tables and as JSON. The sample is animated with the Web Animations API from the move's own data
// (`site/recipe.ts`), so a frame seeked to is exactly the frame that plays, and the recipe shown is
// what plays. `?all` draws every move in a player of its own, one under another.
//
// Motion is reviewed for its timing, not its pixels: a sample wider than its stage is drawn scaled
// down to fit it, unless the player is at 1:1.

import { type Align, declare, probe } from "../../lib/probe.ts";
import { length, number } from "../../lib/tokens.ts";
import { el, holdScaled, label, prose, relayout, sampleBox } from "../dom.ts";
import type { DoesntApply, Motion, Move, Track, Value } from "../page.ts";
import { applies } from "../page.ts";
import {
  between,
  bezier,
  css,
  FRAME,
  HOLD,
  keyframes,
  type Loop,
  loop,
  milliseconds,
  recipe,
  type TrackSet,
  type Span,
  steps,
  type Timed,
  cueOf,
  cuePhases,
  stepsOf,
  strikeSteps,
  struck,
  tokenOf,
  tracksOf,
} from "../recipe.ts";
import { fullScreenMove } from "../full-screen.ts";
import { ALL, CHROME, onChange, settings } from "../settings.ts";
import { whenStill } from "../still.ts";
import { key as keyOf, legend, type Mark, named, Plot } from "./plot.ts";
import { picker } from "./picker.ts";
import { partOr, subheading } from "./section.ts";

/** How many times slower slow motion plays. */
const SLOW = 10;

/** How many frames Shift with an arrow moves. */
const BIG_STEP = 10;


/** How to stop each player on the page drawn: its settings listener, its observer, its frames. */
const players = new Set<() => void>();

/** Stops every player on the page, before the page is drawn again. */
export function stopPlayers(): void {
  for (const stop of players) stop();
  players.clear();
}

function control(words: string, pressed: boolean | null, onPress: () => void): HTMLButtonElement {
  const button = el("button", "site-control", words);
  button.type = "button";
  if (pressed !== null) button.setAttribute("aria-pressed", String(pressed));
  button.addEventListener("click", onPress);
  return button;
}

/** A number as the recipe writes it: at most two decimals. */
function shown(n: number): string {
  return String(Math.round(n * 100) / 100);
}

function valueWords(value: Value): string {
  const token = tokenOf(value);
  if (typeof value === "number") return shown(value);
  if ("opacity" in value) return `\`${token}\` ${shown(number(`opacity-${value.opacity}`))}`;
  if ("scale" in value) return `\`${token}\` ${shown(number(`scale-${value.scale}`))}`;
  return `\`${token}\``;
}

function curveWords(track: Track): string {
  if (track.curve === "neon.strike") return `\`neon.strike\`, ${strikeSteps().length} even steps (keyframes below)`;
  if (track.curve === "neon.strike.reversed") return `\`neon.strike\` played backwards, ${strikeSteps().length} even steps (keyframes below)`;
  return `\`easing.${track.curve}\` cubic-bezier(${bezier(track.curve).join(", ")})`;
}

function cueWords(track: Track): string {
  const phases = cuePhases(track);
  if (phases.length === 0) return "at the start";
  const each = phases.map((phase) => `\`duration.${phase}\``).join(" + ");
  return `${each}, ${cueOf(track)} ms after the start`;
}

/** A table's cell of the page's words. */
function cell(words: string, header = false): HTMLElement {
  return el(header ? "th" : "td", "", header ? label(words, "label") : prose(words, "small"));
}

/** A row the playhead lights while `lit(t)` holds. */
interface Lit {
  readonly row: HTMLElement;
  readonly lit: (t: number, playing: Loop) => boolean;
}

/** A track's row in the recipe: its set and its place in it, which the player picks it by. */
interface Row {
  readonly row: HTMLElement;
  readonly set: TrackSet;
  readonly index: number;
}

/** A table of the recipe; wider than the page at a large scale, it scrolls on its own rather than the page. */
function table(heads: readonly string[], rows: readonly HTMLElement[]): HTMLElement {
  const drawn = el("table", "page-table", el("thead", "", el("tr", "", ...heads.map((h) => cell(h, true)))), el("tbody", "", ...rows));
  return el("div", "page-table-scroll", drawn);
}

/** Whether `t` is inside one of `spans`. */
function within(t: number, spans: readonly Span[]): boolean {
  return spans.some((span) => t >= span.start && t < span.end);
}

/** The table of `set`'s tracks, each row lit while its part moves. */
function tracksTable(tracks: readonly Track[], set: TrackSet, lits: Lit[], picks: Row[]): HTMLElement {
  const rows = tracks.map((track, i) => {
    // The row's swatch is its curve's on the plot, when this set plays.
    const part = el("td", "", keyOf(i, track.part));
    const row = el(
      "tr",
      "",
      part,
      cell(track.on),
      cell(`\`${track.property}\``),
      cell(valueWords(track.from)),
      cell(valueWords(track.to)),
      cell(`\`duration.${track.duration}\` ${milliseconds(track.duration)} ms`),
      cell(cueWords(track)),
      cell(curveWords(track)),
    );
    picks.push({ row, set, index: i });
    lits.push({
      row,
      lit: (t, playing) => {
        const timed = playing.set === set ? playing.timed.find((each) => each.track === track) : undefined;
        return timed !== undefined && within(t, [timed.forward, ...(timed.back ? [timed.back] : [])]);
      },
    });
    return row;
  });
  return table(["Part", "On", "Property", "From", "To", "Duration", "Cue", "Curve"], rows);
}

/** The keyframes of every stepped track in `set`, those with the same timing in one table. */
function keyframeTables(tracks: readonly Track[], set: TrackSet, lits: Lit[]): HTMLElement[] {
  const groups = new Map<string, Track[]>();
  for (const track of tracks.filter((each) => struck(each.curve))) {
    const key = JSON.stringify([track.duration, track.cue, track.from, track.to, track.curve]);
    groups.set(key, [...(groups.get(key) ?? []), track]);
  }
  return [...groups.values()].map((group) => {
    const first = group[0]!;
    const duration = milliseconds(first.duration);
    const values = struck(first.curve) ? stepsOf(first.curve) : [];
    const rows = values.map((step, i) => {
      const row = el("tr", "", cell(`${shown((i * duration) / values.length)} ms`), cell(shown(between(first, step))));
      lits.push({
        row,
        lit: (t, playing) =>
          playing.set === set &&
          playing.timed.some((timed) => group.includes(timed.track) && steps(timed).some((span, j) => j % values.length === i && within(t, [span]))),
      });
      return row;
    });
    rows.push(el("tr", "", cell(`${duration} ms`), cell(`${shown(between(first, 1))}, held`)));
    const parts = group.map((track) => `the ${track.part} (${track.on})`).join(", ");
    const whose = first.curve === "neon.strike.reversed" ? "`neon.strike`'s keyframes played backwards" : "`neon.strike`'s keyframes";
    return el("div", "page-recipe-part", prose(`${whose} for ${parts}, from the part's start at speed 1.`, "small"), table(["Time", first.property], rows));
  });
}

/** The recipe of `move`: its tracks, their keyframes, reduced motion, the flicker off, speed. */
function recipeOf(move: Move, lits: Lit[], picks: Row[]): HTMLElement {
  const of = (set: TrackSet, words: string): Element[] => {
    const tracks = tracksOf(move, set);
    if (!tracks) return [];
    return [label(words, "body_strong", "on_surface"), tracksTable(tracks, set, lits, picks), ...keyframeTables(tracks, set, lits)];
  };
  return el(
    "div",
    "page-recipe",
    ...of("tracks", "The recipe"),
    ...(move.reduced === "same"
      ? [label("Reduced motion", "body_strong", "on_surface"), prose("The same: every duration is within `short`.", "small")]
      : of("reduced", "Reduced motion")),
    ...of("daylight", "In light mode, where the neon is off"),
    ...of("unflickered", "With the flicker off"),
    ...(move.tail
      ? [label("The closing beat", "body_strong", "on_surface"), prose(`A still \`duration.${move.tail}\`, ${milliseconds(move.tail)} ms, after the last part.`, "small")]
      : []),
  );
}

/** The player's loop, phase by phase, each row lit while it plays. */
function loopTable(playing: Loop, lits: Lit[]): HTMLElement {
  const rows = playing.phases.map((phase) => {
    const row = el("tr", "", cell(phase.name), cell(`${shown(phase.span.start)} ms`), cell(`${shown(phase.span.end)} ms`));
    lits.push({ row, lit: (t) => within(t, [phase.span]) });
    return row;
  });
  return el(
    "div",
    "page-recipe-part",
    label("The player's loop", "body_strong", "on_surface"),
    prose(`Each end held for \`duration.${HOLD}\`, ${milliseconds(HOLD)} ms; not part of the move.`, "small"),
    table(["Phase", "From", "To"], rows),
  );
}

/** The marks under the plot: each part's start and end, and each keyframe. */
function marks(playing: Loop): Mark[] {
  const found = new Map<number, { at: number; kind: "part" | "key"; words: string[] }>();
  const add = (at: number, kind: "part" | "key", words: string) => {
    const key = Math.round(at * 100);
    const mark = found.get(key) ?? { at, kind, words: [] };
    if (kind === "part") mark.kind = "part";
    mark.words.push(words);
    found.set(key, mark);
  };
  for (const timed of playing.timed) {
    for (const span of [timed.forward, ...(timed.back ? [timed.back] : [])]) {
      add(span.start, "part", `the ${timed.track.part} starts`);
      add(span.end, "part", `the ${timed.track.part} ends`);
    }
    if (struck(timed.track.curve)) {
      for (const span of steps(timed)) add(span.start, "key", `the ${timed.track.part}'s keyframe`);
    }
  }
  return [...found.values()].map((mark) => ({ ...mark, words: `${shown(mark.at)} ms: ${[...new Set(mark.words)].join(", ")}` }));
}

/**
 * The gap between a player's controls: the first space token past twice the focus glow's reach
 * (`focus.far`, 20), so each control's whole glow ends clear of its neighbour's and a picked
 * part's outlines never touch; at `s40`, exactly twice the reach, they would meet.
 */
const SPREAD = "s48";

/**
 * Spreads each layout in `sample` (itself included) whose children all carry a focus ring `SPREAD`
 * apart: a row as one row of columns, a stack as one column, probed as that grid. A layout inside
 * a control keeps its own gap, and so does one that also holds words, a spacer or a part: its gaps
 * are the design's, and spread in a box of fixed width they squeeze its words to nothing and push
 * its controls out of it.
 *
 * A whole surface (`[data-whole]`: a screen, a template) is drawn as it is laid out, never spread,
 * and so are a button bar, whose gap is its own and whose buttons stack when they don't fit, a
 * header, whose buttons' gap is its own too, and what a collapsible holds.
 *
 * HAZARD: only the gap changes; the layout stays the row or stack it is. Drawn as a CSS grid, a
 * child that stretches across a stack (a `within`'s, a slider) shrinks to its content, and a list's
 * well, whose only content is its scrolling pane out of the flow, to nothing.
 */
function spread(sample: Element): void {
  const layouts = [sample, ...sample.querySelectorAll("[data-layout]")].filter(
    (layout): layout is HTMLElement =>
      layout instanceof HTMLElement &&
      layout.matches("[data-layout]:has(> * > .k-ring)") &&
      [...layout.children].every((child) => child.querySelector(":scope > .k-ring") !== null) &&
      !layout.closest("[data-whole], .k-button-bar, .k-header, .k-collapsible"),
  );
  for (const layout of layouts) {
    const columns = layout.classList.contains("k-row") ? layout.children.length : 1;
    // `layout()` writes its align as one of `Align`'s words.
    const align = (layout.dataset.align ?? "start") as Align;
    layout.style.setProperty("--gap", `var(--space-${SPREAD})`);
    probe(layout, { role: "grid", columns, gap: length(`space-${SPREAD}`), align });
  }
}

/** A sample in a box of its own, and the box it is scaled in to fit its stage. */
interface Fit {
  readonly stage: HTMLElement;
  /** As big as the sample is drawn, scaled or not: what the stage lays out. */
  readonly outer: HTMLElement;
  /** The sample at its own size, scaled by a transform, which lays nothing out. */
  readonly inner: HTMLElement;
  /**
   * Of a copy of the player's sample not drawn yet: the player's own, whose box its stand-in takes
   * meanwhile, so the page is laid out as it will be when it is drawn.
   */
  twin?: Fit;
}

/** `sample` in the boxes that scale it to fit `stage`, which holds them. */
function fitIn(stage: HTMLElement, sample: Element): Fit {
  const inner = el("div", "page-fit-inner", sample);
  const outer = el("div", "page-fit", inner);
  stage.append(outer);
  return { stage, outer, inner };
}

/**
 * Scales each of `fits` down to its stage's width where it is wider, or draws all at their own
 * size when `oneToOne`. Whether one is wider than its stage.
 */
function refit(fits: readonly Fit[], oneToOne: boolean): boolean {
  for (const { outer, inner } of fits) {
    outer.style.width = "";
    outer.style.height = "";
    inner.style.transform = "";
  }
  // Every box is read, then every one sized: one layout, not one a box.
  const read = fits.map(({ stage, inner, twin }) => {
    const style = getComputedStyle(stage);
    const room = stage.clientWidth - Number.parseFloat(style.paddingLeft) - Number.parseFloat(style.paddingRight);
    const drawn = (twin ?? { inner }).inner;
    return { width: drawn.offsetWidth, height: drawn.offsetHeight, room };
  });
  let wider = false;
  fits.forEach(({ outer, inner, twin }, i) => {
    const { width, height, room } = read[i]!;
    if (twin) {
      const standIn = inner.firstElementChild as HTMLElement;
      standIn.style.width = `${width}px`;
      standIn.style.height = `${height}px`;
    }
    const by = width > room && room > 0 ? room / width : 1;
    wider ||= by < 1;
    if (oneToOne || by === 1) {
      holdScaled(outer, inner, 1);
      return;
    }
    inner.style.transform = `scale(${by})`;
    outer.style.width = `${Math.floor(width * by)}px`;
    holdScaled(outer, inner, by, height);
  });
  return wider;
}

/** A player, and how to stop it before it is put away. */
interface Player {
  readonly element: HTMLElement;
  readonly stop: () => void;
}

function player(move: Move): Player {
  const sample = move.sample();
  spread(sample);
  // The sample shows only the move: no hover, no press, no focus to change it under the pointer.
  sample.setAttribute("inert", "");
  const stage = sampleBox(el("div", "page-player-stage mock"));
  const fits: Fit[] = [fitIn(stage, sample)];
  // The checks hold every box to its twin's, so `?all` draws each sample at its own size.
  let oneToOne = ALL;
  const whole = el("div", "page-player");
  let playing = loop(move);
  let animations: Animation[] = [];
  let running = CHROME;
  let visible = false;
  let slow = false;
  let time = 0;
  let frame = 0;

  const lits: Lit[] = [];
  const picks: Row[] = [];
  const recipePart = recipeOf(move, lits, picks);
  const loopPart = el("div", "");
  let loopLits: Lit[] = [];

  const plot = new Plot();
  const bar = el("div", "page-plot-box", plot.element);
  bar.tabIndex = 0;
  bar.setAttribute("role", "slider");
  bar.setAttribute("aria-label", `${move.name}: where the playhead is`);
  const key = el("div", "page-plot-keys");
  const readout = el("div", "page-plot-time");
  const parts = el("div", "page-parts");
  const outlines = el("div", "page-player-outlines");
  stage.append(outlines);

  /**
   * Picks the playing track `i`, or none: its row, curve, legend key and stage light, and its
   * layers are outlined on the whole sample.
   */
  function pick(i: number | null): void {
    const track = i === null ? null : (playing.timed[i]?.track ?? null);
    whole.toggleAttribute("data-picking", track !== null);
    for (const item of whole.querySelectorAll("[data-pick]")) {
      const set = item.getAttribute("data-pick-set");
      item.toggleAttribute("data-picked", track !== null && item.getAttribute("data-pick") === String(i) && (set === null || set === playing.set));
    }
    outlines.replaceChildren();
    if (!track) return;
    const origin = stage.getBoundingClientRect();
    const zoom = stage.offsetWidth / origin.width || 1;
    for (const layer of stage.querySelectorAll(track.target)) {
      const box = layer.getBoundingClientRect();
      const outline = el("div", "page-player-outline");
      outline.style.left = `${(box.left - origin.left) * zoom + stage.scrollLeft}px`;
      outline.style.top = `${(box.top - origin.top) * zoom + stage.scrollTop}px`;
      outline.style.width = `${box.width * zoom}px`;
      outline.style.height = `${box.height * zoom}px`;
      outlines.append(outline);
    }
  }

  /**
   * Makes `item` pick track `i` while the pointer is on it: of the tracks playing, or of `set`'s,
   * a recipe row's, only while that set plays.
   */
  function pickable(item: Element, i: number, set?: TrackSet): void {
    item.setAttribute("data-pick", String(i));
    if (set) item.setAttribute("data-pick-set", set);
    item.addEventListener("pointerenter", () => pick(set === undefined || set === playing.set ? i : null));
    item.addEventListener("pointerleave", () => pick(null));
  }

  const rate = () => (slow ? 1 / SLOW : 1);
  const now = () => Number(document.timeline.currentTime ?? 0);

  /** Where the loop is, in milliseconds. */
  function current(): number {
    const first = animations[0];
    if (!first) return time;
    return Number(first.currentTime ?? 0) % playing.total;
  }

  /** The loop's last frame: the one after it is the first again. */
  const lastFrame = () => Math.ceil(playing.total / FRAME - 1e-6) - 1;

  /** The frame `t` is in. */
  const frameOf = (t: number) => Math.min(Math.floor(t / FRAME + 1e-6), lastFrame());

  /** Shows `t` on the plot, the readout and the recipe; held, on the slider's value too. */
  function show(t: number, held: boolean): void {
    const at = frameOf(t);
    plot.at(t);
    readout.textContent = `${Math.round(t)} ms · frame ${at + 1} of ${lastFrame() + 1} · a frame is ${shown(FRAME)} ms (60 Hz)`;
    for (const { row, lit } of [...lits, ...loopLits]) row.toggleAttribute("data-now", lit(t, playing));
    // A value changing every frame is noise to a screen reader: it is told where a held loop is.
    if (!held) {
      bar.removeAttribute("aria-valuenow");
      bar.setAttribute("aria-valuetext", "playing");
      return;
    }
    bar.setAttribute("aria-valuemin", "0");
    bar.setAttribute("aria-valuemax", String(Math.round(playing.total)));
    bar.setAttribute("aria-valuenow", String(Math.round(t)));
    bar.setAttribute("aria-valuetext", `${Math.round(t)} ms, frame ${at + 1}`);
  }

  /** Holds every animation at `t`. */
  function hold(t: number): void {
    time = t;
    for (const animation of animations) {
      animation.pause();
      animation.currentTime = t;
    }
    show(t, true);
  }

  /** Plays every animation on from `t`, in step, on the document's clock. */
  function run(t: number): void {
    time = t;
    const start = now() - t / rate();
    for (const animation of animations) {
      // A part out of view holds where the loop is, and takes the clock again as it comes back.
      if (away.has(animation)) {
        animation.pause();
        animation.currentTime = t;
        continue;
      }
      animation.playbackRate = rate();
      animation.startTime = start;
    }
    cancelAnimationFrame(frame);
    const tick = () => {
      if (!stage.isConnected) return;
      show(current(), false);
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
  }

  /** Plays or holds, as the button and whether the player is on screen say. */
  function go(t: number): void {
    cancelAnimationFrame(frame);
    if (running && visible) run(t);
    else hold(t);
  }

  /** `timed`'s animations on its targets inside `root`, paused, from the move's own keyframes. */
  function animate(root: Element, timed: Timed): Animation[] {
    const targets = [...root.querySelectorAll<HTMLElement>(timed.track.target)];
    if (targets.length === 0) throw new Error(`${move.name}: no ${timed.track.target} in its sample`);
    if (!CHROME) {
      // A shot holds the first state. It is set from the move's data rather than animated, since
      // a screenshot cancels every animation that never ends. A track that follows another on the
      // property leaves the first state to it.
      if (!timed.lead) for (const target of targets) target.style.setProperty(timed.track.property, String(css(timed.track.from)));
      return [];
    }
    const frames = keyframes(timed, playing.total);
    return targets.map((target) => {
      const animation = target.animate(frames, { duration: playing.total, iterations: Number.POSITIVE_INFINITY, fill: "both" });
      animation.pause();
      return animation;
    });
  }

  /**
   * Each part alone, for a move of more than one: the sample drawn again with the other parts'
   * layers hidden and only the controls the part is on, its layer animated by the same keyframes
   * on the player's one clock, so the part and the whole never disagree.
   */
  function drawParts(): Animation[] {
    fits.length = 1;
    forgetLater();
    const resting = restingIn(playing);
    if (playing.timed.length + resting.length < 2) {
      parts.replaceChildren();
      return [];
    }
    // Each part's words hold the room of the other mode's part in the same place, so the parts are
    // as tall in either mode.
    const other = partWords(loop(move, settings().mode === "light" ? "dark" : "light"));
    const added: Animation[] = [];
    let drawing = true;
    parts.replaceChildren(
      ...playing.timed.map((timed, i) => {
        const target = timed.track.target;
        const box = el("div", "page-part-stage mock");
        const draw = (): Element => {
          const alone = move.sample();
          const hidden: HTMLElement[] = [];
          for (const each of playing.timed) {
            for (const layer of alone.querySelectorAll<HTMLElement>(each.track.target)) {
              if (layer.matches(target)) continue;
              layer.style.visibility = "hidden";
              hidden.push(layer);
            }
          }
          // Short of words or a symbol it has, a component here is only a piece of itself, and so
          // is what it holds.
          const component = "[data-probe*='\"component\"']";
          for (const layer of hidden) {
            if (!layer.matches("[data-probe]") && !layer.querySelector("[data-probe]")) continue;
            for (let whole = layer.closest<HTMLElement>(component); whole; whole = whole.parentElement?.closest<HTMLElement>(component) ?? null) {
              for (const each of [whole, ...whole.querySelectorAll<HTMLElement | SVGElement>("[data-probe]")]) delete each.dataset.probe;
            }
          }
          // With a layer gone, what is round it is no sample of its component: the geometry check
          // doesn't hold it to the libraries' whole one.
          for (const layer of hidden) {
            for (let at: Element | null = layer.parentElement; at instanceof HTMLElement; at = at.parentElement) delete at.dataset.probe;
          }
          if (alone.hasAttribute("data-layout")) {
            for (const child of [...alone.children]) {
              if (!child.matches(target) && !child.querySelector(target)) child.remove();
            }
          }
          spread(alone);
          // A move with tracks of its own in light mode draws its parts from the tracks that play
          // in the mode shown, so each mode's part is a sample of that mode alone.
          if (move.daylight && alone instanceof HTMLElement && alone.dataset.probe !== undefined) declare(alone, { only: settings().mode });
          return alone;
        };
        // Drawn now, its animations start with the player's; drawn later, they join its clock.
        partIn(box, draw, (alone) => {
          const made = animate(alone, timed);
          (drawing ? added : animations).push(...made);
          return made;
        });
        // A picture of the part, not more controls: no focus, no hover, nothing read out twice.
        box.inert = true;
        box.setAttribute("aria-hidden", "true");
        const part = el("div", "page-part-alone", keyOf(i, named(timed.track), "on_surface", other[i]), box);
        pickable(part, i);
        return part;
      }),
      ...resting.map((track, i) => restingPart(track, other[playing.timed.length + i])),
    );
    drawing = false;
    // Their rings' glows are drawn by the page's settle, which follows every build.
    return added;
  }

  // A part's sample is a whole copy of the player's, and a move of many parts on a page of screens
  // is a page of screens more: a copy as big as the player's own is drawn as its box comes within
  // two screens' height of the view, one at a time while the reader is still (`whenStill`), never
  // mid-scroll, its stand-in holding the box meanwhile. Its box
  // keeps its size, so the page isn't laid out again for it: its rings draw as they are laid out.
  let nearing: IntersectionObserver | null = null;
  const waiting = new Map<Element, () => void>();
  const queued: (() => void)[] = [];
  let pumping: (() => void) | null = null;

  // Each part plays only while its stage is in view: a part is a whole sample restyled every
  // frame it plays, and a move's parts run down past the screen. One out of view holds; the clock
  // it takes again on coming back is the player's, so no part is ever seen out of step.
  const partAnimations = new Map<Element, Animation[]>();
  const away = new Set<Animation>();
  const partsSeen = new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) {
      for (const animation of partAnimations.get(target) ?? []) {
        if (isIntersecting) away.delete(animation);
        else away.add(animation);
      }
    }
    go(current());
  });

  function pump(): void {
    pumping = null;
    queued.shift()?.();
    if (queued.length > 0) pumping = whenStill(pump);
  }

  /** Lets go of the parts still to be drawn: the parts are drawn again, or the player stopped. */
  function forgetLater(): void {
    partsSeen.disconnect();
    partAnimations.clear();
    away.clear();
    nearing?.disconnect();
    nearing = null;
    waiting.clear();
    queued.length = 0;
    pumping?.();
    pumping = null;
  }

  /**
   * Fits the sample `draw` draws in `box` and hands it to `then`: now, or once `box` nears the
   * screen for a copy as big as the player's own sample, one that leaves its layout whole.
   */
  function partIn(box: HTMLElement, draw: () => Element, then: (alone: Element) => Animation[]): void {
    const playing = (alone: Element): void => {
      partAnimations.set(box, then(alone));
      partsSeen.observe(box);
    };
    if (ALL || sample.hasAttribute("data-layout")) {
      const alone = draw();
      fits.push(fitIn(box, alone));
      playing(alone);
      return;
    }
    const standIn = el("div", "page-fit-later");
    const later: Fit = { ...fitIn(box, standIn), twin: fits[0]! };
    fits.push(later);
    // A box that leaves the two screens before its turn goes back to waiting: a scroll past the
    // player queues every part, and the reader is elsewhere by the time they would be drawn.
    nearing ??= new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          const job = waiting.get(entry.target);
          if (!job) continue;
          const at = queued.indexOf(job);
          if (entry.isIntersecting && at < 0) queued.push(job);
          else if (!entry.isIntersecting && at >= 0) queued.splice(at, 1);
        }
        if (queued.length > 0 && !pumping) pumping = whenStill(pump);
      },
      { rootMargin: "200% 0px" },
    );
    waiting.set(box, () => {
      waiting.delete(box);
      nearing?.unobserve(box);
      const alone = draw();
      standIn.replaceWith(alone);
      delete later.twin;
      playing(alone);
      go(current());
      fit();
    });
    nearing.observe(box);
  }

  /**
   * The move's own tracks that light mode's tracks leave out, while those play: each keeps its row
   * among the parts, so the page is as tall in either mode.
   */
  function restingIn(of: Loop): Track[] {
    if (of.set !== "daylight") return [];
    const key = (track: Track) => `${track.part}\u0000${track.property}`;
    const left = of.timed.map((timed) => key(timed.track));
    return move.tracks.filter((track) => {
      const at = left.indexOf(key(track));
      if (at < 0) return true;
      left.splice(at, 1);
      return false;
    });
  }

  /** A part that doesn't play in light mode, as its row says it. */
  const restingWords = (track: Track) => `${track.part}: doesn't play in light mode, where the neon is off`;

  /** What each part's row says in `of`, in the parts' order. */
  function partWords(of: Loop): string[] {
    return [...of.timed.map((timed) => named(timed.track)), ...restingIn(of).map(restingWords)];
  }

  /** A part that doesn't play in light mode: its sample still, under a line saying why. */
  function restingPart(track: Track, room: string | undefined): HTMLElement {
    const box = el("div", "page-part-stage mock");
    partIn(
      box,
      () => {
        const alone = move.sample();
        spread(alone);
        // Only light mode's tracks leave a part resting: its sample is drawn by day alone.
        if (alone instanceof HTMLElement && alone.dataset.probe !== undefined) declare(alone, { only: settings().mode });
        return alone;
      },
      () => [],
    );
    box.inert = true;
    box.setAttribute("aria-hidden", "true");
    return el("div", "page-part-resting", keyOf(null, restingWords(track), "on_surface_variant", room), box);
  }

  /**
   * The legend the other mode plays, unseen under the one playing, so the legend takes the room of
   * the taller of the two and the page is as tall in either mode.
   */
  function legendRoom(): HTMLElement[] {
    const other = loop(move, settings().mode === "light" ? "dark" : "light");
    if (other.set === playing.set) return [];
    const room = legend(other);
    room.className = "page-plot-legend-room";
    room.setAttribute("aria-hidden", "true");
    return [room];
  }

  /** Builds the animations from the move's data, for the settings picked, and goes on at `t`. */
  function build(t: number): void {
    for (const animation of animations) animation.cancel();
    pick(null);
    playing = loop(move);
    animations = playing.timed.flatMap((timed) => animate(stage, timed));
    animations.push(...drawParts());
    loopLits = [];
    loopPart.replaceChildren(loopTable(playing, loopLits));
    key.replaceChildren(legend(playing), ...legendRoom());
    for (const [i, item] of [...key.querySelectorAll(".page-plot-legend .page-plot-key")].entries()) pickable(item, i);
    const at = Math.min(t, playing.total - 1e-3);
    plot.draw(playing, marks(playing), at);
    go(at);
    fit();
  }

  /** Fits the samples to their stages, and shows the 1:1 control while one is wider than its stage. */
  function fit(): void {
    if (!whole.isConnected) return;
    sizeControl.hidden = !refit(fits, oneToOne);
  }

  const playControl = control("Pause", null, () => {
    running = !running;
    playControl.textContent = running ? "Pause" : "Play";
    go(current());
  });
  if (!running) playControl.textContent = "Play";

  /** Stops the player at `t`, as seeking on the plot does. */
  function pause(t: number): void {
    running = false;
    playControl.textContent = "Play";
    go(Math.max(0, Math.min(t, playing.total - 1e-3)));
  }

  const slowControl = control(`Slow ×${SLOW}`, false, () => {
    const t = current();
    slow = !slow;
    slowControl.setAttribute("aria-pressed", String(slow));
    go(t);
  });
  const restart = control("Restart", null, () => {
    running = true;
    playControl.textContent = "Pause";
    go(0);
  });
  const copy = control("Copy as JSON", null, () => {
    void navigator.clipboard.writeText(JSON.stringify(recipe(move), null, 2)).then(() => {
      copy.textContent = "Copied";
      setTimeout(() => {
        copy.textContent = "Copy as JSON";
      }, milliseconds(HOLD));
    });
  });

  const sizeControl = control("1:1", oneToOne, () => {
    oneToOne = !oneToOne;
    sizeControl.setAttribute("aria-pressed", String(oneToOne));
    fit();
    pick(null);
  });
  sizeControl.hidden = true;
  const fullControl = fullScreenMove(move, sample, current, rate);

  const seekTo = (event: PointerEvent) => pause(plot.timeAt(event.clientX));
  bar.addEventListener("pointerdown", (event) => {
    if (!event.isPrimary || event.button !== 0) return;
    // A mark pressed is its exact moment, wherever on its target the pointer is, and stays it: a
    // press on a mark isn't a drag.
    const mark = event.target instanceof Element ? event.target.closest(".page-plot-mark") : null;
    const at = mark?.getAttribute("data-at");
    if (at) {
      pause(Number(at));
      return;
    }
    bar.setPointerCapture(event.pointerId);
    seekTo(event);
  });
  bar.addEventListener("pointermove", (event) => {
    if (bar.hasPointerCapture(event.pointerId)) seekTo(event);
  });
  bar.addEventListener("keydown", (event) => {
    const by = event.shiftKey ? BIG_STEP : 1;
    const t0 = current();
    const at = frameOf(t0);
    // Between two frames' starts, ← goes back to the start of the frame it is in first.
    const back = Math.abs(t0 - at * FRAME) > 1e-6 ? by - 1 : by;
    const to: Record<string, number> = {
      ArrowLeft: Math.max(0, at - back) * FRAME,
      ArrowRight: Math.min(lastFrame(), at + by) * FRAME,
      Home: 0,
      End: lastFrame() * FRAME,
    };
    const t = to[event.key];
    if (t === undefined) return;
    event.preventDefault();
    pause(t);
  });

  const forget = onChange((_, changed) => {
    if (changed.has("reduced") || changed.has("speed") || changed.has("flicker")) build(current());
    else if (changed.has("scale")) plot.draw(playing, marks(playing), current());
  });
  for (const { row, set, index } of picks) pickable(row, index, set);
  // The curves are drawn again with the plot, so the plot listens for them.
  plot.element.addEventListener("pointerover", (event) => {
    const curve = event.target instanceof Element ? event.target.closest(".page-plot-curve-hit") : null;
    pick(curve ? Number(curve.getAttribute("data-pick")) : null);
  });
  plot.element.addEventListener("pointerleave", () => pick(null));
  build(0);

  whole.append(
    el("div", "page-player-words", label(move.name, "body_strong", "on_surface"), prose(move.what)),
    stage,
    el("div", "page-player-controls", playControl, restart, slowControl, copy, sizeControl, ...(fullControl ? [fullControl] : [])),
    bar,
    readout,
    key,
    parts,
    recipePart,
    loopPart,
  );
  // The plot is as wide as the player, and the samples fit its stages: both again when that
  // changes.
  let drawnWidth = 0;
  const resize = new ResizeObserver(() => {
    if (bar.clientWidth === drawnWidth) return;
    drawnWidth = bar.clientWidth;
    plot.draw(playing, marks(playing), current());
    fit();
  });
  resize.observe(bar);
  // Only a player on screen runs: one scrolled away holds where it is.
  const watch = new IntersectionObserver(([entry]) => {
    visible = entry?.isIntersecting ?? false;
    go(current());
  });
  watch.observe(whole);
  const stop = (): void => {
    forget();
    watch.disconnect();
    resize.disconnect();
    forgetLater();
    cancelAnimationFrame(frame);
    for (const animation of animations) animation.cancel();
  };
  players.add(stop);
  return { element: whole, stop };
}

/** When a section's moves play, in the order they are listed. */
const WHEN = [
  ["Arriving", "arrives"],
  ["Leaving", "leaves"],
  ["Between states", "between"],
] as const;

function moves(list: readonly Move[]): HTMLElement {
  return el("div", "page-players", ...list.map((move) => player(move).element));
}

/** The section's moves: listed by when they play, the one picked in the player under the list. */
export function motion(spec: Motion): HTMLElement {
  if (ALL) return el("div", "page-part", ...WHEN.flatMap(([title, key]) => [subheading(title), partOr(spec[key], moves)]));
  const all = WHEN.flatMap(([, key]) => (applies(spec[key]) ? spec[key] : []));
  if (all.length === 0) return el("div", "page-part", ...WHEN.map(([title, key]) => listed(title, spec[key], () => undefined)));
  const slot = el("div", "page-motion-player");
  let playing: Player | null = null;
  const pickers: { readonly set: (index: number) => void; readonly list: readonly Move[] }[] = [];
  const play = (move: Move): void => {
    if (playing) {
      playing.stop();
      players.delete(playing.stop);
    }
    playing = player(move);
    slot.replaceChildren(playing.element);
    for (const each of pickers) each.set(each.list.indexOf(move));
    if (slot.isConnected) relayout(slot);
  };
  const lists = WHEN.map(([title, key]) => listed(title, spec[key], play, pickers));
  play(all[0]!);
  return el("div", "page-part page-motion", el("div", "page-motion-list", ...lists), slot);
}

/** A row of the moves that play `title`'s way, or why none does; a press plays one. */
function listed(
  title: string,
  list: readonly Move[] | DoesntApply,
  play: (move: Move) => void,
  pickers: { readonly set: (index: number) => void; readonly list: readonly Move[] }[] = [],
): HTMLElement {
  const name = el("div", "page-motion-when", label(title, "body_strong", "on_surface"));
  if (!applies(list)) return el("div", "page-motion-group", name, prose(`Doesn't apply: ${list.doesntApply}`, "body", "on_surface_variant"));
  if (list.length === 0) return el("div", "page-motion-group", name, prose("None.", "body", "on_surface_variant"));
  const chips = picker(
    list.map((move) => move.name),
    -1,
    (index) => play(list[index]!),
    `The moves: ${title}`,
  );
  pickers.push({ set: chips.set, list });
  return el("div", "page-motion-group", name, chips.element);
}

/** Every move's recipe on a page, as JSON data: what `dist/motion/PAGE.json` holds. */
export function recipes(spec: Motion): Record<string, unknown> {
  const of = (list: readonly Move[] | DoesntApply) => (applies(list) ? list.map(recipe) : list);
  return { arrives: of(spec.arrives), leaves: of(spec.leaves), between: of(spec.between) };
}
