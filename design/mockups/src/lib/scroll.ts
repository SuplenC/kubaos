// A page's or a panel's content taller than its room: `kubaos-ui`'s `layout::scroll`,
// `KubaOS.Components`' `Scroll` and `HeaderFade` (`docs/design/components/scroll.md`).
//
// A scroll has no edge of its own, so it reaches past its box into the room around it: as far as a
// glow reaches (`focus.far`) at its sides, and above and below up to the part of the panel there
// and never less than a glow's reach, with its content that far in. The content lines up with what
// is around it, a resting control at its edge keeps its whole glow, content scrolled past its box
// shows in that room and stops at the part beside it, and the window's own edge cuts whatever
// passes it. Where the room below ends at a card's foot (`endsCard`), the reach ends there too, as a
// card at rest cuts nothing itself, and where the room above starts at a card's top (`startsCard`), so
// does the reach above. Content that runs to its end leaves `space.s16` there for the
// thumb: `size.scrollbar` wide on the box's end, a pill in `outline_variant` (`outline` under the
// pointer and while dragged), along its box from top to foot, only while the content is taller than
// its room.
//
// A header fade fades out what scrolls under a panel's header: while the content is scrolled from its
// top, the view's content is masked out over the gap above its box and fades back in over the next
// `space.s16`, rather than being cut flat under the header's words. A mask, never a fill: a lit
// control's tube and glow go with the rest, and the panel's glass shows through unchanged. It spans
// the view's whole reach, and fades in and out over `micro`. A foot fade is its mirror at the
// bottom, over the room below where a page's footer band stands, while more is below.

import "./lists.css";
import { settings } from "../site/settings.ts";
import { probe, scrolls } from "./probe.ts";
import { durationMs, raw } from "./tokens.ts";

export interface ScrollOptions {
  /** Its height, a length's CSS. */
  readonly height: string;
  /**
   * The room above it it reaches into, up to the part there: a spacing token's name, or 0 where
   * its box's edge is the window's, which would cut a thumb reaching past it.
   */
  readonly above?: string | 0;
  readonly below?: string | 0;
  /** The room below ends at a card's foot, which nothing reaches past, a lit control's glow neither. */
  readonly endsCard?: boolean;
  /** The room above starts at a card's top, which nothing reaches past: the content scrolls up to it. */
  readonly startsCard?: boolean;
  /**
   * Content that fits its box is drawn uncut, past the room it reaches into, as on a card with no
   * scroll: a stack of cards whose preview spreads past its end, the bell's peek.
   */
  readonly fitsUncut?: boolean;
  /**
   * No `space.s16` kept at the content's end for the thumb: content that keeps a padding of its
   * own at its end (a page's, a sidebar's), which the thumb floats in.
   */
  readonly noGutter?: boolean;
  /** Scrolled this share of the way down, as a sample of it scrolled. */
  readonly down?: number;
  /** The thumb pinned as under the pointer. */
  readonly thumbPinned?: boolean;
  /** A header fade over the gap above it, that gap (a spacing token's name) tall before it fades. */
  readonly fade?: string;
  /** The header fade pinned shown, as while scrolled. */
  readonly fadePinned?: boolean;
  /**
   * A foot fade: the header fade's mirror over the room below, where a page's footer band stands.
   * What scrolls toward the band fades out over `space.s16` above it while more is below.
   */
  readonly footFade?: boolean;
}

/** What each scroll reads to place its thumb, by its content and its view. */
const placing = new WeakMap<Element, () => () => void>();

/** Reads every scroll in `measures` before it writes any, so many lay a page out once. */
function placeAll(measures: Iterable<() => () => void>): void {
  const writes = [...measures].map((measure) => measure());
  for (const write of writes) write();
}

/**
 * One observer for every scroll: a page of Kōbō's screens laid out 60 times placing them one at a
 * time, each read after the last one's write.
 */
const sizer = new ResizeObserver((entries) => {
  const changed = new Set<() => () => void>();
  for (const entry of entries) {
    const measure = placing.get(entry.target);
    if (measure) changed.add(measure);
  }
  placeAll(changed);
});

/** The scrolls drawn this frame, placed together on the next. */
let queued: (() => () => void)[] = [];

function soon(measure: () => () => void): void {
  if (queued.length === 0)
    requestAnimationFrame(() => {
      const now = queued;
      queued = [];
      placeAll(now);
    });
  queued.push(measure);
}

/** `content` scrolling in a box `options.height` tall, reaching past it. Returns the box and what scrolls. */
export function scroll(content: HTMLElement, options: ScrollOptions): { box: HTMLElement; view: HTMLElement } {
  const box = document.createElement("span");
  box.className = "k-scroll";
  box.style.setProperty("--height", options.height);
  // Room above and below reaches at least as far as a glow, so a lit control at the top or the foot
  // keeps its whole glow; the panel's or the window's edge past it cuts what goes further.
  const reach = (room: string | 0 | undefined) => (room === 0 ? "0px" : room ? `max(var(--space-${room}), var(--focus-far))` : "var(--focus-far)");
  box.style.setProperty("--above", options.startsCard && options.above ? `var(--space-${options.above})` : reach(options.above));
  box.style.setProperty("--below", options.endsCard && options.below ? `var(--space-${options.below})` : reach(options.below));
  box.toggleAttribute("data-no-gutter", options.noGutter ?? false);
  box.toggleAttribute("data-ends-card", options.endsCard ?? false);
  box.toggleAttribute("data-fits-uncut", options.fitsUncut ?? false);
  // What scrolls: content past it is scrolled out of view, not cut.
  const view = scrolls(document.createElement("span"));
  view.className = "k-scroll-view";
  const body = document.createElement("span");
  body.className = "k-scroll-body";
  body.append(content);
  view.append(body);
  const thumb = document.createElement("span");
  thumb.className = "k-scroll-thumb";
  thumb.toggleAttribute("data-pinned", options.thumbPinned ?? false);
  box.append(view, thumb);
  box.toggleAttribute("data-foot-fade", options.footFade ?? false);
  if (options.fade) {
    const fade = headerFade(options.fade);
    box.toggleAttribute("data-fade-pinned", options.fadePinned ?? false);
    box.append(fade);
  }

  /** Reads what the thumb follows, and returns what writes it. */
  function measure(): () => void {
    const height = view.scrollHeight;
    const shown = view.clientHeight;
    const top = view.scrollTop;
    // From the content's own box, not what overflows it: drawn uncut, a spread preview overflows.
    const fits = body.offsetHeight <= shown;
    // The thumb runs along the box, not the room the view reaches into: it starts and ends where
    // the content at rest does, so it never touches the part above or the band below.
    const track = box.clientHeight;
    return () => {
      box.toggleAttribute("data-fits", fits);
      // Content drawn uncut where it fits scrolls nothing, though a spread preview runs past its end.
      const overflow = options.fitsUncut && fits ? 0 : height - shown;
      thumb.toggleAttribute("data-shown", overflow > 1);
      box.toggleAttribute("data-scrolled", top >= 1);
      box.toggleAttribute("data-more", overflow - top >= 1);
      if (overflow <= 1) return;
      const tall = Math.round((track * shown) / height);
      thumb.style.setProperty("--top", `${Math.round(((track - tall) * top) / overflow)}px`);
      thumb.style.setProperty("--tall", `${tall}px`);
    };
  }

  const place = () => measure()();
  view.addEventListener("scroll", place, { passive: true });
  // Either side can change what overflows: the content growing, or the room it shows in, which a
  // panel placed by script sizes after the scroll is drawn.
  placing.set(body, measure);
  placing.set(view, measure);
  sizer.observe(body);
  sizer.observe(view);
  thumb.addEventListener("pointerdown", (event) => {
    event.preventDefault();
    thumb.setPointerCapture(event.pointerId);
    thumb.dataset.dragged = "";
    const ratio = box.offsetHeight / Math.max(1, box.getBoundingClientRect().height);
    const from = event.clientY;
    const start = view.scrollTop;
    const follow = (moved: PointerEvent) => {
      const room = box.clientHeight - thumb.offsetHeight;
      view.scrollTop = start + (((moved.clientY - from) * ratio) / Math.max(1, room)) * (view.scrollHeight - view.clientHeight);
    };
    const end = () => {
      delete thumb.dataset.dragged;
      thumb.removeEventListener("pointermove", follow);
    };
    thumb.addEventListener("pointermove", follow);
    thumb.addEventListener("pointerup", end, { once: true });
    thumb.addEventListener("pointercancel", end, { once: true });
  });
  if (options.down === undefined) soon(measure);
  else
    requestAnimationFrame(() => {
      if (options.down !== undefined) view.scrollTop = Math.round((view.scrollHeight - view.clientHeight) * options.down);
      place();
    });
  probe(box, { role: "component", name: "Scroll", variant: "", fixed: { width: false, height: false, holds: true } });
  return { box, view };
}

/**
 * The fade over the gap between a header and the scroll under it, `gap` (a spacing token's name)
 * clear then `space.s16` fading, shown while `scrolled` is marked on the scroll's box.
 */
export function headerFade(gap = "s16"): HTMLElement {
  const fade = document.createElement("span");
  fade.className = "k-header-fade";
  fade.style.setProperty("--gap", `var(--space-${gap})`);
  return probe(fade, { role: "component", name: "HeaderFade", variant: "", fixed: { width: false, height: false } });
}

/** Scrolls `view` to `top` over `medium` on `standard`, unless a hand on the wheel or the thumb stops it on its way. */
export function glide(view: HTMLElement, top: number): void {
  const from = view.scrollTop;
  // An animation that moves nothing, for its clock and its curve: CSS can't animate a scroll.
  const clock = view.animate([], { duration: durationMs("medium") / settings().speed, easing: raw("easing-standard") });
  const stop = new AbortController();
  for (const hand of ["wheel", "pointerdown"]) view.addEventListener(hand, () => clock.cancel(), { signal: stop.signal, passive: true });
  const step = () => {
    const share = clock.playState === "finished" ? 1 : clock.effect?.getComputedTiming().progress;
    if (clock.playState === "idle" || share === null || share === undefined) return stop.abort();
    view.scrollTop = from + (top - from) * share;
    if (share < 1) requestAnimationFrame(step);
    else stop.abort();
  };
  requestAnimationFrame(step);
}
