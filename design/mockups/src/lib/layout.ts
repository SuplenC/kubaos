// The layout primitives a mock is built from: `kubaos-ui`'s `layout` module and `grid`, and
// `KubaOS.Components`' `Page`, `Container`, `Header`, `Section`, `Stack`, `Row`, `Grid`, `Split`,
// `Flow`, `Fill`, `Gap` and `Divider` (`docs/design/components/layout.md`). Every gap, padding and
// fixed size is a token's name, so a mock built from them can't leave the spacing scale. Each child
// is its own box, already whole device pixels wide, so every child starts on one.

import "./layout.css";
import { centredOffset, centreOnPixels, forgetCentring } from "./centre.ts";
import { type Align, probe } from "./probe.ts";
import { text, wrapped } from "./text.ts";
import { length, names, raw } from "./tokens.ts";
import { settings } from "../site/settings.ts";

/** A spacing token's name, `s8`, or 0 for none. */
export type Space = string | 0;

/** Children side by side, `gap` apart, lined up by `align`. */
export function row(gap: Space, align: Align, ...children: Element[]): HTMLElement {
  return layout("x", gap, align, children);
}

/** Children one under another, `gap` apart, lined up by `align`. */
export function stack(gap: Space, align: Align, ...children: Element[]): HTMLElement {
  return layout("y", gap, align, children);
}

/**
 * Lines a row's or a stack's children up by `align` from now on, its probe saying so with it: a
 * layout that stands somewhere else in another state keeps its children and its place in the page.
 */
export function realign(layout: HTMLElement, align: Align): void {
  layout.dataset.align = align;
  layout.dataset.probe = JSON.stringify({ ...(JSON.parse(layout.dataset.probe ?? "{}") as object), align });
}

function layout(axis: "x" | "y", gap: Space, align: Align, children: Element[]): HTMLElement {
  const element = document.createElement("span");
  element.className = axis === "x" ? "k-row" : "k-stack";
  element.dataset.align = align;
  element.dataset.layout = "";
  element.style.setProperty("--gap", spaceOf(gap));
  element.append(...children);
  return probe(element, { role: "layout", axis, gap: gap === 0 ? 0 : length(`space-${gap}`), align });
}

function spaceOf(gap: Space): string {
  return gap === 0 ? "0px" : `var(--space-${gap})`;
}

/** `element` taking the room left along its row, the whole width across its stack, or its cell's height in a grid. */
export function filling<E extends HTMLElement>(element: E): E {
  element.dataset.fill = "";
  return element;
}

/**
 * `part` of a surface, filling its room; words keep their own width and wrap in that room, so
 * their box is the words', as the libraries report it.
 */
export function fillingPart(part: Element): Element {
  return part instanceof HTMLElement && !part.classList.contains("k-text") ? filling(part) : part;
}

/** `words` along a row, as wide as they need up to the room left, where they wrap. */
export function yielding<E extends HTMLElement>(words: E): E {
  words.dataset.yields = "";
  return words;
}

/**
 * `element` taking the height its page or stack has left, shared with the others that do: iced's
 * `height(Extent::Fill)`. A column of lists that runs to the page's foot.
 */
export function fillingHeight<E extends HTMLElement>(element: E): E {
  element.dataset.fillHeight = "";
  return element;
}

/** Room that grows across a row, pushing what follows to its far end; it never grows down. */
export function fill(): HTMLElement {
  const room = document.createElement("span");
  room.className = "k-fill";
  room.dataset.fill = "";
  return probe(room, { role: "spacer", fill: true });
}

/** Empty room of one spacing step both ways, where a stack needs one larger step than its gap. */
export function gap(space: string): HTMLElement {
  const room = document.createElement("span");
  room.className = "k-gap";
  room.style.setProperty("--space", `var(--space-${space})`);
  return probe(room, { role: "spacer", fill: false });
}

/** A hairline across all the room it is given, in the soft outline: `kubaos-ui`'s `layout::divider`. */
export function divider(): HTMLElement {
  const line = document.createElement("span");
  line.className = "k-divider";
  return probe(line, { role: "component", name: "Divider", variant: "", fixed: { width: false, height: false } });
}

/**
 * `element` padded inside its top and bottom by `y` and its sides by `x`, spacing tokens' names:
 * a layout's `padding(Inset::xy(x, y))`.
 */
export function inset<E extends HTMLElement>(element: E, y: Space, x: Space = 0): E {
  element.style.padding = `${spaceOf(y)} ${spaceOf(x)}`;
  return element;
}

/** Children one under another in a room `width` wide (a length's CSS), as wide as it whatever they hold. */
export function within(width: string, ...children: Element[]): HTMLElement {
  const room = stack(0, "start", ...children);
  room.classList.add("k-within");
  room.style.setProperty("--room", width);
  return room;
}

/** The scale an element is drawn at: a CSS pixel in a mock is a device pixel, a logical one is `scale` of them. */
function scaleIn(element: Element): number {
  return Number.parseFloat(getComputedStyle(element).getPropertyValue("--scale")) || settings().scale;
}

/**
 * Splits `width` device pixels less the gaps into `weights`' shares, in whole device pixels, the
 * spare ones to the first columns, so no two differ by more than one past their shares: `kubaos-ui`'s
 * `grid::weighted`.
 */
export function split(width: number, gap: number, weights: readonly number[]): number[] {
  const room = Math.max(0, width - gap * (weights.length - 1));
  const sum = weights.reduce((total, each) => total + each, 0) || 1;
  const widths = weights.map((each) => Math.floor((room * each) / sum));
  let spare = room - widths.reduce((total, each) => total + each, 0);
  for (let index = 0; spare > 0; index = (index + 1) % widths.length, spare--) widths[index]! += 1;
  return widths;
}

export interface GridOptions {
  /** Every row as tall as the tallest: Kōbō's four summary cards, one size. */
  readonly uniformRows?: boolean;
  /** All the height there is, shared between the rows: columns of lists that run to the page's foot. */
  readonly fillHeight?: boolean;
  /** Each row's cells centred down it, on whole device pixels: a label beside a taller value. */
  readonly centred?: boolean;
}

/** `columns` equal columns, `gap` apart both ways, filled row by row. */
export function grid(columns: number, gap: string, children: readonly Element[], options: GridOptions = {}): HTMLElement {
  return weighted(Array.from({ length: Math.max(columns, 1) }, () => 1), gap, children, options);
}

/** Columns as wide as their share of `weights`, `gap` apart: `[1, 3]` is a label column a quarter wide. */
export function splitColumns(weights: readonly number[], gap: string, children: readonly Element[], options: GridOptions = {}): HTMLElement {
  return weighted(weights.length > 0 ? weights : [1], gap, children, options);
}

/**
 * A grid of `weights`' columns. Each column's width, and each row's height where the grid fills
 * its height, is worked out in whole device pixels as `kubaos-ui`'s `Grid` lays them out; a row is
 * as tall as its tallest cell, and a cell that fills (`filling`) is stretched to it, so cards side by
 * side end together.
 */
function weighted(weights: readonly number[], gap: string, children: readonly Element[], options: GridOptions): HTMLElement {
  const box = document.createElement("span");
  box.className = "k-grid";
  box.style.setProperty("--gap", spaceOf(gap));
  box.toggleAttribute("data-uniform", options.uniformRows ?? false);
  if (options.fillHeight) fillingHeight(box);
  box.append(...children);
  const count = weights.length;
  const arrange = () => {
    const scale = scaleIn(box);
    const apart = Math.round(length(`space-${gap}`) * scale);
    // The columns share the room inside its padding.
    const style = getComputedStyle(box);
    const across = box.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    const down = box.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
    box.style.setProperty("--columns", split(Math.floor(across + 1e-3), apart, weights).map((each) => `${each}px`).join(" "));
    const rows = Math.ceil(box.children.length / count);
    if (options.fillHeight && rows > 0) {
      // Each row's share of the height, on a whole device pixel, as iced's `Scale::snap` puts it.
      const share = Math.max(0, Math.round((down - apart * (rows - 1)) / rows));
      box.style.setProperty("--rows", `${share}px`);
    }
    if (options.centred) centreRows(box, count);
  };
  arrangements.set(box, arrange);
  arranging.observe(box);
  return probe(box, { role: "grid", columns: count, gap: length(`space-${gap}`), align: options.centred ? "centre" : "start" });
}

/**
 * Lays `box`'s `count` columns out as equal shares of its width less `gap` (a spacing token's
 * name, or 0) between them, in whole device pixels as `split` gives them, into its `--shares` for its
 * `grid-template-columns`: a part whose cells share a row equally, whose CSS would otherwise put
 * their edges between pixels. The shares follow the box's width.
 */
export function equalShares(box: HTMLElement, count: number, gap: Space): void {
  arrangements.set(box, () => {
    const apart = gap === 0 ? 0 : Math.round(length(`space-${gap}`) * scaleIn(box));
    box.style.setProperty("--shares", split(Math.floor(box.clientWidth + 1e-3), apart, Array.from({ length: Math.max(1, count) }, () => 1)).map((each) => `${each}px`).join(" "));
    // Each cell fills its share: a margin a pass gave it in the columns before is stale.
    for (const cell of box.children) if (cell instanceof HTMLElement) forgetCentring(cell);
  });
  arranging.observe(box);
}

/** How each grid lays its columns and rows out, run as it resizes. */
const arrangements = new WeakMap<Element, () => void>();

/**
 * Every grid's arrangement as it resizes, all in one callback: the columns move what the page's
 * pass centred in them, after it, so their content is centred again in one pass, not one a grid
 * (56 grids on the Control Center's page, each a layout of the whole page).
 */
const arranging = new ResizeObserver((entries) => {
  const boxes = entries.map((entry) => entry.target);
  for (const box of boxes) arrangements.get(box)?.();
  centreOnPixels(...boxes.filter((box) => !boxes.some((other) => other !== box && other.contains(box))));
});

/** Each row's cells centred down it on whole device pixels, an odd spare one after the cell. */
function centreRows(box: HTMLElement, count: number): void {
  const cells = [...box.children] as HTMLElement[];
  for (const cell of cells) cell.style.marginTop = "0px";
  for (let first = 0; first < cells.length; first += count) {
    const line = cells.slice(first, first + count);
    const height = Math.max(...line.map((cell) => cell.offsetHeight));
    for (const cell of line) cell.style.marginTop = `${centredOffset((height - cell.offsetHeight) / 2)}px`;
  }
}

/**
 * Children side by side, `gap` apart both ways, a new line started where the next doesn't fit:
 * chips, tags, checkboxes. Each child is no wider than the room. Its lines tell the geometry check
 * nothing, as iced's wrapping row's don't; each child still says what it is. It is a box that
 * claims nothing, so its children aren't read as the layout's round it, side by side in a stack;
 * parity passes over a box, as over iced's row, which reports none.
 */
export function flow(gap: string, ...children: Element[]): HTMLElement {
  const box = probe(document.createElement("span"), { role: "box" });
  box.className = "k-flow";
  box.style.setProperty("--gap", spaceOf(gap));
  box.append(...children);
  return box;
}

/** The container's steps: from which width, in logical pixels, each padding applies, by its spacing token. */
export function containerSteps(): { readonly from: number; readonly space: string }[] {
  const steps: { from: number; space: string }[] = [];
  for (let i = 0; raw(`container-${i}-from`) !== ""; i++) {
    const padding = length(`container-${i}-padding`);
    const space = names("space-").find((name) => length(name) === padding)?.slice("space-".length);
    if (space === undefined) throw new Error(`the container's padding ${padding} is no spacing step`);
    steps.push({ from: Number(raw(`container-${i}-from`)), space });
  }
  return steps;
}

/** The padding at the sides of a page or a container `width` logical pixels wide: Tailwind's container. */
export function containerPadding(width: number): string {
  const steps = containerSteps();
  return (steps.filter((step) => width >= step.from).at(-1) ?? steps[0]!).space;
}

/** `box` padded at its sides by the container's step for its own width, kept as it resizes. */
function padByWidth(box: HTMLElement): void {
  let shown = containerSteps()[0]!.space;
  let scale: { readonly at: number; readonly is: number } | null = null;
  // The observer hands over the box's width it has already laid out, and the scale is read once
  // for each the page is drawn at, so a page shown again reads nothing back; the padding changes
  // only when its step does.
  const pad = (entries: ResizeObserverEntry[]) => {
    const width = entries.at(-1)?.borderBoxSize[0]?.inlineSize ?? box.clientWidth;
    if (scale?.at !== settings().scale) scale = { at: settings().scale, is: scaleIn(box) };
    const space = containerPadding(width / scale.is);
    if (space === shown) return;
    shown = space;
    box.style.setProperty("--padding", `var(--space-${space})`);
  };
  box.style.setProperty("--padding", `var(--space-${shown})`);
  new ResizeObserver(pad).observe(box);
}

export interface PageOptions {
  /** Nothing behind it, over a surface of its own: Kōbō's glass panel, a pane beside a rail (`layout::page_clear`). */
  readonly clear?: boolean;
}

/**
 * A whole page: the surface, filling the room both ways, with `content` the container padding in
 * at the sides, `space.s32` below its top and `space.s24` above its foot, where a footer's buttons
 * sit.
 */
export function page(content: HTMLElement, options: PageOptions = {}): HTMLElement {
  const box = document.createElement("span");
  box.className = "k-page";
  box.toggleAttribute("data-clear", options.clear ?? false);
  box.append(content);
  padByWidth(box);
  return probe(box, { role: "component", name: "Page", variant: "", fixed: { width: false, height: false, holds: true } });
}

/**
 * A panel's body or a toolbar band: `content` the container padding in at the sides, as wide as the
 * room and as tall as the content, which keeps its own spacing above and below.
 */
export function container(content: HTMLElement): HTMLElement {
  const box = document.createElement("span");
  box.className = "k-container";
  box.append(content);
  padByWidth(box);
  return probe(box, { role: "component", name: "Container", variant: "", fixed: { width: false, height: false, holds: true } });
}

export interface HeaderOptions {
  /** The page's Japanese accent, over the title in `primary`. */
  readonly accent: string;
  readonly title: string;
  /**
   * The line under the title, `space.s8` below. A surface decides once whether its headers have
   * one: given, even empty, the line keeps its height, so nothing under it moves when its words
   * change; left out, there is no line and no room for one.
   */
  readonly subtitle?: string;
  /** Buttons beside the header, centred on its title and subtitle. */
  readonly actions?: readonly Element[];
  /**
   * A small button at the end of the title's line, centred on the title, its end on the page's:
   * a Settings page's hold to reset it all.
   */
  readonly trailing?: Element;
}

/** `heading`, a heading's words, with `trailing` at the end of its line, centred on it, `space.s16` clear. */
function withTrailing(heading: HTMLElement, trailing: Element | undefined): HTMLElement {
  return trailing ? filling(row("s16", "centre", filling(heading), trailing)) : heading;
}

/** The title and the line under it, one block. */
function titled(options: HeaderOptions): HTMLElement[] {
  const title = withTrailing(wrapped(options.title, "title"), options.trailing);
  if (options.subtitle === undefined) return [title];
  const line = options.subtitle === "" ? text("", "body", "on_surface_variant") : wrapped(options.subtitle, "body", "on_surface_variant");
  return [title, gap("s8"), line];
}

/** A page's header: the Japanese accent, the title, and the line under it, `space.s8` below. */
export function header(options: HeaderOptions): HTMLElement {
  const accent = text(options.accent, "accent", "primary");
  const block = options.actions?.length
    ? row("s16", "centre", filling(stack(0, "start", ...titled(options))), row("s8", "centre", ...options.actions))
    : null;
  return componentBox("k-header", block ? stack(0, "start", accent, filling(block)) : stack(0, "start", accent, ...titled(options)), "Header", false);
}

/** A component that is its stack: a header's or a section's box, as wide as its room. */
function componentBox(className: string, content: HTMLElement, name: string, holds: boolean): HTMLElement {
  const box = document.createElement("span");
  box.className = `k-block ${className}`;
  box.append(filling(content));
  return probe(box, { role: "component", name, variant: "", fixed: holds ? { width: false, height: false, holds: true } : { width: false, height: false } });
}

/** A section's heading with a small button at the end of its line: a Settings sub-section's hold to reset it. */
export interface Heading {
  readonly words: string;
  readonly trailing?: Element;
  /** A tip about the whole part (`tip` in `lib/banner.ts`): the first of its content. */
  readonly tip?: Element;
}

/**
 * A titled part of a page: its heading, with a small button at the end of its line if it has one,
 * an optional line `space.s4` under it, then its content `space.s16` below, a tip about the whole
 * part first, `space.s16` from what follows.
 */
export function section(heading: string | Heading, body: string | undefined, ...content: Element[]): HTMLElement {
  const named = typeof heading === "string" ? { words: heading } : heading;
  const lines = [
    withTrailing(wrapped(named.words, "heading"), named.trailing),
    ...(body === undefined ? [] : [wrapped(body, "body", "on_surface_variant")]),
  ];
  const view = stack("s16", "start", filling(stack("s4", "start", ...lines)), ...[...(named.tip ? [named.tip] : []), ...content].map((part) => (part instanceof HTMLElement ? filling(part) : part)));
  return componentBox("k-section", view, "Section", true);
}
