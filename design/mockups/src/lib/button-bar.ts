// The row of buttons that ends a surface: `kubaos-ui`'s `button_bar::button_bar`,
// `KubaOS.Components`' `ButtonBar` (`docs/design/components/button-bar.md`).
//
// The dismiss button (Cancel, a Text button) at the start and the actions at the end, the one Enter
// presses last: Filled, or Danger on a Danger surface, and any other action before it Tonal.
// Buttons are `space.s8` apart, regular unless the surface asks for small. It has no padding of its
// own: it sits in its surface's padding like any other content, as wide as the room it is given.
// A Text button at its start or end hangs its own padding outside it (`hangs`), so its label sits
// on the content's edge like everything above it, its tube and press fill reaching into the
// surface's padding. Where the dismiss button hangs so, the last action hangs as far at the end, so
// the two end boxes sit the same distance in from the surface's sides; a surface that ends with the
// bar keeps that distance under it too.
//
// A surface may instead set the bar in as one box (`inset`, a dialog's, `lib/dialog.ts`): every
// button in it takes the bar's button padding (`space.s16` at md), a Text one too, and the box
// reaches that far past the content's edges, so both end labels' outer ends are on them. The
// surface keeps its content padding less the button padding under the box, so the box sits as far
// from its foot as from its sides. Nothing hangs in such a bar, one line or stacked.
//
// Where its buttons don't fit on one line, they stack `space.s8` apart, each the bar's full width,
// the one Enter presses on top and the dismiss button at the bottom.

import { button, type Kind, METRICS, type Size } from "./button.ts";
import { row } from "./layout.ts";
import { probe, variant } from "./probe.ts";
import { length } from "./tokens.ts";

export type Tone = "Normal" | "Danger";

export interface Action {
  readonly label: string;
  /** Its kind where the rule's isn't it: the last action is Filled (Danger on a Danger surface), the rest Tonal. */
  readonly kind?: Kind;
  readonly icon?: string;
  readonly disabled?: boolean;
}

export interface ButtonBarOptions {
  /** The button that backs out, at the start: Cancel. */
  readonly dismiss?: string;
  /** The buttons at the end, the one Enter presses last. */
  readonly actions: readonly Action[];
  readonly tone?: Tone;
  /** `Sm` where its surface's controls are small; regular otherwise. */
  readonly size?: Extract<Size, "Sm" | "Md">;
  /**
   * Set in as one box: every button takes the bar's button padding, a Text one too, and the box
   * reaches that far past the content's edges, so the end labels' outer ends are on them. Unset, a
   * Text button at an end hangs its own padding instead.
   */
  readonly inset?: boolean;
}

export interface ButtonBar {
  readonly element: HTMLElement;
  readonly dismiss: HTMLButtonElement | null;
  /** The actions' buttons, in order: the one Enter presses last. */
  readonly actions: readonly HTMLButtonElement[];
}

/** The kind the rule gives the action at `index` of `count`. */
function kindAt(index: number, count: number, tone: Tone): Kind {
  if (index < count - 1) return "Tonal";
  return tone === "Danger" ? "Danger" : "Filled";
}

export function buttonBar(options: ButtonBarOptions): ButtonBar {
  const size = options.size ?? "Md";
  const tone = options.tone ?? "Normal";
  const dismiss = options.dismiss ? button({ label: options.dismiss, kind: "Text", size }) : null;
  const actions = options.actions.map((each, index) =>
    button({
      label: each.label,
      kind: each.kind ?? kindAt(index, options.actions.length, tone),
      size,
      ...(each.icon ? { icon: each.icon } : {}),
      ...(each.disabled ? { disabled: true } : {}),
    }),
  );
  const spacer = probe(document.createElement("span"), { role: "spacer", fill: true });
  spacer.className = "k-fill";
  const inset = options.inset ?? false;
  const buttonPadding = `var(--space-${METRICS[size].padding})`;
  if (inset) for (const each of [dismiss, ...actions]) each?.style.setProperty("--padding", buttonPadding);
  const buttons = row("s8", "centre", ...(dismiss ? [dismiss] : []), spacer, ...actions);
  const line = inset ? buttons : hangs(buttons);
  const bar = document.createElement("span");
  bar.className = "k-button-bar";
  // How far a Text button at its start hangs, which the last action matches at its end.
  bar.style.setProperty("--text-padding", `var(--space-${METRICS[size].textPadding})`);
  bar.toggleAttribute("data-inset", inset);
  // How far an inset bar's box reaches past the content's edges.
  bar.style.setProperty("--button-padding", buttonPadding);
  bar.append(line);
  stackWhenCramped(bar, line);
  return { element: bar, dismiss, actions };
}

/**
 * Marks `line`, a row of buttons that ends a surface, so a Text button at its start or end hangs
 * its own horizontal padding outside it: its label, or its leading symbol, lands on the content's
 * edge. A bar's line is one; so is a footer that holds a note between its buttons.
 */
export function hangs<T extends HTMLElement>(line: T): T {
  line.dataset.hangs = "";
  return line;
}

/**
 * Stacks `bar` while `line`, its buttons on one line, would run past its width, and lays them on
 * one line again once they fit. It measures the line each time the bar's width changes, before the
 * frame is drawn, so a cut line is never seen.
 */
function stackWhenCramped(bar: HTMLElement, line: HTMLElement): void {
  const gap = length("space-s8");
  const mark = (stacked: boolean) => {
    bar.toggleAttribute("data-stacked", stacked);
    probe(bar, { role: "component", name: "ButtonBar", variant: variant(stacked && "stacked"), fixed: { width: false, height: false } });
    probe(line, { role: "layout", axis: stacked ? "y" : "x", gap, align: "centre" });
  };
  // The buttons' own widths, not the line's scroll width: their glow reaches past their edges. A
  // hung Text button's margins are negative, the room it takes past the line's ends.
  const measure = () => {
    mark(false);
    const parts = [...line.children] as HTMLElement[];
    const buttons = parts.filter((each) => !each.classList.contains("k-fill"));
    const gaps = (parts.length - 1) * Number.parseFloat(getComputedStyle(line).columnGap);
    const width = (each: HTMLElement) => {
      const style = getComputedStyle(each);
      return each.offsetWidth + Number.parseFloat(style.marginInlineStart) + Number.parseFloat(style.marginInlineEnd);
    };
    mark(buttons.reduce((sum, each) => sum + width(each), 0) + gaps > line.clientWidth);
  };
  mark(false);
  let width = -1;
  new ResizeObserver(() => {
    if (bar.clientWidth === width) return;
    width = bar.clientWidth;
    measure();
  }).observe(bar);
  // The labels' widths change once their font has loaded, while the bar's width doesn't.
  void document.fonts.ready.then(measure);
}
