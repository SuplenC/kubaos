// The Pill page: `docs/design/components/pill.md`. A group in the bar: a pill a small control tall
// holding symbols and short words side by side, the shell's alone. An interactive one takes the
// pointer, its fill a step on under it, but is never a stop for Tab, so it never lights.

import { badgedIcon } from "../../lib/badge.ts";
import type { Words } from "../../lib/content.ts";
import { type Shown, stateOptions } from "../../lib/control.ts";
import { icon } from "../../lib/icon.ts";
import { row, stack } from "../../lib/layout.ts";
import { capsule, makePill, pillChanging, type PillOptions, type PillTone, paired, pill } from "../../lib/pill.ts";
import { text } from "../../lib/text.ts";
import { hovers, press, pillSwap } from "../../site/moves.ts";
import { doesntApply, nonEmpty, page } from "../../site/page.ts";

const LAYOUT: Words = { short: "PL", long: "Polish (programmer's)" };

/** A symbol in the pill's ink, the bar's 16. */
function glyph(name: string): SVGElement {
  return icon(name, "var(--icon-s16)", "var(--ink)");
}

/** Words in the pill's ink, `button_small`, as the bar sets them. */
function words(said: string): HTMLElement {
  const element = text(said, "button_small");
  element.style.color = "var(--ink)";
  return element;
}

const STATUS = (): Element[] => [glyph("wifi"), glyph("volume_up"), paired(glyph("battery_full"), words("87%"))];
const RECORDING = (): Element[] => [paired(glyph("screen_record"), words("0:42"))];
/** A timer ringing in its own capsule, the stopwatch and an alarm flat beside it. */
const RINGING = (): Element[] => [capsule("ringing", glyph("timer"), words("+0:12")), glyph("stopwatch"), glyph("alarm")];

/** The bar's groups, as its right end lays them out */
function bar(state: Shown = "rest"): HTMLElement {
  return row(
    "s8",
    "centre",
    pill({ content: RECORDING(), lone: false, tone: "recording", interactive: true, tooltip: "Stop recording", ...stateOptions(state) }),
    pill({ content: [words("Preview")], lone: false, tone: "preview" }),
    pill({ content: [words("PL")], lone: false, interactive: true, tooltip: "Keyboard layout", ...stateOptions(state) }),
    pill({ content: STATUS(), lone: false, interactive: true, tooltip: "Wi-Fi Home 5G · Volume 60% · Battery 87%", ...stateOptions(state) }),
    pill({ content: [badgedIcon({ name: "notifications", badged: true, accent: true })], lone: true, interactive: true, tooltip: "Notifications", ...stateOptions(state) }),
  );
}

/** The bar's groups under a moving pointer, with room at their start for the first one's hint. */
function pointedAt(state: Shown = "rest"): HTMLElement {
  const groups = bar(state);
  groups.style.marginInlineStart = "var(--space-s4)";
  return groups;
}

/** A pill whose content changes on a press: the old words fade as their room closes, the new as theirs opens. */
function growing(): HTMLElement {
  const layouts = ["PL", "EN", "Polish (programmer's)"];
  let at = 0;
  const made = makePill({ content: [words(layouts[0]!)], lone: false, interactive: true, tooltip: "Keyboard layout: press to switch" });
  made.element.addEventListener("click", () => {
    at = (at + 1) % layouts.length;
    made.change([words(layouts[at]!)]);
  });
  return made.element;
}

function live(): HTMLElement {
  return stack("s24", "start", bar(), growing());
}

type MatrixState = "rest" | "hovered" | "pressed";

const ROWS: readonly { name: string; options: Omit<PillOptions, "content">; content: () => Element[] }[] = [
  { name: "Symbols and words", options: { lone: false, interactive: true }, content: STATUS },
  { name: "A lone symbol", options: { lone: true, interactive: true }, content: () => [glyph("notifications")] },
  { name: "Recording", options: { lone: false, interactive: true, tone: "recording" }, content: RECORDING },
  { name: "One in its capsule", options: { lone: false, interactive: true }, content: RINGING },
];

function cell(index: number, state: Shown): HTMLElement {
  const each = ROWS[index]!;
  return pill({ ...each.options, content: each.content(), ...stateOptions(state) });
}

const TONES: readonly { name: string; tone: PillTone; for: string; content: () => Element[] }[] = [
  { name: "The bar's", tone: "neutral", for: "every group: `surface_container`, `on_surface`", content: STATUS },
  { name: "Recording", tone: "recording", for: "recording: `error_container`, `on_error_container`", content: RECORDING },
  { name: "Preview", tone: "preview", for: "a preview build: `cold` tint, `cold` words", content: () => [words("Preview")] },
];

export default page({
  level: "molecules",
  slug: "pill",
  title: "Pill",
  lede: "A group in the bar: symbols and short words side by side in a pill, the shell's alone.",
  code: { qml: "Pill", unbuilt: "QML only; neon not built yet" },
  stage: { live, hint: "point at one; press PL to see it change", daylight: true },
  variants: nonEmpty([
    ...TONES.map(({ name, tone, for: what, content }) => ({ name, for: what, sample: () => pill({ content: content(), lone: false, tone }) })),
    { name: "One in its capsule", for: "a ringing one on `primary`; the rest flat", sample: () => pill({ content: RINGING(), lone: false }) },
  ]),
  sizes: [
    { name: "Symbols and words", for: "`space.s12` at each end", sample: () => pill({ content: STATUS(), lone: false }) },
    { name: "A lone symbol", for: "`space.s8` round it: a circle", sample: () => pill({ content: [glyph("notifications")], lone: true }) },
  ],
  states: {
    shown: ["rest", "hovered", "pressed"],
    absent: {
      lit: "no keyboard focus: the bar is never a Tab stop",
      disabled: "a group with nothing to do just rests",
      selected: "the bar's picks are in its panels",
      loading: "a count it waits for shows on arrival",
      empty: "a group with nothing to show is left out",
      error: "its content or tone says so",
    },
    rows: nonEmpty(ROWS.map(({ name }, index) => ({ name, cell: (state: MatrixState) => cell(index, state) }))),
    looks: {
      rest: "its fill, its content in its ink",
      hovered: "a step on: `surface_container_high`, or its tone's state layer",
      pressed: "`surface_container_highest`, a step past hover; no line, no glow",
    },
  },
  focus: doesntApply("the bar takes no keyboard focus, so a pill never lights its tube."),
  content: {
    text: [{ name: "Its words", words: LAYOUT, sample: (said: string) => pill({ content: [words(said)], lone: false }) }],
    missingPicture: doesntApply("its symbols are KubaOS Symbols, always there."),
    counts: [
      { name: "One", for: "a lone symbol", sample: () => pill({ content: [glyph("notifications")], lone: true }) },
      { name: "Many", for: "`space.s8` apart; a symbol and its value `space.s4`", sample: () => pill({ content: STATUS(), lone: false }) },
      { name: "A badged symbol", for: "a `BadgedIcon`'s room is part of its content", sample: () => pill({ content: [badgedIcon({ name: "system_update_alt", badged: true, count: 3 })], lone: true }) },
    ],
  },
  motion: {
    arrives: doesntApply("it comes with the bar, or as its content says, at once."),
    leaves: doesntApply("it goes at once, as its content ends."),
    between: [
      {
        name: "Its content changes",
        what: "What leaves fades as its room closes, what arrives as its opens, over `medium`.",
        ...pillSwap("the keyboard layout's pill"),
        back: "plays",
        sample: () => pillChanging({ lone: false }, [words("PL")], [words("Polish (programmer's)")]),
      },
      { name: "Hovered", what: "The pointer onto it: its fill a step on over `short` on `standard`.", tracks: hovers(".k-pill", "every pill", 0, 1), reduced: "same", back: "cuts", sample: () => pointedAt() },
      { name: "Back to rest", what: "The pointer off: back to rest over `short` on `standard`.", tracks: hovers(".k-pill", "every pill", 1, 0), reduced: "same", back: "cuts", sample: () => pointedAt("hovered") },
      { name: "Pressed", what: "Over `micro` its fill goes a step past hovered, with no line and no glow.", tracks: press(".k-pill", "every pill"), reduced: "same", back: "plays", sample: () => pointedAt("hovered") },
    ],
  },
  keyboard: doesntApply("never a stop for Tab: the bar's actions are Items in the Command menu."),
  measures: {
    samples: nonEmpty([
      { name: "Symbols and words", for: "height, ends, gaps", sample: () => pill({ content: STATUS(), lone: false }) },
      { name: "A lone symbol", for: "the ends round a lone symbol", sample: () => pill({ content: [glyph("notifications")], lone: true }) },
    ]),
    measures: [
      { part: "Height", token: "size-control_sm" },
      { part: "Ends, symbols and words", token: "space-s12" },
      { part: "Ends round a lone symbol, gaps", token: "space-s8" },
      { part: "A symbol to its value", token: "space-s4" },
      { part: "Symbols", token: "icon-s16" },
      { part: "Words' line", token: "type-button_small-line" },
    ],
    reflow: doesntApply("as wide as its content at every window size."),
  },
});
