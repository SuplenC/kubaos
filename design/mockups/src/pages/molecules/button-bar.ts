// The Button bar page: `docs/design/components/button-bar.md`. The row of buttons that ends a
// surface, holding its two roles, the protagonists that go forward and the antagonists that back
// out, and the rules of their order, kinds, keys and spacing in one place; stacking where its room
// is too narrow for one line; set in as one box, as a dialog's is, or elsewhere with its leading
// Text button hung and its end box on the content's edge.

import { banner } from "../../lib/banner.ts";
import { type ButtonBarOptions, buttonBar } from "../../lib/button-bar.ts";
import { card } from "../../lib/card.ts";
import { type Caller, dialog } from "../../lib/dialog.ts";
import { EDITOR, KUBAOS } from "../callers.ts";
import { shown, type Words } from "../../lib/content.ts";
import { filling, flow, stack, within } from "../../lib/layout.ts";
import { probe } from "../../lib/probe.ts";
import { text } from "../../lib/text.ts";
import { length } from "../../lib/tokens.ts";
import { doesntApply, nonEmpty, page } from "../../site/page.ts";

/** The room a dialog gives its bar: its width less its padding on both sides. */
const DIALOG = "calc(var(--size-dialog) - 2 * var(--space-s32))";
/** The room a panel's body gives it: the panel's width less the container's padding on both sides. */
const PANEL = "calc(var(--size-panel) - 2 * var(--container-0-padding))";

const ONE: ButtonBarOptions = { antagonists: [{ label: "Cancel" }], protagonists: [{ label: "Authenticate" }] };
const TWO: ButtonBarOptions = {
  antagonists: [{ label: "Cancel" }],
  protagonists: [
    { label: "Restart", icon: "restart_alt" },
    { label: "Shut down", icon: "power_settings_new" },
  ],
};
const ALONE: ButtonBarOptions = { protagonists: [{ label: "Done" }] };
const SAVES: ButtonBarOptions = { protagonists: [{ label: "Save" }, { label: "Save as" }, { label: "Copy and close" }] };
const CLOSES: ButtonBarOptions = {
  antagonists: [{ label: "Close" }, { label: "Close and forget" }, { label: "Delete", destroys: true }],
  protagonists: [{ label: "Save" }],
};
const FULL: ButtonBarOptions = { antagonists: CLOSES.antagonists!, protagonists: SAVES.protagonists };
const DANGER: ButtonBarOptions = { antagonists: [{ label: "Cancel" }], protagonists: [{ label: "Erase and install", icon: "warning" }], tone: "Danger" };
const SMALL: ButtonBarOptions = { antagonists: [{ label: "Cancel" }], protagonists: [{ label: "Connect" }], size: "Sm" };

const LEAD: Words = { short: "Restart", long: "Restart and install the updates" };

/** `options`' bar ending a card, as Settings' keyboard card ends its form. */
function onCard(options: ButtonBarOptions): HTMLElement {
  return within(PANEL, card({ header: { title: "Add a shortcut" }, actions: buttonBar(options).element }));
}

/** `options`' bar ending a banner, as Kōbō's disk-erase banner does. */
function onBanner(options: ButtonBarOptions): HTMLElement {
  return within(DIALOG, banner({ tone: "Danger", icon: "warning", title: "Everything on the disk gets erased.", body: "There's no undo.", actions: buttonBar(options).element }));
}

/** `TWO` with its lead protagonist saying `words`. */
function twoSaying(words: string): ButtonBarOptions {
  return { ...TWO, protagonists: [{ label: words, icon: "restart_alt" }, TWO.protagonists[1]!] };
}

/** `options`' bar in a room `width` wide. */
function inRoom(options: ButtonBarOptions, width = DIALOG): HTMLElement {
  return within(width, buttonBar(options).element);
}

/** `options`' bar set in as one box, as a dialog ends with it: the box reaches past the content's edges. */
function inDialog(options: ButtonBarOptions, title = "Restart now?", body = "Everything open closes.", caller: Caller = KUBAOS): HTMLElement {
  return dialog({ caller, title, body, ...(options.antagonists ? { antagonists: options.antagonists } : {}), protagonists: options.protagonists, landed: true }).element;
}

/** `options`' bar ending a dialog about unsaved changes. */
function inSaveDialog(options: ButtonBarOptions): HTMLElement {
  return inDialog(options, "Save the changes?", "The notes have changes that are not saved.", EDITOR);
}

/** A dialog's bar that says which button was pressed, Esc pressing its lead antagonist. */
function live(): HTMLElement {
  const said = text("Press a button.", "small", "on_surface_variant");
  const bar = buttonBar(TWO);
  const say = (label: string) => {
    said.textContent = `${label} pressed.`;
  };
  bar.antagonists.forEach((each, index) => each.addEventListener("click", () => say(TWO.antagonists![index]!.label)));
  bar.protagonists.forEach((each, index) => each.addEventListener("click", () => say(TWO.protagonists[index]!.label)));
  const room = within(DIALOG, stack("s24", "start", said, bar.element));
  room.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    bar.antagonists[0]?.click();
    event.preventDefault();
  });
  return room;
}

export default page({
  level: "molecules",
  slug: "button-bar",
  title: "Button bar",
  lede: "The row that ends a surface: antagonists at the start, protagonists at the end, each led by one.",
  code: { rust: "button_bar::button_bar(lead)", qml: "ButtonBar" },
  stage: {
    // The check draws the page wide enough for the flow's two rooms to sit on one line: a row.
    live: () => within("100%", filling(probe(flow("s32", live(), inRoom(DANGER, PANEL)), { role: "layout", axis: "x", gap: length("space-s32"), align: "start" }))),
    hint: "click a button, or Tab and Enter; Esc presses Cancel",
    daylight: true,
  },
  variants: [
    { name: "One protagonist", for: "nothing to back out of: a lone OK", sample: () => inRoom(ALONE) },
    { name: "One of each", for: "Cancel's label on the edge, the end box on it", sample: () => inRoom(ONE) },
    { name: "Two protagonists", for: "another way forward, Tonal, before the lead", sample: () => inRoom(TWO) },
    { name: "Three protagonists", for: "the lead Filled and last, the others Tonal", sample: () => inRoom(SAVES) },
    { name: "Three antagonists, one destroying", for: "the lead first; Delete a Text button in red", sample: () => inRoom(CLOSES) },
    { name: "Both groups full", for: "too many for one line: they stack", sample: () => inRoom(FULL) },
    { name: "Danger", for: "a Danger lead naming what it destroys", sample: () => inRoom(DANGER) },
    { name: "On a card", for: "Cancel hangs; its box 4 from the card's edge", sample: () => onCard(SMALL) },
    { name: "On a banner", for: "Back's box on the edge, clear of the rail", sample: () => onBanner({ ...DANGER, antagonists: [{ label: "Back" }] }) },
    { name: "One protagonist, in a dialog", for: "the box reaches past the right edge alone", sample: () => inDialog(ALONE) },
    { name: "One of each, in a dialog", for: "one box, every button md's padding, labels on the edges", sample: () => inDialog(ONE) },
    { name: "Three protagonists, in a dialog", for: "one line, the lead at the end", sample: () => inSaveDialog(SAVES) },
    { name: "Three antagonists, in a dialog", for: "one line, the lead at the start", sample: () => inSaveDialog(CLOSES) },
    { name: "Both groups full, in a dialog", for: "stacked: the lead protagonist on top, the lead antagonist at the foot", sample: () => inSaveDialog(FULL) },
  ],
  sizes: [
    { name: "md", for: "a dialog's or a page's foot", sample: () => inRoom(ONE) },
    { name: "sm", for: "a form in a panel's well", sample: () => inRoom(SMALL, PANEL) },
  ],
  states: {
    shown: ["rest"],
    absent: {
      lit: "not a control: its buttons light",
      pressed: "a press is its button's",
      disabled: "a disabled button is its own",
      selected: "holds no choice",
      loading: "a slow step shows on its surface",
      empty: "always holds a protagonist",
      error: "an error belongs to what the surface asks",
    },
    rows: [
      { name: "One of each", cell: () => inRoom(ONE) },
      { name: "Two protagonists", cell: () => inRoom(TWO) },
      { name: "Three antagonists, one destroying", cell: () => inRoom(CLOSES) },
      { name: "Danger", cell: () => inRoom(DANGER) },
    ],
    looks: {
      rest: "its buttons at rest, each with its own states",
    },
  },
  focus: doesntApply("no line of its own: each button lights as the Button page says."),
  content: {
    text: [{ name: "The lead protagonist", words: LEAD, sample: (words: string) => inRoom(twoSaying(words)) }],
    missingPicture: doesntApply("a button's icon is optional; without, its label alone."),
    counts: [
      { name: "One", for: "a protagonist alone, at the end", sample: () => inRoom(ALONE) },
      { name: "Two", for: "one of each", sample: () => inRoom(ONE) },
      { name: "Three", for: "Cancel and two protagonists", sample: () => inRoom(TWO) },
      { name: "Six", for: "both groups full, stacked", sample: () => inRoom(FULL) },
      { name: "Three in a small room", for: "stacked, Enter's on top, each full width", sample: () => inRoom(twoSaying(LEAD.long), PANEL) },
    ],
  },
  motion: {
    arrives: doesntApply("it arrives with its surface."),
    leaves: doesntApply("it leaves with its surface."),
    between: doesntApply("stacking is its layout at a width: it cuts as the room narrows."),
  },
  keyboard: {
    keys: [
      { keys: ["Tab", "Shift+Tab"], does: "through its buttons, in its surface's order" },
      { keys: ["Enter", "Space"], does: "presses the button the keyboard is on" },
      { keys: ["Enter"], does: "elsewhere on its surface: the lead protagonist" },
      { keys: ["Esc"], does: "on its surface: the lead antagonist" },
    ],
    order: "Antagonists, then protagonists, start to end; disabled ones skipped. Stacked, the same order, so bottom up.",
    lands: "Nowhere of its own: its surface says.",
  },
  measures: {
    samples: nonEmpty([
      { name: "Two protagonists", for: "gaps, and the room between the groups", sample: () => inRoom(TWO) },
      { name: "Stacked", for: "each button full width, the gaps between", sample: () => inRoom(twoSaying(LEAD.long), PANEL) },
      { name: "Inset", for: "the box past the content's edges, the buttons' padding", sample: () => inDialog(TWO) },
      { name: "On a card", for: "Cancel's hang, the end box and the foot", sample: () => onCard(SMALL) },
    ]),
    measures: [
      { part: "Between buttons", token: "space-s8" },
      { part: "Between groups, at least two gaps", token: "space-s8" },
      { part: "Text button's hang, sm and md", token: "space-s12" },
      { part: "Text button's hang, lg", token: "space-s16" },
      { part: "Card's padding, end and foot", token: "space-s16" },
      { part: "Inset box past the edges, md", token: "space-s16" },
      { part: "Inset buttons' side padding, md", token: "space-s16" },
      { part: "Button, md", token: "size-control_md" },
      { part: "Button, sm", token: "size-control_sm" },
    ],
    reflow: {
      note: "One line while its buttons fit; stacked, each full width, once they don't.",
      sample: () => within(`min(100%, ${DIALOG})`, buttonBar(twoSaying(shown(LEAD))).element),
    },
  },
});
