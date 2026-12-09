// A question over a dimmed screen: `kubaos-ui`'s `dialog::dialog`, `dialog::prompt` and
// `dialog::scrim`, `KubaOS.Components`' `Dialog` and `Scrim` (`docs/design/components/dialog.md`).
//
// The dialog is `size.dialog` wide, `space.s32` inside at the top and sides, at the content
// radius, on the shell's glass (`lib/glass.ts`), the ladder's step 3 (`lib/elevation.ts`).
// Everything in it starts on that one content edge: its head, the body `space.s16` under it, what
// it lists or asks for (a labelled field) `space.s16` under the body, each across the whole width,
// and its button bar (`lib/button-bar.ts`) `space.s24` under the last, set in as one box (`inset`):
// every button in it takes a regular button's padding, and the box reaches that far into the
// dialog's padding, so both end labels' outer ends are on the content's edges. The dialog's
// padding under the bar is `space.s32` less that padding, so the bar's box is as far from the foot
// as from the sides. A Danger dialog has an edge of `error`, and its lead protagonist is a Danger
// button.
//
// Every dialog's head says who asks: the caller's md IconTile (its icon, else its symbol, else its
// initial; with no caller known, the window symbol), its top on the content's edge, beside the
// caller's name in `heading` over what the title says besides, in `body`, the pair centred on the
// tile and growing downward as the second line wraps. The kind is no symbol: a Warning or an Error
// lights a neon tube along one edge of the dialog (`TUBE_EDGE`) in that kind's colour, its glow
// falling inward and cut by the dialog's edge; by day it is unlit glass. Info stays plain. An Error
// dialog is not a Danger one: nothing is destroyed by answering it, so its rim and its buttons are
// a Normal dialog's; a Danger dialog never lights the tube.
//
// The body is the caller's words, its line breaks kept (a blank line is a line's gap): plain, or
// in Pango's markup (`<b>`, `<i>`, `<a href>` and its entities, `lib/text.ts`'s `markup`), or kept
// to the caller's own lines and spaces in `mono` (`noWrap`), a line longer than the dialog still
// breaking. A dialog that answers itself after a while shows the time left as a timed bar with its
// caption, `space.s16` under the body, emptying to its end.
//
// It is never shorter than `aspect.dialog` of its width: a dialog that asks little gains the room
// above its buttons, which stay at its foot, and its words stay at the top. It is never taller
// than `aspect.dialog_tallest` of its width, nor than its room less `space.s48` above and below,
// so the dimmed screen shows round it; past either only the middle, the body and what follows
// it, scrolls, with no bar of its own, between the title and the buttons, which stay. While more
// of it is above or below, it fades at that edge, as a Scroll's fades do (`lib/scroll.ts`).
//
// The scrim dims everything behind it and takes every press, which does nothing; the dialog sits
// in its middle on whole device pixels. Opening, the keyboard goes into the dialog, onto what it
// asks for, else the lead antagonist (Cancel) on a Danger dialog or one that makes Cancel the
// default, else the lead protagonist; Tab and Shift+Tab go round it and never leave, scrolling what
// they land on into view; the arrows, the page keys, Home and End scroll a middle too tall to show
// whole; Esc is its lead antagonist; closing gives the keyboard back to what opened it.

import { METRICS } from "./button.ts";
import { type Antagonist, buttonBar, type Protagonist, type Tone } from "./button-bar.ts";
import { glass } from "./glass.ts";
import { iconTile } from "./icon-tile.ts";
import { filling, gap, row, stack } from "./layout.ts";
import { probe, variant } from "./probe.ts";
import { captionedBar, progressBar } from "./progress.ts";
import { markup, text, wrapped } from "./text.ts";
import { settings } from "../site/settings.ts";
import { strikeSteps } from "../site/recipe.ts";
import { cubic, durationMs, length } from "./tokens.ts";

export type { Antagonist, Protagonist, Tone } from "./button-bar.ts";

/** What a dialog tells: news or a question, a warning, or an error, the last two by a lit tube. */
export type DialogKind = "Info" | "Warning" | "Error";

/** Who asks: the app's name, and its icon where it has one, else a symbol of its own. */
export interface Caller {
  readonly name: string;
  readonly picture?: string;
  readonly glyph?: string;
}

/**
 * The edge a lit kind's tube runs along: the start edge between its corners, or the top. One
 * choice for every dialog, so the two looks are tried by changing this alone.
 */
export const TUBE_EDGE: "start" | "top" = "start";

/**
 * How a lit kind's tube comes on as the dialog arrives: `steady`, lit as it lands with it (LT0);
 * `rises`, coming up once it has landed, its core then its glow and wash (LT1); `strikes`, once it
 * has landed, flickering on as the neon sign does, then holding (LT2). One choice for every dialog.
 * With reduced motion the tube is simply lit; leaving, it goes with the dialog.
 */
export const TUBE_LIGHTING: TubeLighting = "steady";

export type TubeLighting = "steady" | "rises" | "strikes";

/** One of the tube's lights coming up: which, how long after the dialog starts to arrive, over how long. */
export interface TubeLight {
  readonly light: "--tube-core" | "--tube-glow" | "--tube-wash";
  readonly after: readonly ["long", ...("micro" | "short")[]];
  readonly over: "short" | "medium";
}

/** Each lighting that moves, light by light: both wait for the dialog to land (`long`). */
export const TUBE_LIGHTS: Readonly<Record<Exclude<TubeLighting, "steady">, readonly TubeLight[]>> = {
  rises: [
    { light: "--tube-core", after: ["long"], over: "short" },
    { light: "--tube-glow", after: ["long", "micro"], over: "medium" },
    { light: "--tube-wash", after: ["long", "micro"], over: "medium" },
  ],
  strikes: [
    { light: "--tube-core", after: ["long"], over: "medium" },
    { light: "--tube-glow", after: ["long"], over: "medium" },
    { light: "--tube-wash", after: ["long"], over: "medium" },
  ],
};

/** The kinds another program's dialog lights its tube for. */
const LIT_KINDS: ReadonlySet<DialogKind> = new Set(["Warning", "Error"]);

export interface DialogOptions {
  readonly tone?: Tone;
  /** Info unless named: Warning and Error light the tube, and change nothing else. */
  readonly kind?: DialogKind;
  /** The symbol on the tile of a caller with no icon of its own: a program's `--icon-name`. */
  readonly icon?: string;
  readonly title: string;
  readonly body: string;
  /** The body is Pango's markup: `<b>`, `<i>`, `<a href>` and its entities. */
  readonly markup?: boolean;
  /** The body keeps its own lines, in `mono`. */
  readonly noWrap?: boolean;
  /** Who asks, where it is known: its tile and name head the dialog. */
  readonly caller?: Caller;
  /** The keyboard lands on the lead antagonist, so Enter backs out. */
  readonly defaultCancel?: boolean;
  /** It answers itself: the seconds left of how many, a timed bar and its caption. */
  readonly timeout?: { readonly left: number; readonly of: number };
  /** What it is about, a line each under the body: the files it deletes. */
  readonly lists?: readonly string[];
  /** What it asks for, between the body and the buttons: a labelled field. */
  readonly asks?: HTMLElement;
  /** The buttons that back out, at the start, the lead first: Cancel. */
  readonly antagonists?: readonly Antagonist[];
  /** The buttons that go forward, at the end, the lead first: the one Enter presses. None, with no
   *  antagonist, for a dialog with nothing to answer (a progress). */
  readonly protagonists: readonly Protagonist[];
  /** Drawn with the keyboard on the control it lands on, as a picture of it open. */
  readonly landed?: boolean;
}

/** A dialog, and what closing it by each of its buttons or Esc does. */
export interface Dialog {
  readonly element: HTMLElement;
  /** Puts the keyboard where it lands as the dialog opens. */
  readonly land: () => void;
  /** Called with the button's label, or "Esc", when the dialog is answered. */
  onAnswer: (answer: string) => void;
}

/** The keys that scroll the middle: by a line or a page, and which way, or to an end. */
const SCROLLS: Readonly<Record<string, number>> = { ArrowUp: -1, ArrowDown: 1, PageUp: -1, PageDown: 1, Home: -Infinity, End: Infinity };

/** The controls Tab stops on inside `element`, in reading order. */
function stops(element: HTMLElement): HTMLElement[] {
  return [...element.querySelectorAll<HTMLElement>("[tabindex], button")].filter(
    (each) => each.tabIndex >= 0 && !(each as HTMLButtonElement).disabled && each.getAttribute("aria-disabled") !== "true",
  );
}

export function dialog(options: DialogOptions): Dialog {
  const danger = options.tone === "Danger";
  const surface = glass(document.createElement("span"));
  surface.classList.add("k-dialog");
  surface.dataset.step = "3";
  surface.setAttribute("role", danger ? "alertdialog" : "dialog");
  surface.setAttribute("aria-modal", "true");
  surface.toggleAttribute("data-danger", danger);
  // The padding under its buttons is its side padding less a regular button's own.
  surface.style.setProperty("--action-padding", `var(--space-${METRICS.Md.padding})`);
  const body = options.markup ? markup(options.body, "body", "on_surface_variant") : wrapped(options.body, "body", "on_surface_variant");
  body.classList.add("k-dialog-body");
  body.toggleAttribute("data-no-wrap", options.noWrap ?? false);
  const middle: Element[] = [body];
  if (options.lists) {
    const listed = stack(0, "start", ...options.lists.map((each) => text(each, "body")));
    middle.push(gap("s16"), listed);
  }
  if (options.asks) {
    middle.push(gap("s16"), options.asks);
  }
  if (options.timeout) {
    const { left, of } = options.timeout;
    const timed = captionedBar(progressBar({ fraction: left / of, timed: true }), { words: `Closes in ${left} s`, icon: "timer" });
    timed.classList.add("k-dialog-timeout");
    middle.push(gap("s16"), timed);
  }
  const scroller = stack(0, "start", ...middle);
  scroller.classList.add("k-dialog-scroll");
  scroller.dataset.fades = "";
  const room = document.createElement("span");
  room.className = "k-dialog-middle";
  room.append(scroller);
  const head = callerHead(options, surface);
  const kind = options.kind ?? "Info";
  if (!danger && LIT_KINDS.has(kind)) {
    const lit = tube(kind);
    surface.append(lit);
    if (!options.landed) lightTube(lit);
  }
  const antagonistOptions = options.antagonists ?? [];
  const answered = antagonistOptions.length > 0 || options.protagonists.length > 0;
  const bar = answered
    ? buttonBar({ antagonists: antagonistOptions, protagonists: options.protagonists, tone: options.tone ?? "Normal", inset: true })
    : undefined;
  const antagonists = bar?.antagonists ?? [];
  const protagonists = bar?.protagonists ?? [];
  const dismiss = antagonists[0] ?? null;
  const column = stack(0, "start", head, gap("s16"), room);
  column.classList.add("k-dialog-column");
  if (bar) {
    // What the dialog's least height leaves over goes here, above its buttons.
    const spare = probe(document.createElement("span"), { role: "spacer", fill: true });
    spare.className = "k-dialog-spare";
    bar.element.classList.add("k-dialog-buttons");
    column.append(spare, bar.element);
  } else column.dataset.bare = "";
  surface.append(column);
  showEdges(scroller);

  const result: Dialog = { element: surface, land, onAnswer: () => undefined };

  /** Where the keyboard lands: what it asks for, else the lead antagonist on a Danger dialog or one
   *  that makes Cancel the default, else the lead protagonist. */
  function landing(): HTMLElement | undefined {
    const asked = options.asks ? stops(options.asks)[0] : undefined;
    const lead = protagonists.find((each) => !each.disabled);
    return asked ?? (danger || options.defaultCancel ? (dismiss ?? lead) : (lead ?? dismiss ?? undefined));
  }

  function land(): void {
    landing()?.focus({ focusVisible: true, preventScroll: true } as FocusOptions);
  }

  if (options.landed) {
    const at = landing();
    if (at) at.dataset.pinned = "lit";
    if (at?.classList.contains("k-field")) at.dataset.keyboard = "";
  }

  antagonists.forEach((each, index) => each.addEventListener("click", () => result.onAnswer(antagonistOptions[index]!.label)));
  protagonists.forEach((each, index) => each.addEventListener("click", () => result.onAnswer(options.protagonists[index]!.label)));

  surface.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      result.onAnswer("Esc");
    } else if (event.key === "Tab") {
      const round = stops(surface);
      if (round.length === 0) return;
      const at = round.indexOf(document.activeElement as HTMLElement);
      const next = at < 0 ? 0 : (at + (event.shiftKey ? -1 : 1) + round.length) % round.length;
      round[next]!.focus({ focusVisible: true, preventScroll: true } as FocusOptions);
    } else if (event.key === "Enter" && options.asks?.contains(event.target as Node)) {
      // Enter in the field does what its lead protagonist does.
      if (!event.repeat) protagonists.find((each) => !each.disabled)?.click();
    } else if (event.key in SCROLLS && !options.asks?.contains(event.target as Node) && scroller.scrollHeight > scroller.clientHeight) {
      scrollByKey(event.key);
    } else return;
    event.preventDefault();
    event.stopPropagation();
  });

  /** Where the last key sent the middle, while it is still on its way there. */
  let heading: number | null = null;
  scroller.addEventListener("scrollend", () => (heading = null));
  // A wheel takes over from a key's scroll, so the next key aims from where it lands.
  scroller.addEventListener("wheel", () => (heading = null), { passive: true });

  /**
   * Scrolls the middle as `key` says, from where the last key sent it rather than where a smooth
   * scroll has got to, so keys pressed quickly add up instead of each cutting the last one short.
   */
  function scrollByKey(key: string): void {
    const line = length("type-body-line");
    const step = SCROLLS[key]!;
    const most = scroller.scrollHeight - scroller.clientHeight;
    const from = heading ?? scroller.scrollTop;
    const by = Number.isFinite(step) ? step * (key.startsWith("Page") ? scroller.clientHeight - line : line) : step;
    const to = Math.min(most, Math.max(0, from + by));
    const reduced = surface.closest("[data-reduced]") !== null;
    heading = reduced || to === scroller.scrollTop ? null : to;
    scroller.scrollTo({ top: to, behavior: reduced ? "instant" : "smooth" });
  }

  probe(surface, { role: "component", name: "Dialog", variant: variant(options.tone ?? "Normal"), fixed: { width: true, height: false } });
  return result;
}

/**
 * What a program's title says besides its app's name: the title less the name at its front when
 * " - ", ": ", " – " or " — " follows it ("Steam - Fatal Error" under Steam), nothing when it is the
 * name alone, else the whole title ("Steamworks"). The name is matched in any case.
 */
export function besidesName(title: string, name: string): string {
  const said = title.trim();
  const app = name.trim();
  if (app === "" || said.toLowerCase() === app.toLowerCase()) return app === "" ? said : "";
  if (!said.toLowerCase().startsWith(app.toLowerCase())) return said;
  const rest = said.slice(app.length);
  const parted = /^(?: [-–—] |: )/u.exec(rest);
  return parted ? rest.slice(parted[0].length).trim() : said;
}

/**
 * The head: who asks, as its md tile, its top on the content's edge, beside its name in `heading`
 * over what the title says besides in `body`. One line is centred on the tile; two are centred on
 * it as a pair and wrap downward, the tile staying put. The tile shows the caller's icon, else the
 * program's symbol or the caller's own, else its initial; with no caller known, the window symbol
 * (or the program's own) on the tile and the title alone.
 */
function callerHead(options: DialogOptions, surface: HTMLElement): HTMLElement {
  const caller = options.caller;
  const first = caller ? caller.name : options.title;
  const second = caller ? besidesName(options.title, caller.name) : "";
  const symbol = options.icon ?? caller?.glyph;
  const own = caller?.picture ? {} : symbol ? { glyph: symbol } : caller ? {} : { glyph: "app_window" };
  const tile = iconTile({ name: first, size: "Md", ...(caller?.picture ? { picture: caller.picture } : {}), ...own });
  tile.setAttribute("role", "img");
  tile.setAttribute("aria-label", caller ? caller.name : "");
  const name = wrapped(first, "heading");
  if (second === "") {
    const head = row("s12", "centre", tile, filling(name));
    head.classList.add("k-dialog-head");
    return head;
  }
  // The pair is taller than the tile, and centred on it: its lines reach past the tile above,
  // into the dialog's padding, which gives that much back so the tile's top stays on the edge.
  surface.dataset.lifted = "";
  const slot = document.createElement("span");
  slot.className = "k-dialog-tile";
  slot.append(tile);
  const lines = stack(0, "start", name, wrapped(second, "body", "on_surface_variant"));
  const head = row("s12", "start", slot, filling(lines));
  head.classList.add("k-dialog-head");
  return head;
}

/** The lit kind's tube along `TUBE_EDGE`, with the light it casts inward, cut by the dialog's edge. */
function tube(kind: DialogKind): HTMLElement {
  const cut = document.createElement("span");
  cut.className = "k-dialog-neon";
  cut.dataset.kind = kind;
  cut.dataset.edge = TUBE_EDGE;
  const cast = document.createElement("span");
  cast.className = "k-dialog-neon-cast";
  const line = document.createElement("span");
  line.className = "k-dialog-neon-tube";
  cut.append(cast, line);
  return cut;
}

/**
 * Brings the tube up as `TUBE_LIGHTING` says once the dialog has landed: `rises` eases each light
 * up on `standard`, `strikes` steps them through `neon.strike` (a plain rise with the flicker off).
 * Each light is out until its turn. With reduced motion, or `steady`, it is lit from the start.
 */
function lightTube(cut: HTMLElement): void {
  const { reduced, speed, flicker } = settings();
  if (reduced || TUBE_LIGHTING === "steady") return;
  const strikes = TUBE_LIGHTING === "strikes" && flicker;
  for (const each of TUBE_LIGHTS[TUBE_LIGHTING]) {
    const steps = strikes ? strikeSteps() : [0, 1];
    cut.animate(
      steps.map((value) => ({ [each.light]: value })),
      {
        delay: each.after.reduce((sum, part) => sum + durationMs(part), 0) / speed,
        duration: durationMs(each.over) / speed,
        easing: strikes ? `steps(${steps.length}, jump-none)` : `cubic-bezier(${cubic("easing-standard").join(", ")})`,
        fill: "backwards",
      },
    );
  }
}

/**
 * Marks `scroller` while it has more above (`data-scrolled`) or below (`data-more`) than it shows,
 * as it scrolls and whenever it or what it holds changes size, for its fades.
 */
function showEdges(scroller: HTMLElement): void {
  const mark = () => {
    // A zoomed page scrolls by fractions of a pixel, and its end can be one short of the height.
    scroller.toggleAttribute("data-scrolled", scroller.scrollTop >= 1);
    scroller.toggleAttribute("data-more", scroller.scrollTop + scroller.clientHeight < scroller.scrollHeight - 1);
  };
  scroller.addEventListener("scroll", mark, { passive: true });
  const sizes = new ResizeObserver(mark);
  sizes.observe(scroller);
  for (const each of scroller.children) sizes.observe(each);
}

/** Everything behind a dialog, dimmed: it fills its room and takes every press, which does nothing. */
export function scrim(...content: Element[]): HTMLElement {
  const dim = document.createElement("span");
  dim.className = "k-scrim";
  dim.append(...content);
  return probe(dim, { role: "component", name: "Scrim", variant: "", fixed: { width: false, height: false } });
}

/** `shown` centred in `room` on whole device pixels, the odd one after it. */
export function centreIn(room: HTMLElement, shown: HTMLElement): void {
  shown.style.left = `${Math.floor((room.clientWidth - shown.offsetWidth) / 2)}px`;
  shown.style.top = `${Math.floor((room.clientHeight - shown.offsetHeight) / 2)}px`;
}

/** A dialog laid over a window, and how to answer it from outside, as a timer that runs out does. */
export interface DialogOver {
  readonly room: HTMLElement;
  readonly dialog: Dialog;
  /** Answers it as its button labelled `answer` would, or "Esc". */
  readonly answer: (answer: string) => void;
}

/**
 * `options`' dialog over the window `frame`, as an app asks a question of its own: the scrim across
 * the whole window to its rounded edge and the dialog centred in it, on whole device pixels as the
 * window resizes, and everything else the window holds out of the keyboard's reach until it is
 * answered. Answered, both fade out, the keyboard goes back where it was, and `answered` hears the
 * button's label, or "Esc". Drawn `still`, it is already there with the keyboard where it lands: a
 * sample's picture.
 */
export function dialogOver(frame: HTMLElement, options: DialogOptions, answered: (answer: string) => void, still = false): DialogOver {
  const room = document.createElement("span");
  room.className = "k-dialog-room";
  room.dataset.live = "";
  room.dataset.over = "";
  const dim = scrim();
  const asked = dialog(still ? { ...options, landed: true } : options);
  room.append(dim, asked.element);
  if (still) for (const each of [dim, asked.element]) each.dataset.atRest = "";
  const behind = [...frame.children].filter((each): each is HTMLElement => each instanceof HTMLElement);
  for (const each of behind) each.inert = true;
  frame.append(room);
  // The room has no size until it is on the page, and its size follows the window's.
  const centring = new ResizeObserver(() => centreIn(room, asked.element));
  centring.observe(room);
  const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  let done = false;
  const answer = (said: string) => {
    if (done) return;
    done = true;
    centring.disconnect();
    for (const each of behind) each.inert = false;
    for (const each of [dim, asked.element]) each.dataset.leaving = "";
    // Gone once it has faded, or at once where nothing fades.
    const gone = () => room.remove();
    asked.element.addEventListener("transitionend", (event) => {
      if (event.propertyName === "opacity") gone();
    });
    setTimeout(gone, durationMs("medium") / settings().speed);
    if (opener?.isConnected) opener.focus({ preventScroll: true });
    answered(said);
  };
  asked.onAnswer = answer;
  if (!still) requestAnimationFrame(() => asked.land());
  return { room, dialog: asked, answer };
}
