// The Menu page, with MenuItem: `docs/design/components/menu.md`. A few actions or choices one
// under the other on a popover, in groups apart by hairlines and headed by their names: a tray
// icon's menu. A select's options are menu items too, on its
// own grown surface. The item the keyboard is on is lit on the secondary container; the pointer
// moving onto an item puts the keyboard on it.

import { shown, type Words } from "../../lib/content.ts";
import { row, within } from "../../lib/layout.ts";
import { holdable, type ItemPinned, type MenuEntry, type MenuItemSpec, menu, menuItem } from "../../lib/menu.ts";
import { popover } from "../../lib/tooltip.ts";
import { APP_ICONS } from "../../site/app-icons.ts";
import { powerMoves } from "../../site/moves.ts";
import { doesntApply, nonEmpty, page } from "../../site/page.ts";

const [, , DISC] = APP_ICONS;

const ACTION: Words = { short: "Open", long: "Open the folder this download was saved in" };

/** A tray app's menu, as the specimens draw it: two groups of actions, a disabled one, and Quit. */
const ACTIONS: readonly MenuEntry[] = [
  { label: "Open", icon: "folder_open", keys: "Enter" },
  { label: "Copy path", icon: "content_paste", keys: "Ctrl+C" },
  "separator",
  { label: "Pin to the top", icon: "push_pin" },
  { label: "Forget", icon: "close", disabled: true },
  "separator",
  { label: "Quit", icon: "logout", danger: true },
];

/** A counter's menu: four steps, then the held one that removes it with its history. */
const COUNTER: readonly MenuEntry[] = [
  { label: "Rename", icon: "draw" },
  { label: "Reset now", icon: "restart_alt" },
  { label: "Auto reset", icon: "repeat", submenu: true },
  { label: "History", icon: "history" },
  "separator",
  { label: "Hold to remove", icon: "delete", held: true },
];

/** A menu in two groups, each headed by its name: the media player's tracks. */
const HEADED: readonly MenuEntry[] = [
  { heading: "Audio" },
  { label: "English", checked: true },
  { label: "Polish", checked: false },
  "separator",
  { heading: "Subtitles" },
  { label: "Off", checked: false },
  { label: "English", checked: true },
];

const HOLD: MenuItemSpec = { label: "Hold to remove", icon: "delete", held: true };

/** A held item alone, live: hold it with the pointer or Enter; taken, it says so and comes back. */
function liveHold(): HTMLElement {
  const item = alone(HOLD, true);
  const inner = item.querySelector<HTMLElement>(".k-menu-item")!;
  inner.tabIndex = 0;
  const { press, release } = holdable(inner, () => {
    inner.dataset.taken = "";
    setTimeout(() => {
      delete inner.dataset.taken;
      inner.style.setProperty("--hold", "0");
    }, 900);
  });
  inner.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.repeat) press();
  });
  inner.addEventListener("keyup", (event) => {
    if (event.key === "Enter") release();
  });
  return item;
}

/** A few choices: the holidays' countries, one checked. */
const COUNTRIES = ["None", "Germany", "Italy", "Poland"];

function choices(picked: number): MenuEntry[] {
  return COUNTRIES.map((label, index) => ({ label, checked: index === picked }));
}

/** `entries` on a menu's popover, the keyboard on `current`. */
function onPopover(entries: readonly MenuEntry[], current = 0, pinned?: ItemPinned): HTMLElement {
  return popover(2, menu(entries, { current, ...(pinned ? { pinned } : {}) }));
}

/** `content` on a popover as wide as its room. */
function filled(content: HTMLElement): HTMLElement {
  const card = popover(2, content);
  card.style.setProperty("--popover-width", "100%");
  return card;
}

/** One item in the room a menu gives it: the popover's width less its padding. */
function alone(spec: MenuItemSpec, current = false, pinned?: ItemPinned): HTMLElement {
  return within("calc(var(--size-menu) - 2 * var(--space-s4))", menuItem(spec, current, pinned));
}

/** A tray menu that scrolls past eight items. */
function long(): HTMLElement {
  const months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
  return popover(2, menu(months.map((label, index) => ({ label, checked: index === 9 })), { current: 9, most: 8 }));
}

const ITEMS: readonly { readonly name: string; readonly spec: MenuItemSpec }[] = [
  { name: "With a symbol and keys", spec: { label: "Copy path", icon: "content_paste", keys: "Ctrl+C" } },
  { name: "A choice, checked", spec: { label: "Poland", checked: true } },
  { name: "A choice, unchecked", spec: { label: "Italy", checked: false } },
  { name: "Danger", spec: { label: "Quit", icon: "logout", danger: true } },
  { name: "Held", spec: HOLD },
];

type MatrixState = "rest" | "lit" | "pressed" | "disabled";

/** An item in `state`: lit is the keyboard on it. */
function cell(spec: MenuItemSpec, state: MatrixState): HTMLElement {
  if (state === "disabled") return alone({ ...spec, disabled: true });
  if (spec.held && state === "pressed") return alone({ ...spec, holding: 0.4 }, true, "lit");
  return alone(spec, state !== "rest", state === "rest" ? undefined : state === "lit" ? "lit" : "pressed");
}

export default page({
  level: "molecules",
  slug: "menu",
  title: "Menu and MenuItem",
  lede: "A few actions or choices one under the other on a popover: the item the keyboard is on is lit.",
  code: { rust: "menu::menu, menu::menu_item, menu::menu_heading, menu::menu_separator", qml: "Menu, MenuItem" },
  stage: { live: () => row("s32", "start", onPopover(ACTIONS), onPopover(choices(3), 3), onPopover(COUNTER)), hint: "Tab in and ↑ ↓; hold the last, or Enter on it", daylight: true },
  variants: [
    { name: "Actions", for: "what can be done to one thing: symbols, keys, groups", sample: () => onPopover(ACTIONS) },
    { name: "Choices", for: "one of a few, checked; each item keeps the check's room", sample: () => onPopover(choices(3), 3) },
    { name: "Headed groups", for: "a group's name over its items: never lit or taken", sample: () => onPopover(HEADED, 1) },
    { name: "MenuItem, with keys", for: "a shortcut's keys as keycaps at its end", sample: () => alone({ label: "Copy path", icon: "content_paste", keys: "Ctrl+C" }) },
    { name: "MenuItem, danger", for: "destroys something: in `error`", sample: () => alone({ label: "Quit", icon: "logout", danger: true }) },
    { name: "MenuItem, an app's picture", for: "its own icon in the symbol's 16, kept whole", sample: () => alone({ label: "Spotify", picture: DISC!.picture, checked: true }) },
    { name: "MenuItem, an app with no icon", for: "its initial in `label` in the symbol's place", sample: () => alone({ label: "mpv", initial: true, checked: false }) },
    { name: "MenuItem, opening a submenu", for: "a chevron at its end: the tray's VPN Connections", sample: () => alone({ label: "VPN Connections", submenu: true }) },
    { name: "MenuItem, held", for: "can't be taken back: held `duration.hold`, `error` sweeping across", sample: liveHold },
    { name: "Held, part-way", for: "the sweep at 40%: words `on_error` under it", sample: () => alone({ ...HOLD, holding: 0.4 }, true, "lit") },
  ],
  sizes: doesntApply("an item is a small control tall; a menu as tall as its items, as wide as its popover."),
  states: {
    shown: ["rest", "lit", "pressed", "disabled"],
    absent: {
      selected: "a checked choice is its check",
      loading: "a menu shows what it holds at once",
      empty: "never shown empty: its owner disables its control",
      error: "an item can't be wrong",
    },
    rows: nonEmpty(ITEMS.map(({ name, spec }) => ({ name, cell: (state: MatrixState) => cell(spec, state) }))),
    looks: {
      rest: "no fill, `on_surface`; a danger item's `error`",
      lit: "`secondary_container`, keycaps `primary`; danger `error`; held `error` at `opacity.tint`",
      pressed: "`secondary_container_pressed`, `error_pressed`; held: the sweep starts",
      disabled: "`on_surface` at `opacity.disabled_content`, passed over by the keys",
    },
  },
  focus: doesntApply("items light on the secondary container, with no tube or glow; the menu is one stop."),
  content: {
    text: [{ name: "An item's words", words: ACTION, sample: (words: string) => onPopover([{ label: words, icon: "folder_open", keys: "Enter", variable: true }, { label: "Copy path", icon: "content_paste", keys: "Ctrl+C" }]) }],
    missingPicture: [{ name: "No symbol", for: "words start `space.s8` in; a menu's items all have one or none", sample: () => onPopover(choices(3), 3) }],
    counts: [
      { name: "One", for: "still a menu: a tray app with only Quit", sample: () => onPopover([{ label: "Quit", icon: "logout", danger: true }]) },
      { name: "A few, in groups", for: "groups apart by hairlines", sample: () => onPopover(ACTIONS) },
      { name: "A held one last", for: "a counter's menu: the held item alone after a hairline", sample: () => onPopover(COUNTER) },
      { name: "Past eight", for: "twelve held to eight: the rest scroll", sample: long },
    ],
  },
  motion: {
    arrives: doesntApply("a menu comes with its popover (the Popover page)."),
    leaves: doesntApply("a menu goes with its popover."),
    between: [
      {
        name: "The keyboard moves to an item",
        what: "↓: it lights onto `secondary_container` over `short` on `standard` as the last goes back.",
        tracks: [
          { part: "the item left", on: "two items", target: ".k-menu-item:first-child", property: "--lit", from: 1, to: 0, duration: "short", curve: "standard" },
          { part: "the item reached", on: "two items", target: ".k-menu-item:last-child", property: "--lit", from: 0, to: 1, duration: "short", curve: "standard" },
        ],
        reduced: "same",
        back: "plays",
        sample: () => popover(2, menu([{ label: "Open", icon: "folder_open" }, { label: "Copy path", icon: "content_paste" }], { current: -1 })),
      },
      {
        name: "Pressed",
        what: "Its container lifts over `micro`, and back as it comes up; letting go takes it.",
        tracks: [{ part: "pressed", on: "the lit item", target: ".k-menu-item", property: "--press", from: 0, to: 1, duration: "micro", curve: "standard" }],
        reduced: "same",
        back: "plays",
        sample: () => alone({ label: "Copy path", icon: "content_paste", keys: "Ctrl+C" }, true, "lit"),
      },
      {
        name: "Held",
        what: "Pressed or Enter down: `error` sweeps from its start over `hold` on `linear`; at its end it is taken.",
        tracks: [{ part: "the sweep", on: "the held item", target: ".k-menu-item", property: "--hold", from: 0, to: 1, duration: "hold", curve: "linear" }],
        reduced: "same",
        back: "cuts",
        sample: () => alone(HOLD, true, "lit"),
      },
      {
        name: "Let go early",
        what: "Let go or left before its end: the sweep runs back over `short` on `standard`.",
        tracks: [{ part: "the sweep", on: "the held item", target: ".k-menu-item", property: "--hold", from: 0.6, to: 0, duration: "short", curve: "standard" }],
        reduced: "same",
        back: "cuts",
        sample: () => alone({ ...HOLD, holding: 0.6 }, true, "lit"),
      },
      ...powerMoves(() => onPopover(ACTIONS, 0, "lit")),
    ],
  },
  keyboard: {
    keys: [
      { keys: ["↓", "j", "Ctrl+J", "Ctrl+N"], does: "next item that can be taken, wrapping round" },
      { keys: ["↑", "k", "Ctrl+K", "Ctrl+P"], does: "previous item that can be taken, wrapping round" },
      { keys: ["Home", "End"], does: "first or last item that can be taken" },
      { keys: ["Enter"], does: "takes it, never on key repeat; the menu closes" },
      { keys: ["Enter held"], does: "on a held item: holds it; let go early, it runs back" },
      { keys: ["Esc"], does: "leaves, or steps out of a submenu first" },
    ],
    order: "One stop: the keys move inside it, past disabled items, headings and hairlines.",
    lands: "On its checked choice, or its first item that can be taken.",
  },
  measures: {
    samples: nonEmpty([
      { name: "A tray menu", for: "item height, padding, gaps, keys, hairlines", sample: () => onPopover(ACTIONS) },
      { name: "Headed groups", for: "a heading's room over its items", sample: () => onPopover(HEADED, 1) },
      { name: "A choice", for: "the check's room, kept when unchecked", sample: () => alone({ label: "Italy", checked: false }, true) },
      { name: "Held, part-way", for: "the sweep inside the item's box, its corners", sample: () => alone({ ...HOLD, holding: 0.4 }, true, "lit") },
    ]),
    measures: [
      { part: "Item height", token: "size-control_sm" },
      { part: "Item sides, gaps, insets, over headings", token: "space-s8" },
      { part: "Popover padding, keycap gap", token: "space-s4" },
      { part: "Symbol, check", token: "icon-s16" },
      { part: "Item words' line", token: "type-body-line" },
      { part: "Heading's line", token: "type-label-line" },
      { part: "Under a heading", token: "space-s12" },
      { part: "Keycap", token: "size-keycap" },
      { part: "Hairline", token: "stroke-hairline_device_px" },
      { part: "Popover corners", token: "radius-control" },
      { part: "Item corners", token: "radius-row" },
      { part: "Menu width", token: "size-menu" },
      { part: "Held item lit", token: "opacity-tint" },
    ],
    reflow: {
      note: "As wide as its popover, as tall as its items up to its room, then it scrolls; words end in an ellipsis.",
      sample: () => within("round(down, 33%, 1px)", filled(menu([{ label: shown(ACTION), icon: "folder_open", keys: "Enter", variable: true }], { current: -1 }))),
    },
  },
});
