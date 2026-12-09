// The Button page: `docs/design/components/button.md` is its full reference. Rest, lit, pressed
// and disabled, for six kinds in three sizes, Tonal and Text in the sharing colour, and Text in
// the error's, by night and by day.

import { type ButtonColour, button, filled, KINDS, type Kind, labelGlow, type Pinned, type Size, SIZES, TONES } from "../../lib/button.ts";
import { shown, type Words } from "../../lib/content.ts";
import { row } from "../../lib/layout.ts";
import { lights, powerMoves, press } from "../../site/moves.ts";
import { doesntApply, nonEmpty, page } from "../../site/page.ts";

/** The words and symbol each kind shows in the specimens, and how long they get. */
const SAMPLES: Record<Kind, { words: Words; icon: string; trailing: boolean }> = {
  Filled: { words: { short: "Continue", long: "Continue to the disks" }, icon: "arrow_forward", trailing: true },
  Tonal: { words: { short: "Save log", long: "Save the installation log" }, icon: "save", trailing: false },
  Text: { words: { short: "Back", long: "Back to the keyboard layout" }, icon: "arrow_back", trailing: false },
  Danger: { words: { short: "Erase disk", long: "Erase the disk and install" }, icon: "warning", trailing: false },
  Success: { words: { short: "Finish", long: "Finish and restart the computer" }, icon: "check", trailing: false },
  Warning: { words: { short: "Restart now", long: "Restart now and lose the open windows" }, icon: "warning", trailing: false },
};

/** The held kinds the page shows: a quiet reset, a Tonal step, a Danger one; live, or `held` of the way. */
const HELD: readonly { readonly kind: Kind; readonly label: string; readonly icon: string }[] = [
  { kind: "Text", label: "Reset", icon: "restart_alt" },
  { kind: "Tonal", label: "Forget", icon: "delete" },
  { kind: "Danger", label: "Erase", icon: "delete" },
];

/** The held kinds side by side, sm, live or drawn `held` of the way through their hold. */
/** "OK" at every size, Filled at its least width, and a Text one beside each, as wide as its words. */
function shortLabels(): HTMLElement {
  return row("s16", "centre", ...SIZES.flatMap((size) => [button({ label: "OK", size }), button({ label: "OK", size, kind: "Text" })]));
}

function heldRow(held?: number): HTMLElement {
  return row(
    "s16",
    "centre",
    ...HELD.map(({ kind, label, icon }) => button({ label, icon, kind, size: "Sm", ...(held === undefined ? { hold: () => {} } : { held }) })),
  );
}

/** The sharing colour's specimens: the share picker's Share this screen and Region. */
const SHARING_SAMPLES: Partial<Record<Kind, { words: Words; icon: string }>> = {
  Tonal: { words: { short: "Share this screen", long: "Share the whole left screen" }, icon: "desktop_windows" },
  Text: { words: { short: "Region", long: "Draw a region to share" }, icon: "screenshot_region" },
};

/** The error colour's specimen: a button bar's antagonist that destroys something. */
const ERROR_SAMPLE: { words: Words; icon: string } = { words: { short: "Delete", long: "Delete the downloaded files" }, icon: "delete" };

function sample(kind: Kind, size: Size, state: Pinned | "rest" | "disabled" = "rest", colour: ButtonColour = "accent"): HTMLButtonElement {
  const { words, icon, trailing } =
    colour === "sharing" ? { ...SHARING_SAMPLES[kind]!, trailing: false } : colour === "error" ? { ...ERROR_SAMPLE, trailing: false } : SAMPLES[kind];
  return button({
    label: shown(words),
    kind,
    size,
    icon,
    trailing,
    colour,
    disabled: state === "disabled",
    ...(state === "rest" || state === "disabled" ? {} : { pinned: state }),
  });
}

const FOR: Record<Kind, string> = {
  Filled: "the one main action, the next step",
  Tonal: "medium emphasis",
  Text: "minor actions: Back, Skip, Cancel",
  Danger: "destroys something, after a confirmation",
  Success: "completes something good: Finish",
  Warning: "has a cost to weigh: Restart now",
};

const SIZE_FOR: Record<Size, string> = {
  Sm: "chrome round a screen, beside a label",
  Md: "a screen's own actions",
  Lg: "a big page's one main action",
};

/** Every kind side by side at md, at rest: what each move plays on, so each kind's tone shows. */
function kinds(): HTMLElement {
  return row("s16", "start", ...KINDS.map((kind) => sample(kind, "Md")));
}

/** Every kind at md, lit: what a press plays on, and the lights a sequence flickers and strikes. */
function litKinds(): HTMLElement {
  return row("s16", "start", ...KINDS.map((kind) => sample(kind, "Md", "lit")));
}

/** The state matrix's rows: every kind at every size, Tonal and Text in the sharing colour, sm,
 *  then Text in the error's, sm and md. */
const ROWS: readonly { readonly kind: Kind; readonly size: Size; readonly colour: ButtonColour }[] = [
  ...SIZES.flatMap((size) => KINDS.map((kind) => ({ kind, size, colour: "accent" as const }))),
  { kind: "Tonal", size: "Sm", colour: "sharing" },
  { kind: "Text", size: "Sm", colour: "sharing" },
  { kind: "Text", size: "Sm", colour: "error" },
  { kind: "Text", size: "Md", colour: "error" },
];

/** A row's name in the state matrix: its kind, its size, and its colour where it isn't the accent. */
function rowName(kind: Kind, size: Size, colour: ButtonColour): string {
  return `${kind} ${size.toLowerCase()}${colour === "accent" ? "" : `, ${colour}`}`;
}

/** Tonal and Text in the sharing colour side by side, sm. */
function sharing(state: Pinned | "rest" = "rest"): HTMLElement {
  return row("s16", "centre", sample("Tonal", "Sm", state, "sharing"), sample("Text", "Sm", state, "sharing"));
}

/** Text in the error colour beside an accent one, md: a bar's antagonists, one destroying. */
function destroying(state: Pinned | "rest" = "rest"): HTMLElement {
  return row("s16", "centre", button({ label: "Close", kind: "Text", ...(state === "rest" ? {} : { pinned: state }) }), sample("Text", "Md", state, "error"));
}

/** The kinds of a list, as the recipe says them. */
function on(list: readonly Kind[]): string {
  return list.length === KINDS.length ? "every kind" : list.join(", ");
}

export default page({
  level: "atoms",
  slug: "button",
  title: "Button",
  lede: "A labelled action: six kinds by what it is for, three sizes, an icon before or after or none.",
  code: { rust: "button::button(label)", qml: "Button" },
  stage: { live: kinds, hint: "hover it, or Tab to it", daylight: true },
  variants: nonEmpty([
    ...KINDS.map((kind) => ({ name: kind, for: FOR[kind], sample: () => sample(kind, "Md") })),
    { name: "Sharing", for: "Tonal and Text in violet: what shares off the machine", sample: () => sharing() },
    { name: "Error", for: "Text in red: an antagonist that destroys", sample: () => destroying() },
    { name: "Holding its alternatives' width", for: "Show and Hide one width: it never moves", sample: () => row("s16", "centre", button({ label: "Show", kind: "Text", size: "Sm", alternatives: ["Show", "Hide"], disclosure: false }), button({ label: "Hide", kind: "Text", size: "Sm", alternatives: ["Show", "Hide"], disclosure: true })) },
    { name: "Held", for: "acts once held for `duration.hold`; its body fills meanwhile", sample: () => heldRow() },
    { name: "Held, halfway", for: "filled to half; the label reads either side", sample: () => heldRow(0.5) },
    { name: "Disclosing", for: "a chevron that turns with what it opens", sample: () => row("s16", "centre", button({ label: "More", kind: "Tonal", size: "Sm", disclosure: false }), button({ label: "More", kind: "Tonal", size: "Sm", disclosure: true })) },
  ]),
  sizes: nonEmpty(SIZES.map((size) => ({ name: size.toLowerCase(), for: SIZE_FOR[size], sample: () => sample("Filled", size) }))),
  states: {
    shown: ["rest", "lit", "pressed", "disabled"],
    absent: {
      selected: "it acts, holding no choice",
      loading: "what it starts shows its own progress",
      empty: "it always has its label",
      error: "it has no value to be wrong",
    },
    rows: nonEmpty(
      ROWS.map(({ kind, size, colour }) => ({
        name: rowName(kind, size, colour),
        cell: (state: "rest" | "lit" | "pressed" | "disabled") => sample(kind, size, state, colour),
      })),
    ),
    looks: {
      rest: "unlit at night; the burning kinds burn",
      lit: "the line burns inside its edge, the glow outside",
      pressed: "pointer: the fill a step past hover, no line, no glow",
      disabled: "grey: no tone, line or glow",
    },
  },
  focus: {
    tubes: nonEmpty([
      ...KINDS.map((kind) => ({ name: kind, tone: TONES[kind], filled: filled(kind), content: labelGlow(kind) === "content" })),
      { name: "Tonal, sharing", tone: "sharing" as const, filled: false, content: false },
      { name: "Text, sharing", tone: "sharing" as const, filled: false, content: true },
      { name: "Text, error", tone: "error" as const, filled: false, content: true },
    ]),
    looks: {
      lit: "line and glow in its tone; the label lights",
      signsOff: "the line as unlit glass, no glow",
    },
    signsOff: (index: number) => {
      const { kind, size, colour } = ROWS[index]!;
      return sample(kind, size, "signs-off", colour);
    },
  },
  content: {
    text: [
      ...KINDS.map((kind) => ({
        name: kind,
        words: SAMPLES[kind].words,
        sample: (words: string) => button({ label: words, kind, size: "Md", icon: SAMPLES[kind].icon, trailing: SAMPLES[kind].trailing }),
      })),
      ...(["Tonal", "Text"] as const).map((kind) => ({
        name: `${kind}, sharing`,
        words: SHARING_SAMPLES[kind]!.words,
        sample: (words: string) => button({ label: words, kind, size: "Sm", icon: SHARING_SAMPLES[kind]!.icon, colour: "sharing" }),
      })),
      { name: "Text, error", words: ERROR_SAMPLE.words, sample: (words: string) => button({ label: words, kind: "Text", icon: ERROR_SAMPLE.icon, colour: "error" }) },
    ],
    missingPicture: [{ name: "No icon", for: "the label alone; the same height", sample: () => button({ label: "Authenticate", kind: "Filled", size: "Md" }) }],
    counts: doesntApply("a button holds one label; a row of them is the layout's."),
  },
  motion: {
    arrives: doesntApply("it comes with its surface or page."),
    leaves: doesntApply("it goes with its surface or page."),
    between: [
      {
        name: "The hold fills",
        what: "Held: its body fills from the start over `hold`, on `linear`; let go early, it empties over `short`.",
        tracks: [{ part: "the fill", on: "a held button", target: ".k-button[data-hold]", property: "--hold", from: 0, to: 1, duration: "hold", curve: "linear" }],
        reduced: "same",
        back: "cuts",
        sample: () => heldRow(0),
      },
      {
        name: "Focus arrives",
        what: "A fade over `short` on `standard`, never the flicker: fill, label, line and glow move together.",
        tracks: lights(".k-button", on(KINDS), 0, 1),
        reduced: "same",
        back: "cuts",
        sample: kinds,
      },
      {
        name: "Focus leaves",
        what: "Back to rest over `short` on `standard`.",
        tracks: lights(".k-button", on(KINDS), 1, 0),
        reduced: "same",
        back: "cuts",
        sample: litKinds,
      },
      {
        name: "A sharing button lights",
        what: "As every kind, over `short` on `standard`, its line and glow in violet.",
        tracks: lights(".k-button", "Tonal and Text, sharing", 0, 1),
        reduced: "same",
        back: "cuts",
        sample: () => sharing(),
      },
      {
        name: "An error button lights",
        what: "As every kind, over `short` on `standard`, its line and glow in red.",
        tracks: lights(".k-button", "Text, error", 0, 1),
        reduced: "same",
        back: "cuts",
        sample: () => destroying(),
      },
      {
        name: "Press",
        what: "Down over `micro` and back as it comes up: the fill lifts, the glow grows.",
        tracks: press(".k-button", on(KINDS)),
        reduced: "same",
        back: "plays",
        sample: litKinds,
      },
      ...powerMoves(litKinds),
    ],
  },
  keyboard: {
    keys: [
      { keys: ["Tab", "Shift+Tab"], does: "to the button, or on" },
      { keys: ["Enter"], does: "presses it, never on key repeat" },
      { keys: ["Space"], does: "presses it" },
      { keys: ["Esc"], does: "nothing of the button's" },
      { keys: ["Enter", "Space"], does: "a held one: kept down, its hold; let go, it empties" },
    ],
    order: "One stop in reading order; a disabled one is skipped.",
    lands: "Where its surface puts it: a screen's Filled, a Danger dialog's Cancel.",
  },
  measures: {
    samples: nonEmpty([
      ...SIZES.map((size) => ({ name: size.toLowerCase(), for: SIZE_FOR[size], sample: () => sample("Filled", size) })),
      { name: "A short label", for: "OK at its least width; Text keeps its own", sample: shortLabels },
    ]),
    measures: [
      { part: "Height, sm", token: "size-control_sm" },
      { part: "A held one's fill", token: "radius-control" },
      { part: "Height, md", token: "size-control_md" },
      { part: "Height, lg", token: "size-control_lg" },
      { part: "Label line, sm", token: "type-button_small-line" },
      { part: "Label line, md", token: "type-button-line" },
      { part: "Label line, lg", token: "type-button_large-line" },
      { part: "Icon, sm", token: "type-button_small-icon" },
      { part: "Icon, md", token: "type-button-icon" },
      { part: "Icon, lg", token: "type-button_large-icon" },
      { part: "Icon → label, sm", token: "space-s4" },
      { part: "Icon → label, md and lg", token: "space-s8" },
      { part: "Sides, sm; Text sm and md", token: "space-s12" },
      { part: "Sides, Text lg", token: "space-s16" },
      { part: "Sides, md", token: "space-s16" },
      { part: "Sides, lg", token: "space-s20" },
      { part: "Least width, sm", token: "size-button_least_sm" },
      { part: "Least width, md", token: "size-button_least_md" },
      { part: "Least width, lg", token: "size-button_least_lg" },
      { part: "Corner", token: "radius-control" },
      { part: "Tube, Tonal and Text", token: "focus-tube" },
      { part: "Line, filled kinds", token: "stroke-thin" },
      { part: "Near glow", token: "focus-near" },
      { part: "Far glow", token: "focus-far" },
      { part: "Text label's glow", token: "focus-content_near" },
      { part: "Filled label's glow", token: "focus-label_near" },
    ],
    reflow: doesntApply("as wide as its label and paddings at every size; it never stretches."),
  },
});
