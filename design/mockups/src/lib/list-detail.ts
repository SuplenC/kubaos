// The ListDetail template: a list beside the detail of its selected row
// (`docs/design/components/list-detail.md`), as its two builds draw it today: the Command menu
// (`config/quickshell/modules/menu/Menu.qml`), a panel of the shell sized by its screen, and Kōbō's
// first-boot setup (`crates/kubaos-kobo/src/setup/view/`), an app's window. Its look is
// `list-detail.css`.

import "./list-detail.css";
import { button } from "./button.ts";
import { hangs } from "./button-bar.ts";
import { card } from "./card.ts";
import { centreOnPixels } from "./centre.ts";
import { chip, type ChipKind } from "./chip.ts";
import { type KeyHint, keycap, keyHints, keys } from "./keycap.ts";
import { emptyState } from "./empty-state.ts";
import { field } from "./field.ts";
import { glass } from "./glass.ts";
import { icon } from "./icon.ts";
import { iconTile } from "./icon-tile.ts";
import { container, divider, fill, filling, fillingHeight, flow, gap, header, page, row, stack } from "./layout.ts";
import { type ListRowSpec, scaleOf, scrolled, scrollingList } from "./list.ts";
import { probe, workedOut } from "./probe.ts";
import { scroll } from "./scroll.ts";
import { step, type StepOptions } from "./step.ts";
import { clamped, text, wrapped } from "./text.ts";
import { cubic, length, raw } from "./tokens.ts";
import { settings } from "../site/settings.ts";

/** A duration token in milliseconds at the speed picked, capped at `short` with reduced motion. */
function timed(token: string): number {
  const ms = (name: string) => {
    const value = raw(`duration-${name}`);
    return Number.parseFloat(value) * (value.endsWith("ms") ? 1 : 1000);
  };
  const { reduced, speed } = settings();
  return (reduced ? Math.min(ms(token), ms("short")) : ms(token)) / speed;
}

function curve(token: string): string {
  return `cubic-bezier(${cubic(`easing-${token}`).join(", ")})`;
}

/** A logical length as CSS: whole device pixels, as the panel's measures are. */
function px(logical: number): string {
  return `calc(${logical} * var(--px))`;
}

/** Floored onto the 4 px grid, as the Command menu puts every measure of its panel. */
function onGrid(value: number): number {
  const grid = length("space-s4");
  return Math.floor(value / grid) * grid;
}

// ---------------------------------------------------------------- the Command menu --

/** One Result: its row, and what the pane says of it. */
export interface Result {
  readonly row: ListRowSpec;
  /** What kind of Item it is, and the Alias the query named it by: Application · ff. */
  readonly kind: string;
  /**
   * Its Action panel: the first runs with Enter, the rest by their keys; a Contributed Action names
   * the Extension offering it, which heads its group.
   */
  readonly actions: readonly { readonly title: string; readonly keys: string; readonly group?: string }[];
  /** The keys the row takes, at the pane's foot. */
  readonly hints: readonly KeyHint[];
}

/** The Command menu's measures on a screen `width` × `height` logical pixels big. */
export interface MenuMeasures {
  readonly width: number;
  readonly height: number;
  readonly rows: number;
  readonly body: number;
  /** The pane's width, or 0 where the panel is too narrow for one. */
  readonly pane: number;
  /** The panel's top, two fifths of the room it leaves free. */
  readonly top: number;
}

/**
 * The Command menu's panel on a screen: half the screen's width, from one column to two; rows for
 * about two thirds of its height, eight to fourteen, each `size.row_two_line` and `space.s4`; the
 * pane where the panel is as wide as a dialog beside a rail, two fifths of the room and a rail at
 * the least. `fit` lets it take fewer than eight rows where eight would run past the screen.
 */
export function menuMeasures(screenWidth: number, screenHeight: number, fit = false): MenuMeasures {
  const padding = length("space-s16");
  const space = length("space-s12");
  const column = length("size-column");
  const width = Math.max(column, Math.min(column * 2, onGrid(screenWidth / 2)));
  const pane = width >= length("size-dialog") + length("size-rail") ? Math.max(length("size-rail"), onGrid((width - padding * 2 - space) * 0.4)) : 0;
  const pitch = length("size-row_two_line") + length("space-s4");
  const chrome = padding * 2 + space * 3 + length("size-control_md") + length("size-control_sm");
  const wanted = Math.floor((screenHeight * 0.64 - chrome) / pitch);
  const least = fit ? Math.max(1, Math.min(8, Math.floor((screenHeight - chrome + length("space-s4")) / pitch))) : 8;
  const rows = Math.max(least, Math.min(14, wanted));
  const body = rows * pitch - length("space-s4");
  const height = chrome + body;
  return { width, height, rows, body, pane, top: onGrid((screenHeight - height) * 0.4) };
}

/**
 * The pane's mark, in the row's order: the app's own picture, bare at `icon.s48` as the shell draws
 * it, else the Result's symbol, or for an app shown by its initial, the lg IconTile with that
 * initial, its row's tile at the pane's size.
 */
function paneMark(row: ListRowSpec): Element {
  if (row.picture) {
    const picture = document.createElement("img");
    picture.className = "k-menu-pane-picture";
    picture.alt = "";
    picture.src = row.picture;
    return picture;
  }
  if (row.initial !== undefined) return iconTile({ name: row.initial, size: "Lg" });
  return icon(row.icon ?? "search", "var(--icon-s48)", "var(--color-primary)");
}

/** What the pane shows of a Result: its mark, words and kind, its Actions, and its keys. */
function paneContent(result: Result): HTMLElement {
  const top = stack(
    0,
    "start",
    paneMark(result.row),
    gap("s16"),
    filling(clamped(result.row.title, "heading", "on_surface", 3)),
    gap("s4"),
    ...(result.row.subtitle ? [filling(clamped(result.row.subtitle, "body", "on_surface_variant", 4))] : []),
    gap("s8"),
    text(result.kind, "label", "on_surface_variant"),
  );
  // Each Action's line, with the name of its group over the first of a group.
  const actions = result.actions.map((action, index) => {
    const line = row("s8", "centre", filling(clamped(action.title, "body", index === 0 ? "on_surface" : "on_surface_variant")), ...(action.keys ? [row("s4", "centre", ...keys(action.keys).map(keycap))] : []));
    const heads = action.group !== undefined && action.group !== result.actions[index - 1]?.group;
    return heads ? [stack(0, "start", gap("s8"), text(action.group ?? "", "label", "on_surface_variant")), line] : [line];
  });
  const list = stack("s8", "start", text("Actions", "label", "on_surface_variant"), ...actions.flat().map(filling));
  // More Actions than the pane has room for 16 above the keys are left out whole, as a hint that
  // doesn't fit the pane's width is.
  const cut = document.createElement("span");
  cut.className = "k-menu-pane-actions";
  cut.append(filling(list));
  keepActionsToRoom(cut, actions);
  const content = stack(0, "start", filling(top), gap("s24"), filling(cut), fillingHeight(document.createElement("span")), gap("s16"), keyHints(result.hints, { room: "100%" }));
  content.classList.add("k-menu-pane-content");
  return content;
}

/**
 * Leaves out each Action of `room` that would pass its foot, and every one after it, its group's
 * name with it: all are laid out in the room, which shrinks to what is left over the keys, and
 * those whose line ends past it go. Laid out again whenever the room changes size.
 */
function keepActionsToRoom(room: HTMLElement, actions: readonly (readonly HTMLElement[])[]): void {
  const fit = () => {
    for (const parts of actions) for (const part of parts) part.style.display = "";
    const foot = room.getBoundingClientRect().bottom;
    const past = actions.findIndex((parts) => (parts.at(-1)?.getBoundingClientRect().bottom ?? 0) > foot + 0.5);
    if (past >= 0) for (const parts of actions.slice(past)) for (const part of parts) part.style.display = "none";
  };
  new ResizeObserver(fit).observe(room);
}

/**
 * The pane: the selected Result on a card. A move of the selection crossfades it over `short` on
 * `standard`; nothing selected, its empty state.
 */
function pane(width: number): { box: HTMLElement; show: (result: Result | null, fade: boolean) => void } {
  const room = document.createElement("span");
  room.className = "k-menu-pane-room";
  const box = card({ body: [room] });
  box.classList.add("k-menu-pane");
  workedOut(box, "size-rail").style.width = px(width);
  let shown: HTMLElement | null = null;
  const show = (result: Result | null, fade: boolean) => {
    const next = result ? paneContent(result) : emptyPane();
    room.append(next);
    const old = shown;
    shown = next;
    if (!old) return;
    if (!fade) {
      old.remove();
      return;
    }
    const timing = { duration: timed("short"), easing: curve("standard") };
    next.animate([{ opacity: 0 }, { opacity: 1 }], timing);
    old.animate([{ opacity: 1 }, { opacity: 0 }], timing).finished.then(() => old.remove(), () => old.remove());
  };
  return { box, show };
}

function emptyPane(): HTMLElement {
  const words = stack("s4", "centre", text("Nothing selected", "subheading"), wrapped("Pick a row and it shows up here.", "body", "on_surface_variant"));
  const content = stack("s16", "centre", icon("manage_search", "var(--icon-s32)", "var(--color-on_surface_variant)"), words);
  content.classList.add("k-menu-pane-content");
  content.dataset.empty = "";
  return content;
}

/** The list's room with no Results, `height` tall: its empty state, centred down it. */
function noResults(height: string, query: string): HTMLElement {
  const typed = query !== "";
  const room = document.createElement("span");
  room.className = "k-menu-empty";
  room.style.height = height;
  room.append(
    emptyState({
      icon: "search_off",
      title: typed ? "No results" : "Nothing here yet",
      body: typed ? "Nothing matches that. Fewer letters, or check the spelling." : "This list is empty. Come back when it isn't.",
    }),
  );
  return room;
}

export interface MenuOptions {
  readonly results: readonly Result[];
  /** The screen it opens on, in logical pixels; the toolbar's window, where none is given. */
  readonly screen?: { readonly width: number; readonly height: number };
  /** Rows shown, in place of what the screen gives: a sample of a few, on a panel without the pane. */
  readonly rows?: number;
  /** What is typed in the field. */
  readonly query?: string;
  /** The row selected, by its index. */
  readonly current?: number;
  /** The head's row in place of the search field: a View's Back and filter or title, an app's chip. */
  readonly head?: HTMLElement;
  /** Under the head, `space.s12` clear: the jobs still running. */
  readonly under?: HTMLElement;
  /** Over the Results in the list's room, `space.s12` clear: an app's intro card. */
  readonly above?: HTMLElement;
  /** The body in place of the Results and the pane: a form, a detail or a progress View. */
  readonly body?: HTMLElement;
  /** The footer's line in place of the keys: a question, a failure, the problems. */
  readonly footer?: HTMLElement;
  /** The footer's keys beside the pane, in place of select, Actions and Esc's. */
  readonly hints?: readonly KeyHint[];
  /** Over the body's foot, `space.s12` clear of the footer's hairline: the Action panel, a Toast. */
  readonly over?: readonly HTMLElement[];
  /** What taking a Result does, by its index: Enter or a click runs its first Action. */
  readonly onTake?: (index: number) => void;
}

/**
 * The Command menu's panel: the shell's glass at a card's corner, `space.s16` inside, so the pane's
 * corners run concentric with its own, and `space.s12` between its parts: the search field, the body (the Results beside the
 * pane where it fits), and under a hairline across the panel the footer, a small control tall,
 * holding the keys. The field keeps the keyboard and hands ↑ ↓, Page Up and Down, Ctrl+N/P and
 * Enter to the list.
 */
export function commandMenu(options: MenuOptions, measures: MenuMeasures): HTMLElement {
  // A sample of a few rows only where the pane doesn't show: beside it the body keeps the screen's
  // rows, eight at the least, which the pane's symbol, words, Actions and keys are drawn to fit.
  const few = measures.pane > 0 && !options.body ? undefined : options.rows;
  const pitch = length("size-row_two_line") + length("space-s4");
  const body = few ? few * pitch - length("space-s4") : measures.body;
  // The panel keeps its height while jobs run, as the shell's does: their lines take the body's room.
  const held = options.under !== undefined;
  const room = held ? "100%" : px(body);
  const search = field({ placeholder: "Search apps, projects and windows. Sums work too", icon: "search", ...(options.query ? { value: options.query } : {}), pinned: "lit" });
  const above = options.above ? [filling(options.above), gap("s12")] : [];
  const list = scrollingList(
    options.results.map((each) => ({ ...each.row, named: true })),
    { height: options.above ? "100%" : room, slides: true, current: options.current ?? 0, fieldKeys: true, vimKeys: false, ...(options.onTake ? { onTake: options.onTake } : {}) },
  );
  const shown = options.results.length > 0 ? list : noResults(room, options.query ?? "");
  const results = stack(0, "start", ...above, options.above ? fillingHeight(filling(shown)) : filling(shown));
  if (options.above || held) results.style.height = room;
  const parts: Element[] = [filling(results)];
  const shownPane = measures.pane > 0 && !options.body ? pane(measures.pane) : null;
  if (shownPane) parts.push(shownPane.box);
  const middle = options.body ? stack(0, "start", filling(fillingHeight(options.body))) : row("s12", "start", ...parts);
  middle.classList.add("k-menu-body");
  middle.dataset.slides = "";
  if (held) fillingHeight(middle);
  else middle.style.height = px(body);
  const escape: KeyHint = ["Esc", options.query ? "Clear" : "Close"];
  const hints: readonly KeyHint[] = shownPane ? (options.hints ?? [["↑↓", "Select"], ["⌃K", "Actions"], escape]) : (options.hints ?? options.results[options.current ?? 0]?.hints ?? [escape]);
  const rule = document.createElement("span");
  rule.className = "k-menu-rule";
  rule.append(divider());
  // A hint that would pass the footer's end is left out whole, never cut through a keycap.
  const foot = row(0, "centre", options.footer ?? keyHints(hints, { room: "100%" }));
  foot.classList.add("k-menu-footer");
  const panel = glass(document.createElement("span"));
  panel.classList.add("k-command");
  // A whole surface, drawn as it is laid out wherever it is shown.
  panel.dataset.whole = "";
  panel.tabIndex = 0;
  workedOut(panel, "size-column").style.width = px(measures.width);
  if (held) panel.style.height = px(measures.height - measures.body + body);
  const head = options.head ?? search;
  panel.append(stack("s12", "start", filling(head), ...(options.under ? [filling(options.under)] : []), filling(middle), rule, filling(foot)));
  if (options.over?.length) {
    const over = document.createElement("span");
    over.className = "k-menu-over";
    over.append(...options.over);
    panel.append(over);
  }
  if (shownPane) {
    let at = options.current ?? 0;
    shownPane.show(options.results[at] ?? null, false);
    new MutationObserver(() => {
      const index = [...list.querySelectorAll(".k-list-row")].findIndex((each) => each.hasAttribute("data-current"));
      if (index < 0 || index === at) return;
      at = index;
      shownPane.show(options.results[at] ?? null, true);
    }).observe(list, { attributes: true, attributeFilter: ["data-current"], subtree: true });
  }
  panel.addEventListener("keydown", (event) => {
    const typed = event.target instanceof Node && event.target !== panel && head.contains(event.target);
    if ((event.target !== panel && !typed) || event.key === "Tab") return;
    event.preventDefault();
    list.dispatchEvent(new KeyboardEvent("keydown", { key: event.key, ctrlKey: event.ctrlKey, repeat: event.repeat }));
  });
  return probe(panel, { role: "component", name: "ListDetail", variant: "menu", fixed: { width: false, height: false, holds: true } });
}

/**
 * The Command menu on a screen of the toolbar's window size, over `wallpaper` where it is given:
 * its panel's measures follow the screen as it resizes, centred across it and two fifths of the way down the room it leaves.
 */
export function menuOnScreen(options: MenuOptions, wallpaper?: string): HTMLElement {
  const screen = document.createElement("span");
  screen.className = "k-menu-screen";
  const picture = document.createElement("img");
  picture.className = "k-menu-wallpaper";
  picture.alt = "";
  if (wallpaper) picture.src = wallpaper;
  let drawn = "";
  new ResizeObserver(() => {
    const scale = Number.parseFloat(getComputedStyle(screen).getPropertyValue("--scale")) || settings().scale;
    const width = screen.clientWidth / scale;
    const height = screen.clientHeight / scale;
    const measures = menuMeasures(width, height, true);
    const key = JSON.stringify(measures);
    if (key === drawn) return;
    drawn = key;
    const panel = commandMenu(options, measures);
    panel.style.left = `${Math.round(((width - measures.width) / 2) * scale)}px`;
    panel.style.top = `${Math.round(measures.top * scale)}px`;
    screen.replaceChildren(...(wallpaper ? [picture] : []), panel);
  }).observe(screen);
  return screen;
}

// ---------------------------------------------------------------- Kōbō's setup --

/** One card of first boot: its step in the list and its page in the detail. */
export interface SetupCard {
  readonly step: StepOptions;
  /** Its state as the detail's chip says it. */
  readonly chip: { readonly kind: ChipKind; readonly label: string; readonly icon?: string };
  /** What the detail says of it, a paragraph each, or a part of its own (a banner, a form). */
  readonly explain: readonly (string | (() => HTMLElement))[];
  /** Its action, Filled, on the right of its footer; and a Tonal one before it. */
  readonly primary?: string;
  readonly secondary?: string;
  /** The way past it: Skip while it is open, Next once done. */
  readonly skip: string;
}

export interface SetupOptions {
  readonly cards: readonly SetupCard[];
  /** The card selected, by its index. */
  readonly selected?: number;
  /** The machine is online. */
  readonly online?: boolean;
  /** The detail rising in, held this far, as a still sample of it. */
  readonly rising?: number;
}

/** The card's page: its symbol, title and chip, its words in a scroll, and its actions. */
function setupDetail(spec: SetupCard): HTMLElement {
  const title = row("s12", "centre", text(spec.step.title, "title"), chip({ label: spec.chip.label, kind: spec.chip.kind, ...(spec.chip.icon ? { icon: spec.chip.icon } : {}) }));
  const head = row("s16", "centre", icon(spec.step.icon ?? "info", "var(--icon-s48)", "var(--color-primary)"), filling(stack("s4", "start", title, wrapped(spec.step.subtitle ?? "", "body", "on_surface_variant"))));
  const parts = spec.explain.map((each) => (typeof each === "string" ? wrapped(each, "body", "on_surface_variant") : filling(each())));
  const words = stack("s16", "start", ...parts);
  words.classList.add("k-setup-words");
  const { box } = scroll(words, { height: "100%", above: "s24", below: "s24" });
  const actions: Element[] = [button({ label: spec.skip, kind: "Text", icon: "arrow_forward", trailing: true }), fill()];
  if (spec.secondary) actions.push(button({ label: spec.secondary, kind: "Tonal" }));
  if (spec.primary) actions.push(button({ label: spec.primary, kind: "Filled" }));
  const content = stack("s24", "start", filling(head), fillingHeight(filling(box)), filling(hangs(row("s12", "centre", ...actions))));
  return page(fillingHeight(content), { clear: true });
}

/**
 * The detail arriving for a newly picked card: it rises `space.s16` into place and fades in over
 * `long` on `emphasized_decel`, its offset on whole device pixels; with reduced motion it fades.
 */
export function rise(room: HTMLElement): void {
  const frames: Keyframe[] = settings().reduced ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, "--setup-rise": 1 }, { opacity: 1, "--setup-rise": 0 }];
  room.animate(frames, { duration: timed("long"), easing: curve("emphasized_decel") });
}

/**
 * The side's width: a third of the window, so the card's page keeps the room, never wider than a
 * column of text, on a whole device pixel. It follows the window's own width, which CSS can't
 * compare with a length, so script sets it.
 */
function sideWidth(side: HTMLElement, window: HTMLElement): void {
  workedOut(side, "size-column");
  new ResizeObserver(() => {
    side.style.width = `${Math.round(Math.min(window.clientWidth / 3, length("size-column") * (Number.parseFloat(getComputedStyle(window).getPropertyValue("--scale")) || settings().scale)))}px`;
  }).observe(window);
}

/**
 * How the side gives way as the window gets shorter. The cards' list takes the room left and
 * scrolls in it, down to its first three cards' height; the keys go next, whole, rather than take
 * the list below that; past that what is under the header scrolls as one, under the header's fade.
 * The list's three cards and the keys' lines follow the side's width, which only layout knows, so
 * script reads them; the keys are measured once, as they don't change, and laid out by
 * arithmetic, so they are known while they are out.
 */
function giveWay(view: HTMLElement, below: HTMLElement, list: HTMLElement, keys: HTMLElement): void {
  const rows = list.querySelector<HTMLElement>(".k-list-rows")!;
  const flowed = keys.firstElementChild as HTMLElement;
  let hints: { widths: number[]; tall: number } | null = null;
  const lay = () => {
    // A sample not drawn yet has no layout to read.
    if (view.clientHeight === 0 || (!hints && flowed.offsetWidth === 0)) return;
    const scale = scaleOf(list);
    const between = length("space-s16") * scale;
    hints ??= { widths: [...flowed.children].map((each) => (each as HTMLElement).offsetWidth), tall: (flowed.firstElementChild as HTMLElement | null)?.offsetHeight ?? 0 };
    // The list: its well's edges and inset, and its rows down to the third one's foot.
    const third = rows.children[Math.min(2, rows.children.length - 1)] as HTMLElement | undefined;
    const pane = list.firstElementChild as HTMLElement;
    const least = third ? third.offsetTop + third.offsetHeight + Number.parseFloat(getComputedStyle(rows).paddingBottom) + list.offsetHeight - pane.clientHeight : 0;
    list.style.minHeight = `${least}px`;
    // The keys' lines at this width, each line the keys that fit `space.s16` apart.
    const room = below.clientWidth - Number.parseFloat(getComputedStyle(below).paddingLeft) - Number.parseFloat(getComputedStyle(below).paddingRight);
    let lines = hints.widths.length > 0 ? 1 : 0;
    let used = 0;
    for (const width of hints.widths) {
      if (used > 0 && used + between + width > room) {
        lines += 1;
        used = width;
      } else used += (used > 0 ? between : 0) + width;
    }
    const keysTall = lines > 0 ? between + lines * hints.tall + (lines - 1) * between : 0;
    const body = view.firstElementChild as HTMLElement;
    const shown = view.clientHeight - Number.parseFloat(getComputedStyle(body).paddingTop) - Number.parseFloat(getComputedStyle(body).paddingBottom);
    const column = below.firstElementChild as HTMLElement;
    let rest = Number.parseFloat(getComputedStyle(below).paddingBottom);
    for (const each of column.children) if (each !== list && each !== keys) rest += (each as HTMLElement).offsetHeight;
    keys.toggleAttribute("data-out", shown < least + rest + keysTall);
    // The first layout places the keys at once; a change after it fades.
    requestAnimationFrame(() => keys.toggleAttribute("data-settled", true));
  };
  const watched = new ResizeObserver(lay);
  watched.observe(view);
  watched.observe(rows);
}

/**
 * Kōbō's setup window: the side, a third of the window on the well's fill, holding the header, the
 * cards in a scrolling list, whether the machine is online, the way out and the keys; beside it the
 * selected card's page. ↑ ↓ (j k) in the list pick a card, and the page rises in. A short window
 * gives way as `giveWay` says.
 */
export function setupWindow(options: SetupOptions): HTMLElement {
  let selected = options.selected ?? 0;
  const window = document.createElement("span");
  window.className = "k-setup";
  window.dataset.whole = "";
  const steps = options.cards.map((each, index) => step({ ...each.step, selected: index === selected, pressable: true }));
  for (const each of steps) each.tabIndex = -1;
  const rows = stack("s4", "start", ...steps);
  rows.classList.add("k-list-rows");
  const { box: list } = scrolled("ScrollingList", rows, { height: "100%" });
  list.tabIndex = 0;
  const online = options.online ?? true;
  // Offline, what needs the internet is a line under the chip, so the chip stays as short as the
  // online one and never passes the side.
  const status = online
    ? chip({ label: "Online", kind: "Neutral", icon: "wifi" })
    : filling(stack("s4", "start", chip({ label: "Offline", kind: "Neutral", icon: "wifi_off" }), wrapped("Drivers, fprintd and Bitwarden need the internet.", "small", "on_surface_variant")));
  const hints: readonly KeyHint[] = [
    ["↑ ↓", "pick a card"],
    ["Tab", "next control"],
    ["Enter", "open, press"],
    ["Esc", "back to the cards"],
  ];
  const head = container(header({ accent: "初期設定", title: "First boot", subtitle: "The things the install couldn't do without you or the hardware. Each one checks itself, so done stays done." }));
  head.classList.add("k-setup-head");
  const keys = document.createElement("span");
  keys.className = "k-setup-keys";
  keys.append(flow("s16", ...hints.map((hint) => keyHints([hint]))));
  const below = container(
    stack(0, "start", fillingHeight(filling(list)), gap("s12"), gap("s12"), status, gap("s16"), button({ label: "Done for now", kind: "Tonal", icon: "check_circle" }), filling(keys)),
  );
  below.classList.add("k-setup-below");
  // The thumb floats in the side's own padding at its end, so the cards keep their width whether
  // or not it scrolls.
  const { box: scroller, view } = scroll(below, { height: "100%", above: "s20", below: 0, noGutter: true, fade: "s20" });
  const scrolls = document.createElement("span");
  scrolls.className = "k-setup-scroll";
  scrolls.append(scroller);
  const side = document.createElement("span");
  side.className = "k-setup-side";
  side.append(head, scrolls);
  giveWay(view, below, list, keys);
  const detail = document.createElement("span");
  detail.className = "k-setup-detail";
  const show = (animate: boolean) => {
    const spec = options.cards[selected];
    if (!spec) return;
    const room = document.createElement("span");
    room.className = "k-setup-room";
    room.dataset.slides = "";
    room.append(setupDetail(spec));
    // Its head's height follows its words, so the symbol beside them is centred once they are laid out.
    new ResizeObserver(() => centreOnPixels(room)).observe(room);
    detail.replaceChildren(room);
    if (animate) rise(room);
    if (options.rising !== undefined) {
      room.style.opacity = String(options.rising);
      room.style.setProperty("--setup-rise", String(1 - options.rising));
    }
  };
  const pick = (index: number) => {
    if (index < 0 || index >= steps.length || index === selected) return;
    steps[selected]?.toggleAttribute("data-selected", false);
    selected = index;
    steps[selected]?.toggleAttribute("data-selected", true);
    show(true);
  };
  steps.forEach((each, index) => each.addEventListener("click", () => pick(index)));
  list.addEventListener("keydown", (event) => {
    const by = event.key === "ArrowDown" || event.key === "j" ? 1 : event.key === "ArrowUp" || event.key === "k" ? -1 : 0;
    if (by === 0) return;
    event.preventDefault();
    pick(selected + by);
  });
  window.append(side, detail);
  sideWidth(side, window);
  show(false);
  return probe(window, { role: "component", name: "ListDetail", variant: "setup", fixed: { width: false, height: false, holds: true } });
}
