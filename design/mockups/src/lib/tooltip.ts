// What a control does, on a card over it while the pointer is over it or the keyboard is on it:
// `kubaos-ui`'s `tooltip::tooltip` and `tooltip::with_tooltip`, `KubaOS.Components`' `Tooltip`
// (`docs/design/components/tooltip.md`). A small card, sized for the small controls it explains:
// its name in `label`, a hint's type and no larger than a small button's label, the body in `small`
// and `on_surface_variant` `space.s4` under it, and what it holds `space.s8` below (its keys, as
// `KeyHints`). The name's own key stands on the name's line. The card is a popover as wide as its
// words, their longest line where they wrap, and `size.tooltip` at most: the shell's glass at the
// control radius, `space.s8` inside above and below and `space.s12` at the sides, on the ladder's
// top step, a tooltip's (`lib/elevation.ts`).
//
// It isn't neon: no line, no glow and no states of its own. It floats `space.s8` above its control,
// starting where the control starts, or below where there is no room above, and fades in and out
// with its control's lit state. It never takes the pointer.
//
// A term in running text takes a card too (`termed`): the word stays in its sentence, dotted under,
// and its card hangs over it while the pointer or the keyboard is on it. The card sits beside the
// sentence, not in it, tied to the word by an anchor, so the sentence's words are only its own.
//
// A card can answer a press instead of a light (`floatingTooltip`'s `shows: "pressed"`): a press shows
// it for two holds, then it goes, and the next press starts it again.

import type { Step } from "./elevation.ts";
import { glass } from "./glass.ts";
import { keycap, keys } from "./keycap.ts";
import { row, stack } from "./layout.ts";
import { probe } from "./probe.ts";
import { text, wrapped } from "./text.ts";
import { milliseconds } from "../site/recipe.ts";
import { length } from "./tokens.ts";
import { settings } from "../site/settings.ts";

/**
 * `content` on a popover `size.menu` wide, on the shell's glass at the control radius: `space.s4`
 * inside round a menu, `space.s12` round anything else. `step` is where it stands on the ladder,
 * which orders what floats over what; the glass draws every step alike. `kubaos-ui`'s
 * `menu::popover`.
 */
export function popover(step: Step, ...content: Element[]): HTMLElement {
  const card = glass(document.createElement("span"));
  card.classList.add("k-popover");
  card.dataset.step = String(step);
  card.append(...content);
  return probe(card, { role: "component", name: "Popover", variant: "", fixed: { width: false, height: false, holds: true } });
}

/** Where a popover stands by its anchor, and how far inside its room it is held. */
export interface Anchoring {
  /** Above its anchor, or below it. */
  readonly side?: "above" | "below";
  /** How far in from the room's sides it is held, in the room's CSS pixels: its padding. */
  readonly inset?: number;
}

/**
 * Stands `card`, laid out absolutely in `room`, by its `anchor`: `space.s8` off the anchor's edge,
 * as a hint or a tooltip floats off its control, centred across it, and held inside `room` by
 * `inset` at either end, on whole pixels. Laid out again whenever its owner asks, as the anchor
 * moves with the room.
 */
export function anchorPopover(card: HTMLElement, anchor: HTMLElement, room: HTMLElement, anchoring: Anchoring = {}): void {
  // In the room's own pixels: its box is scaled by the page's zoom like everything in it.
  const box = room.getBoundingClientRect();
  const ratio = room.offsetWidth / Math.max(1, box.width);
  const at = anchor.getBoundingClientRect();
  const gap = length("space-s8") * settings().scale;
  const inset = anchoring.inset ?? 0;
  const centre = (at.left + at.width / 2 - box.left) * ratio;
  const left = Math.max(inset, Math.min(room.offsetWidth - inset - card.offsetWidth, centre - card.offsetWidth / 2));
  card.style.left = `${Math.round(left)}px`;
  if ((anchoring.side ?? "above") === "above") {
    card.style.top = "auto";
    card.style.bottom = `${Math.round((box.bottom - at.top) * ratio + gap)}px`;
  } else {
    card.style.bottom = "auto";
    card.style.top = `${Math.round((at.bottom - box.top) * ratio + gap)}px`;
  }
}

/** The body's line: quieter than the name, and a short sentence of it on one line. */
const quiet = (body: string): HTMLElement[] => (body === "" ? [] : [wrapped(body, "small", "on_surface_variant")]);

/** Each wrapped text's size once it hugs its longest line, so the change that made is not measured again. */
const hugged = new WeakMap<HTMLElement, { readonly width: number; readonly height: number }>();

/**
 * Makes each of `texts` that breaks onto lines as wide as its longest, which CSS can't: a box whose
 * words wrap keeps all the room it broke them in. Clears, reads, then writes, so all of them lay
 * the page out once.
 */
function hug(texts: Iterable<HTMLElement>): void {
  const all = [...texts];
  for (const each of all) each.style.width = "";
  const measured = all.map((each) => {
    const drawn = each.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(each);
    const right = Math.max(drawn.left, ...[...range.getClientRects()].map((rect) => rect.right));
    // In the text's own pixels: its box is scaled by the page's zoom like everything in it.
    const ratio = drawn.width > 0 ? each.offsetWidth / drawn.width : 0;
    const wraps = each.offsetHeight > 1.5 * Number.parseFloat(getComputedStyle(each).lineHeight);
    return { width: wraps ? Math.ceil((right - drawn.left) * ratio - 0.001) : 0, height: each.offsetHeight };
  });
  all.forEach((each, at) => {
    const size = measured[at]!;
    if (size.width === 0) return;
    hugged.set(each, size);
    each.style.width = `${size.width}px`;
  });
}

/** The texts laid out anew this frame, measured together on the next. */
const unfitted = new Set<HTMLElement>();

const fitter = new ResizeObserver((entries) => {
  for (const { target } of entries) {
    if (!(target instanceof HTMLElement)) continue;
    const size = hugged.get(target);
    if (target.style.width !== "" && size?.width === target.offsetWidth && size.height === target.offsetHeight) continue;
    if (unfitted.size === 0)
      requestAnimationFrame(() => {
        hug(unfitted);
        unfitted.clear();
      });
    unfitted.add(target);
  }
});

/** The card round `words`, raised and floating as every tooltip's. */
function card(words: Element, variant: string): HTMLElement {
  const made = document.createElement("span");
  made.className = "k-tooltip";
  made.append(popover(4, words));
  for (const each of made.querySelectorAll<HTMLElement>(".k-text[data-wrapped]")) fitter.observe(each);
  return probe(made, { role: "component", name: "Tooltip", variant, fixed: { width: false, height: false } }, { floats: true });
}

/** The card: `title`, `body` under it when there is one, and `extra` below. */
export function tooltip(title: string, body: string, extra?: Element): HTMLElement {
  const words = stack("s4", "start", wrapped(title, "label"), ...quiet(body));
  return card(stack("s8", "start", words, ...(extra ? [extra] : [])), "");
}

/**
 * The card for a control with a key of its own: the name in `label` and the key's keycaps
 * `space.s12` after it, on one line, `space.s4` apart, and the body, when there is one, a quiet
 * line `space.s4` under them. Every control that has a key takes it, so a surface can drop its key
 * hints; the keys stay on the name's line, never on a line of their own under the body.
 */
export function keyTooltip(title: string, combination: string, body = ""): HTMLElement {
  const caps = row("s4", "centre", ...keys(combination).map(keycap));
  caps.classList.add("k-tooltip-keys");
  const name = row("s12", "centre", text(title, "label"), caps);
  return card(body === "" ? name : stack("s4", "start", name, ...quiet(body)), "key");
}

/** Where a card floats from its control: above it, or below where there is no room above. */
export type TipSide = "above" | "below";

export interface TipOptions {
  readonly side?: TipSide;
  /** Held inside the window at its end: the control is at the window's end, the card's end on it. */
  readonly held?: boolean;
  /** Shown whatever the pointer and the keyboard do: a sample of the card over its control. */
  readonly shown?: boolean;
}

/**
 * `control` with its card, `tip`, `space.s8` above it (or below), in a room for both: the card shows
 * while the control is hovered, focused from the keyboard or pinned lit, and fades over `short`.
 * The room keeps the card's place, so nothing moves as it comes and goes.
 */
export function withTooltip(control: HTMLElement, tip: HTMLElement, options: TipOptions = {}): HTMLElement {
  const side = options.side ?? "above";
  const room = stack("s8", options.held ? "end" : "start", ...(side === "above" ? [tip, control] : [control, tip]));
  room.classList.add("k-tip-room");
  tip.toggleAttribute("data-shown", options.shown ?? false);
  return room;
}

/** Which of the control's ends a floating card lines up with: its start, or its end near a window's edge. */
export type TipHeld = "start" | "end";

/** When a floating card shows: while its control is lit, or for a while after it is pressed. */
export type TipShows = "lit" | "pressed";

export interface FloatOptions {
  readonly side?: TipSide;
  readonly held?: TipHeld;
  /** Shown whatever the pointer and the keyboard do: a sample of the card over its control. */
  readonly shown?: boolean;
  readonly shows?: TipShows;
  /**
   * The box the card keeps inside, by a selector its control is in (`.k-panel-page`): a card too
   * wide to hang from either end of its control slides over until it fits, as the QML `Tooltip`'s
   * `within` keeps it.
   */
  readonly within?: string;
}

/**
 * `control` with its card, `tip`, floating `space.s8` below it (or above), lined up with its start
 * (or its end, for a control at a panel's end, so the card stays on the panel), taking no room in the
 * layout: the toolbar or header around the control never moves. It shows while the control is
 * hovered, focused from the keyboard or pinned lit, and fades over `short`. Returns the anchor that
 * holds both, which goes where the control would. Over a glass the card is lifted out of it
 * (`liftOutOfGlass`), so its own glass blurs all that is behind it.
 */
export function floatingTooltip(control: HTMLElement, tip: HTMLElement, options: FloatOptions = {}): HTMLElement {
  const anchor = document.createElement("span");
  anchor.className = "k-tip-anchor";
  tip.dataset.side = options.side ?? "below";
  tip.dataset.held = options.held ?? "start";
  tip.toggleAttribute("data-shown", options.shown ?? false);
  anchor.append(control, tip);
  liftOutOfGlass(anchor, control, tip, options.shows === "pressed");
  if (options.within) keepWithin(anchor, tip, options.within);
  if (options.shows === "pressed") {
    anchor.dataset.shows = "pressed";
    let gone = 0;
    control.addEventListener("click", () => {
      window.clearTimeout(gone);
      tip.removeAttribute("data-shown");
      requestAnimationFrame(() => tip.setAttribute("data-shown", ""));
      gone = window.setTimeout(() => tip.removeAttribute("data-shown"), (milliseconds("hold") * 2) / settings().speed);
    });
  }
  return anchor;
}

/** A shell glass: what a backdrop filter draws, and a glass window. */
const GLASS = ".k-glass, .k-glass-rise, .k-glass-window";

/** How many cards have been lifted out of a glass: each one's anchor is named for its place. */
let lifted = 0;

/**
 * Once `anchor` is on a page, moves `tip` out of the glass it lies in, to just after the outermost
 * one, and hangs it from `anchor` by its name (CSS anchor positioning), as it hung inside. A backdrop
 * filter inside another's element sees only what that element draws (its backdrop root): the card's
 * glass would blur the glass's own words alone, and what is under them would read through it. Out
 * there the card blurs all that is behind it, as the shell's tooltip over a card does. Lifted, it
 * shows while `control` is hovered, focused from the keyboard or pinned (`data-lit`), unless it
 * shows when pressed.
 */
function liftOutOfGlass(anchor: HTMLElement, control: HTMLElement, tip: HTMLElement, pressed: boolean): void {
  const lift = (): boolean => {
    let glass = anchor.parentElement?.closest(GLASS);
    if (!glass) return false;
    for (let outer = glass.parentElement?.closest(GLASS); outer; outer = outer.parentElement?.closest(GLASS)) glass = outer;
    const name = `--k-lifted-${++lifted}`;
    anchor.style.setProperty("anchor-name", name);
    tip.style.setProperty("position-anchor", name);
    tip.dataset.lifted = "";
    glass.after(tip);
    if (pressed) return true;
    // Lit as the control is, unless what it opens is open (a select's list, the shortcuts), which
    // is what shows then.
    const light = () =>
      tip.toggleAttribute("data-lit", !anchor.matches("[data-open]") && !control.matches("[data-open]") && (control.matches(":hover, :focus-visible, [data-pinned]") || control.querySelector("[data-pinned]") !== null));
    for (const event of ["pointerenter", "pointerleave", "focusin", "focusout"]) control.addEventListener(event, () => requestAnimationFrame(light));
    new MutationObserver(light).observe(anchor, { attributes: true, attributeFilter: ["data-pinned", "data-open"], subtree: true });
    light();
    return true;
  };
  // Its anchor gone from the page, the card goes with it; hidden with its anchor, it is too.
  const watch = new ResizeObserver(() => {
    if (tip.dataset.lifted === undefined) {
      if (anchor.isConnected && anchor.getClientRects().length > 0 && !lift()) watch.disconnect();
      return;
    }
    if (!anchor.isConnected) {
      tip.remove();
      watch.disconnect();
      return;
    }
    tip.style.display = anchor.getClientRects().length > 0 ? "" : "none";
  });
  watch.observe(anchor);
}

/** Slides `tip` along until it is inside the box `within` names, each time it or that box resizes. */
function keepWithin(anchor: HTMLElement, tip: HTMLElement, within: string): void {
  let watched: Element | null = null;
  const keep = new ResizeObserver(() => {
    const room = anchor.closest(within);
    if (!room) return;
    if (room !== watched) {
      watched = room;
      keep.observe(room);
    }
    tip.style.removeProperty("left");
    tip.style.removeProperty("right");
    const bounds = room.getBoundingClientRect();
    const card = tip.getBoundingClientRect();
    const shift = card.left < bounds.left ? bounds.left - card.left : card.right > bounds.right ? bounds.right - card.right : 0;
    if (shift === 0) return;
    // In the pixels of the box it is placed in, which a screen drawn scaled makes differ from the
    // page's: its anchor, or what holds it once it is lifted out of a glass.
    const from = tip.dataset.lifted === undefined ? anchor : tip.offsetParent instanceof HTMLElement ? tip.offsetParent : document.documentElement;
    const ratio = from.offsetWidth / (from.getBoundingClientRect().width || 1);
    tip.style.left = `${(card.left + shift - from.getBoundingClientRect().left) * ratio}px`;
    tip.style.right = "auto";
  });
  keep.observe(tip);
}

/** How many terms are on the page: each one's anchor is named for its place. */
let terms = 0;

/**
 * `sentence`, a text, with `term` (one of its words, as `term()` makes it) explained on `tip`: the
 * card floats `space.s8` above the word, from its start, over whatever is there, and shows while the
 * word is hovered or focused from the keyboard. Returns the room that holds both, which goes where
 * the sentence would.
 */
export function termed(sentence: HTMLElement, term: HTMLElement, tip: HTMLElement, options: { readonly shown?: boolean } = {}): HTMLElement {
  const name = `--k-term-${++terms}`;
  term.style.setProperty("anchor-name", name);
  tip.style.setProperty("position-anchor", name);
  tip.toggleAttribute("data-shown", options.shown ?? false);
  const room = document.createElement("span");
  room.className = "k-term-room";
  room.append(sentence, tip);
  return room;
}

/** `words` as a term in a sentence: dotted under, and reached by Tab, so its card can be read from the keyboard. */
export function term(words: string): HTMLElement {
  const run = document.createElement("span");
  run.className = "k-term";
  run.tabIndex = 0;
  run.textContent = words;
  return run;
}
