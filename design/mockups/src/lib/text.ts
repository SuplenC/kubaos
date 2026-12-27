// Text in a type style: `kubaos-ui`'s `text::text`. Its box is as wide as the words' advances,
// rounded up to a device pixel (`.k-text` in `lib.css`), and its style's line tall.
//
// The advances are measured as iced lays text out: plain ASCII unkerned, with no ligatures, and
// anything else shaped with kerning. They are measured at 64 times the size, or as many times as a
// font may be large, where the canvas's rounding is under a thousandth of a pixel, in logical
// pixels, which the box scales. A style with tabular figures is measured laid out in the page, as
// the canvas has no font features.

import { probe } from "./probe.ts";
import { length, names } from "./tokens.ts";

/** A type style, by its name in `design/tokens.toml`. */
export type TypeStyle =
  | "clock_rest" | "clock" | "clock_place" | "clock_date" | "hero" | "hero_number" | "display" | "title" | "headline" | "heading" | "subheading"
  | "body_large" | "body" | "body_strong" | "button_large" | "button" | "button_small" | "label"
  | "label_number" | "small" | "caption" | "accent" | "workspace_digit" | "mono" | "keycap" | "mono_large";

const PRECISION = 64;
/** HAZARD: Chromium clamps a font's size to 10000 px, on a canvas and in a page. A measure past it reads short. */
const LARGEST_FONT = 10000;

let canvas: CanvasRenderingContext2D | null = null;
const widths = new Map<string, number>();

/** A style's font as a measure takes it, and how many times its size that is. */
interface Meter {
  readonly font: string;
  readonly times: number;
}

const fonts = new Map<TypeStyle, Meter>();

/**
 * A style's font as the canvas takes it, at as near `PRECISION` times its size as a font may be
 * large: its tokens read on the root, which is at scale 1, so the size is in logical pixels.
 */
function font(style: TypeStyle): Meter {
  const known = fonts.get(style);
  if (known !== undefined) return known;
  const meter = document.createElement("div");
  meter.style.cssText = `position:absolute;visibility:hidden;width:var(--type-${style}-size)`;
  document.documentElement.append(meter);
  const size = meter.getBoundingClientRect().width;
  meter.remove();
  const read = (name: string) =>
    getComputedStyle(document.documentElement).getPropertyValue(`--type-${style}-${name}`).trim();
  const times = Math.min(PRECISION, Math.floor(LARGEST_FONT / size));
  const made = { font: `${read("weight")} ${size * times}px ${read("family")}`, times };
  fonts.set(style, made);
  return made;
}

/** Forgets every width and font measured: the tokens changed. */
export function forgetWidths(): void {
  widths.clear();
  masses.clear();
  fonts.clear();
  tabulars.clear();
  widest.clear();
}

/** Whether iced shapes `words`: anything but plain ASCII. */
export function shaped(words: string): boolean {
  return /[^\x00-\x7f]/.test(words);
}

/**
 * `words` in the runs iced shapes one at a time, kerning inside each alone: shaped, a run ends
 * after a slash before a letter, where iced lets a line end.
 */
function runs(words: string, shape: boolean): string[] {
  return shape ? words.split(/(?<=\/)(?=[A-Za-z\u00c0-\u024f])/) : [words];
}

/** The width `words` need in `style`, in logical pixels. */
export function advance(style: TypeStyle, words: string): number {
  const key = `${style}|${words}`;
  const known = widths.get(key);
  if (known !== undefined) return known;
  const shape = shaped(words);
  const measure = tabular(style) ? laidOut : measured;
  const width = runs(words, shape).reduce((sum, run) => sum + measure(style, run, shape), 0) / font(style).times;
  widths.set(key, width);
  return width;
}

const tabulars = new Map<TypeStyle, boolean>();

/**
 * Whether `style` draws its figures tabular (OpenType `tnum`), read once: reading the root's style
 * brings the whole page's style up to date, and every new label is measured while a page is drawn.
 */
function tabular(style: TypeStyle): boolean {
  const known = tabulars.get(style);
  if (known !== undefined) return known;
  const read = getComputedStyle(document.documentElement).getPropertyValue(`--type-${style}-features`).trim() !== "normal";
  tabulars.set(style, read);
  return read;
}

/** `words`' advance at `font(style).times` its size, measured on the canvas. */
function measured(style: TypeStyle, words: string, shape: boolean): number {
  canvas ??= document.createElement("canvas").getContext("2d");
  if (!canvas) throw new Error("no 2D canvas to measure text with");
  canvas.font = font(style).font;
  canvas.fontKerning = shape ? "normal" : "none";
  canvas.textRendering = shape ? "optimizeLegibility" : "optimizeSpeed";
  return canvas.measureText(words).width;
}

/** `words`' advance at `font(style).times` its size, laid out with the style's features. */
function laidOut(style: TypeStyle, words: string, shape: boolean): number {
  const meter = document.createElement("span");
  meter.style.cssText = "position:absolute;visibility:hidden;white-space:pre";
  meter.style.font = font(style).font;
  meter.style.fontFeatureSettings = `var(--type-${style}-features)`;
  meter.style.fontKerning = shape ? "normal" : "none";
  meter.style.fontVariantLigatures = shape ? "normal" : "none";
  meter.textContent = words;
  document.documentElement.append(meter);
  const width = meter.getBoundingClientRect().width;
  meter.remove();
  return width;
}

const figures = new Map<TypeStyle, number>();

/**
 * The advance of `style`'s own proportional 0, in logical pixels: the room a number that changes
 * in place gives each of its figures (`RollingNumber`).
 */
export function figureAdvance(style: TypeStyle): number {
  const known = figures.get(style);
  if (known !== undefined) return known;
  const meter = document.createElement("span");
  meter.style.cssText = "position:absolute;visibility:hidden;white-space:pre";
  meter.style.font = font(style).font;
  meter.textContent = "0";
  document.documentElement.append(meter);
  const width = meter.getBoundingClientRect().width / font(style).times;
  meter.remove();
  figures.set(style, width);
  return width;
}

const widest = new Map<string, number>();

/** The step the browser rounds a laid out width up to, in CSS pixels: it holds no ink. */
export const LAYOUT_UNIT = 1 / 64;

/**
 * The widest of `glyphs` in `style`, in logical pixels: a slot that holds any of them (a kanji
 * numeral's, `RollingNumber`). Each is taken at the widest of its advance and its width as the
 * page lays it out, measured large and at its own size, less the layout unit the page rounds its
 * width up to: a glyph from a fallback font comes out a hair apart between them.
 */
export function widestGlyph(style: TypeStyle, glyphs: string): number {
  const key = `${style} ${glyphs}`;
  const known = widest.get(key);
  if (known !== undefined) return known;
  const { font: large, times } = font(style);
  const own = large.replace(/([\d.]+)px/, (_, size: string) => `${Number(size) / times}px`);
  const meters = [large, own].map((each) => {
    const meter = document.createElement("span");
    meter.style.cssText = "position:absolute;visibility:hidden;white-space:pre";
    meter.style.font = each;
    document.documentElement.append(meter);
    return meter;
  });
  let most = 0;
  for (const glyph of glyphs) {
    for (const meter of meters) meter.textContent = glyph;
    most = Math.max(most, meters[0]!.getBoundingClientRect().width / times, meters[1]!.getBoundingClientRect().width - LAYOUT_UNIT, advance(style, glyph));
  }
  for (const meter of meters) meter.remove();
  widest.set(key, most);
  return most;
}

/** Sets `element`'s font to `style`'s. */
export function typeset(element: HTMLElement, style: TypeStyle): void {
  for (const [property, token] of [
    ["--t-size", "size"],
    ["--t-line", "line"],
    ["--t-weight", "weight"],
    ["--t-family", "family"],
    ["--t-features", "features"],
  ] as const) {
    element.style.setProperty(property, `var(--type-${style}-${token})`);
  }
}

/** Where a line's ink sits: its centre's height above the baseline in ems, and how much ink. */
interface Mass {
  readonly height: number;
  readonly ink: number;
}

const masses = new Map<string, Mass>();
/** The size the ink is drawn at to be weighed, in pixels: enough rows to place its centre finely. */
const WEIGHED_AT = 64;
/** Where a weighed line's baseline is, down its canvas. */
const BASELINE = Math.round(WEIGHED_AT * 1.5);
/**
 * The widest slice of a line drawn at once to be weighed, in pixels. HAZARD: a canvas sized past
 * Chromium's limit (between 40,000 and 70,000 pixels wide at this height) stops drawing for good,
 * so every line weighed after it weighs nothing and rides up in its box; a dialog's long message
 * is over 90,000 pixels at `WEIGHED_AT`.
 */
const SLICE = 4096;
let scale: CanvasRenderingContext2D | null = null;

/**
 * `words` in `style` drawn at `WEIGHED_AT` on its baseline, `WEIGHED_AT * 1.5` down a canvas twice
 * that tall, a slice of at most `SLICE` pixels at a time: `visit` reads each slice's pixels, top
 * to bottom, and its width.
 */
function drawSlices(style: TypeStyle, words: string, visit: (pixels: Uint8ClampedArray, width: number) => void): void {
  scale ??= document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  if (!scale) throw new Error("no 2D canvas to weigh text with");
  const sized = font(style).font.replace(/[\d.]+px/, `${WEIGHED_AT}px`);
  scale.font = sized;
  const whole = Math.max(1, Math.ceil(scale.measureText(words).width));
  for (let from = 0; from < whole; from += SLICE) {
    const width = Math.min(SLICE, whole - from);
    scale.canvas.width = width;
    scale.canvas.height = WEIGHED_AT * 2;
    scale.font = sized;
    scale.fillStyle = "#000";
    scale.textBaseline = "alphabetic";
    scale.fillText(words, -from, BASELINE);
    visit(scale.getImageData(0, 0, width, WEIGHED_AT * 2).data, width);
  }
}

/**
 * Where `words`' ink sits in `style`: the centre of its mass above the baseline, weighed from the
 * glyphs Geist draws, descenders left out. The eye reads a line as centred when that mass is, so
 * "21:47" sits on its figures' middle and "Continue" nearer its lowercase's.
 */
export function inkMass(style: TypeStyle, words: string): Mass {
  const key = `${style}|${words}`;
  const known = masses.get(key);
  if (known !== undefined) return known;
  let sum = 0;
  let moment = 0;
  drawSlices(style, words, (pixels, width) => {
    for (let y = 0; y < BASELINE; y++) {
      let row = 0;
      for (let x = 0; x < width; x++) row += pixels[(y * width + x) * 4 + 3]!;
      sum += row;
      moment += row * (y + 0.5);
    }
  });
  const mass = sum === 0 ? { height: 0, ink: 0 } : { height: (BASELINE - moment / sum) / WEIGHED_AT, ink: sum / 255 / (WEIGHED_AT * WEIGHED_AT) };
  masses.set(key, mass);
  return mass;
}

/**
 * The middle of `words`' ink in `style`, top to bottom, in ems above the baseline, below it
 * counted: where a lone glyph on a square looks centred. A capital's is half its cap height,
 * whatever its strokes weigh, so B, L and K sit alike; an ideograph's takes in what it draws below
 * the baseline.
 */
function inkMiddle(style: TypeStyle, words: string): number {
  const height = WEIGHED_AT * 2;
  let top = height;
  let bottom = -1;
  drawSlices(style, words, (pixels, width) => {
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        if (pixels[(y * width + x) * 4 + 3]! < 128) continue;
        top = Math.min(top, y);
        bottom = Math.max(bottom, y);
        break;
      }
    }
  });
  if (bottom < 0) return 0;
  return (BASELINE - (top + bottom + 1) / 2) / WEIGHED_AT;
}

/**
 * Centres `element`'s line for the eye on the box of its ink rather than its mass: a lone glyph
 * on a tile, as an app's initial, where the eye reads the glyph's outline, not its weight.
 */
export function centreOnInk(element: HTMLElement, style: TypeStyle, words: string): void {
  const middle = inkMiddle(style, words);
  element.style.setProperty("--mass", String(middle));
  element.dataset.mass = String(middle);
}

/**
 * How far `words`' ink starts after its box's left edge in `style`, in ems: a large light figure's
 * side bearing, which an edge measured to the ink rather than the box takes off.
 */
export function inkLeft(style: TypeStyle, words: string): number {
  scale ??= document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  if (!scale) throw new Error("no 2D canvas to weigh text with");
  scale.font = font(style).font.replace(/[\d.]+px/, `${WEIGHED_AT}px`);
  return -scale.measureText(words).actualBoundingBoxLeft / WEIGHED_AT;
}

/** The size `style` is drawn at, in logical pixels. */
function sizeOf(style: TypeStyle): number {
  const meter = font(style);
  return Number.parseFloat(/([\d.]+)px/.exec(meter.font)![1]!) / meter.times;
}

/** Centres `element`'s line for the eye on `words` in `style`, its words now (`.k-text` in `lib.css`). */
export function centreFor(element: HTMLElement, style: TypeStyle, words: string): void {
  const mass = inkMass(style, words);
  element.style.setProperty("--mass", String(mass.height));
  element.dataset.ink = String(mass.ink * sizeOf(style) ** 2);
  element.dataset.size = String(sizeOf(style));
  element.dataset.mass = String(mass.height);
}

/**
 * Lines side by side in one row share one baseline: each is set on the row's mass, every line's
 * weighed by its ink, so a clock pill's date and time don't sit a pixel apart. A row inside a row
 * takes the outer's.
 */
export function shareRows(root: ParentNode): void {
  const rows = [...root.querySelectorAll<HTMLElement>(".k-row")];
  for (const row of rows.reverse()) {
    const lines: HTMLElement[] = [];
    const walk = (at: Element) => {
      for (const child of at.children) {
        if (child.matches(".k-text")) {
          if (!child.matches("[data-wrapped], [data-clamped='lines']") && (child as HTMLElement).dataset.mass !== undefined) lines.push(child as HTMLElement);
        } else if (child.matches(".k-row, .k-figure") || ![...child.classList].some((name) => name.startsWith("k-"))) {
          // Into the row's own wrappers only: another part (a chip beside a chip) keeps its own line.
          walk(child);
        }
      }
    };
    walk(row);
    if (lines.length < 2) continue;
    let ink = 0;
    let moment = 0;
    for (const line of lines) {
      const weight = Number(line.dataset.ink);
      ink += weight;
      moment += weight * Number(line.dataset.mass) * Number(line.dataset.size);
    }
    if (ink === 0) continue;
    const shared = moment / ink;
    for (const line of lines) line.style.setProperty("--mass", String(shared / Number(line.dataset.size)));
  }
}

/** `words` in `style`, in the colour role `color`. */
export function text(words: string, style: TypeStyle, color = "on_surface"): HTMLElement {
  const element = probe(document.createElement("span"), { role: "text" });
  element.className = "k-text";
  element.textContent = words;
  typeset(element, style);
  element.style.setProperty("--natural", String(advance(style, words)));
  centreFor(element, style, words);
  element.style.color = `var(--color-${color})`;
  element.toggleAttribute("data-shaped", shaped(words));
  return element;
}

/**
 * `words` in `style`, in the colour role `color`, broken between words onto as many lines as the
 * room they are given needs, each the style's line tall: a note, a tooltip's body.
 */
export function wrapped(words: string, style: TypeStyle, color = "on_surface"): HTMLElement {
  const element = text(words, style, color);
  element.dataset.wrapped = "";
  return element;
}

/**
 * `words` in `style` kept to `lines` lines in the room they are given, the last one ending in an
 * ellipsis where the words don't fit: `kubaos-ui`'s `text::line` for one, QML's `maximumLines`. Past
 * one line the cut falls after the last whole word that fits with the ellipsis, never inside a word
 * (`wholeWords`).
 */
export function clamped(words: string, style: TypeStyle, color = "on_surface", lines = 1): HTMLElement {
  const element = text(words, style, color);
  element.dataset.clamped = lines === 1 ? "line" : "lines";
  element.style.setProperty("--lines", String(lines));
  if (lines > 1) wholeWords(element, words);
  else cutsShort(element, style);
  return element;
}

const ELLIPSIS = "…";

/** The longest start of `words` that fits in `room` with an ellipsis after it, less any space it ends in. */
function longest(words: string, style: TypeStyle, room: number): string {
  const characters = [...words];
  const cut = (kept: number) => characters.slice(0, kept).join("").trimEnd();
  let fits = 0;
  let over = characters.length;
  while (over - fits > 1) {
    const middle = Math.floor((fits + over) / 2);
    if (advance(style, cut(middle) + ELLIPSIS) <= room + 1e-3) fits = middle;
    else over = middle;
  }
  return cut(fits);
}

/** `element`'s own content without what comes after its first `kept` characters, its runs of colour kept. */
function startOf(element: HTMLElement, kept: number): Node[] {
  const copy = element.cloneNode(true) as HTMLElement;
  let left = kept;
  const walker = document.createTreeWalker(copy, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const run = walker.currentNode as Text;
    run.data = run.data.slice(0, left);
    left -= run.length;
  }
  return [...copy.childNodes];
}

/**
 * Cuts `element`, one line in `style`, after the last character that fits its room with an ellipsis,
 * as the libraries cut theirs, again whenever its width or its words change. The browser's own
 * ellipsis keeps the space a word ended in, and measures the cut on its rounded advances.
 */
export function cutsShort(element: HTMLElement, style: TypeStyle): void {
  let whole = element.cloneNode(true) as HTMLElement;
  let shown = element.textContent;
  const show = (nodes: readonly (Node | string)[], words: string, cut: string | null) => {
    shown = cut ?? words;
    element.replaceChildren(...nodes);
    element.toggleAttribute("data-shaped", shaped(shown));
    if (cut === null) delete element.dataset.words;
    else element.dataset.words = words;
  };
  const restore = () => {
    // Its owner gave it other words since.
    if (element.textContent !== shown) whole = element.cloneNode(true) as HTMLElement;
    const words = whole.textContent ?? "";
    if (element.dataset.words !== undefined) show(startOf(whole, words.length), words, null);
    return words;
  };
  const fit = () => {
    const words = restore();
    // One its owner lets wrap keeps every word.
    if (element.dataset.clamped !== "line" || element.clientWidth === 0) return;
    const room = element.clientWidth / (Number.parseFloat(getComputedStyle(element).getPropertyValue("--scale")) || 1);
    if (advance(style, words) <= room + 1e-3) return;
    const kept = longest(words, style, room);
    show([...startOf(whole, kept.length), ELLIPSIS], words, kept + ELLIPSIS);
  };
  cuts.set(element, { restore, fit });
  new ResizeObserver(fit).observe(element);
}

/** Each line cut short, by its element: its words whole again, and cut to its room again. */
const cuts = new WeakMap<HTMLElement, { readonly restore: () => void; readonly fit: () => void }>();

/** Lays `line` out with all its words, before its owner measures it. */
export function uncut(line: HTMLElement): void {
  cuts.get(line)?.restore();
}

/** Cuts `line` to its room again, once its owner has measured it. */
export function recut(line: HTMLElement): void {
  cuts.get(line)?.fit();
}

/** Each multi-line clamp's fitting, by its element, so an owner that laid it out anew can fit it again. */
const fittings = new WeakMap<HTMLElement, () => void>();

/**
 * Keeps `element`, a multi-line clamp, to the words that fit its `--lines` lines whole, an ellipsis
 * after the last: the most words that fit with the ellipsis, found by halving how many stay. A comma or a colon left at the cut goes with it. It fits
 * again whenever its width or its `--lines` changes, and holds every word when they all fit.
 */
function wholeWords(element: HTMLElement, words: string): void {
  let width = -1;
  let most = -1;
  const fit = (again = false) => {
    const style = getComputedStyle(element);
    const lines = Number.parseFloat(style.getPropertyValue("--lines")) || 1;
    if (!again && element.clientWidth === width && lines === most) return;
    width = element.clientWidth;
    most = lines;
    element.textContent = words;
    const room = lines * Number.parseFloat(style.lineHeight) + 0.5;
    if (element.scrollHeight <= room) return;
    const all = words.split(/\s+/);
    const cut = (count: number) => `${all.slice(0, count).join(" ").replace(/[,;:]$/, "")}…`;
    let low = 1;
    let high = all.length - 1;
    while (low < high) {
      const middle = Math.ceil((low + high) / 2);
      element.textContent = cut(middle);
      if (element.scrollHeight <= room) low = middle;
      else high = middle - 1;
    }
    element.textContent = cut(low);
  };
  element.dataset.words = words;
  fittings.set(element, () => fit(true));
  new ResizeObserver(() => fit()).observe(element);
}

/** Lays every multi-line clamp in `root` out whole again, as its words, before its owner measures it. */
export function unclamp(root: ParentNode): void {
  for (const element of root.querySelectorAll<HTMLElement>("[data-clamped='lines'][data-words]")) element.textContent = element.dataset.words ?? "";
}

/** Fits every multi-line clamp in `root` again, once its owner has measured it. */
export function refit(root: ParentNode): void {
  for (const element of root.querySelectorAll<HTMLElement>("[data-clamped='lines']")) fittings.get(element)?.();
}

/** Pango's markup entities, as their characters. */
function unescapeMarkup(words: string): string {
  return words.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&quot;", '"').replaceAll("&apos;", "'").replaceAll("&amp;", "&");
}

/** `words` in Pango's markup as the characters they show, the tags left out. */
export function markupText(words: string): string {
  return unescapeMarkup(words.replaceAll(/<[^>]+>/g, ""));
}

/**
 * `words` in Pango's markup, wrapped as `wrapped` is: the subset other programs send (zenity's
 * `--text`), `<b>` in `body_strong`'s weight and the text's own colour, `<i>` slanted, `<a href>` in
 * `cold`, underlined, and the entities. Any other tag shows as written. The box is measured by the
 * characters it shows.
 */
export function markup(words: string, style: TypeStyle, color = "on_surface"): HTMLElement {
  const element = wrapped(markupText(words), style, color);
  const parts: Node[] = [];
  const open: HTMLElement[] = [];
  const add = (node: Node) => (open.length > 0 ? open.at(-1)!.append(node) : parts.push(node));
  let at = 0;
  for (const match of words.matchAll(/<(\/?)(b|i|a)(?:\s+href="([^"]*)")?>/g)) {
    if (match.index > at) add(document.createTextNode(unescapeMarkup(words.slice(at, match.index))));
    at = match.index + match[0].length;
    if (match[1]) open.pop();
    else {
      const run = document.createElement(match[2] === "a" ? "a" : "span");
      run.className = `k-markup-${match[2]}`;
      if (match[3]) (run as HTMLAnchorElement).href = match[3];
      add(run);
      open.push(run);
    }
  }
  if (at < words.length) add(document.createTextNode(unescapeMarkup(words.slice(at))));
  element.replaceChildren(...parts);
  return element;
}

/** A run of a text's characters, from `start` up to `end`, drawn in another colour. */
export interface Run {
  readonly start: number;
  readonly end: number;
}

/**
 * `words` with `runs` in the colour role `marked`: the characters a Command menu query matched, as
 * QML's `markup`. The runs are drawn over the measured words, so the box is the plain text's.
 */
export function marked(words: string, style: TypeStyle, color: string, runs: readonly Run[], marked = "primary"): HTMLElement {
  const element = text(words, style, color);
  const characters = [...words];
  let at = 0;
  const parts: Node[] = [];
  for (const run of [...runs].sort((a, b) => a.start - b.start)) {
    if (run.start > at) parts.push(document.createTextNode(characters.slice(at, run.start).join("")));
    const span = document.createElement("span");
    span.textContent = characters.slice(run.start, run.end).join("");
    span.style.color = `var(--color-${marked})`;
    parts.push(span);
    at = run.end;
  }
  if (at < characters.length) parts.push(document.createTextNode(characters.slice(at).join("")));
  element.replaceChildren(...parts);
  return element;
}

/** Every type style, largest first, then by its line. */
export function styles(): TypeStyle[] {
  const measure = (style: TypeStyle) => [length(`type-${style}-size`), length(`type-${style}-line`)] as const;
  return names("type-")
    .filter((name) => name.endsWith("-size"))
    .map((name) => name.slice("type-".length, -"-size".length) as TypeStyle)
    .sort((a, b) => measure(b)[0] - measure(a)[0] || measure(b)[1] - measure(a)[1]);
}

/** Real words for each style, as the surfaces that use it show them. */
export const STYLE_WORDS: Record<TypeStyle, string> = {
  clock_rest: "21:47",
  clock: "21:47",
  clock_place: "東京・月曜日",
  clock_date: " · Monday, 2 November",
  hero: "Welcome",
  hero_number: "64%",
  display: "That's it",
  title: "Pick a disk",
  headline: "Erase the disk?",
  heading: "Network",
  subheading: "Couldn't connect",
  body_large: "Everything on this disk will be erased.",
  body: "KubaOS takes the whole disk and encrypts it.",
  body_strong: "Samsung 990 Pro",
  button_large: "Install",
  button: "Continue",
  button_small: "Show log",
  label: "Passphrase",
  label_number: "72%",
  small: "At least 12 characters",
  caption: "Version 0.4",
  accent: "ようこそ",
  workspace_digit: "1 2 3 4 5",
  mono: "/dev/nvme0n1p2",
  keycap: "Ctrl",
  mono_large: "kubaos update",
};
