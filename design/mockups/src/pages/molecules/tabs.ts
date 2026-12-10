// The Tabs page: `docs/design/components/tabs.md`. One of a few views or values, picked along a
// rail of neon in one well as wide as its room, the choices sharing it equally; the same well is
// the segmented control. The pick's lit stretch travels
// to the new choice and flashes as it lands. A choice may be disabled alone: the audio panel's
// Input while a headset is in Music mode. A row that doesn't apply is disabled with nothing
// picked: Calls and Music for a device that isn't Bluetooth. A choice may carry a tip, a Tooltip
// over the row while the pointer or the keyboard is on it: what Calls and Music each mean.

import type { Words } from "../../lib/content.ts";
import { type Shown, stateOptions } from "../../lib/control.ts";
import { flow, stack, within } from "../../lib/layout.ts";
import { setTabDisabled, type Tab, tabs } from "../../lib/tabs.ts";
import { text, wrapped } from "../../lib/text.ts";
import { tooltip } from "../../lib/tooltip.ts";
import { lights, powerMoves, press } from "../../site/moves.ts";
import { doesntApply, type Easing, type Move, type NonEmpty, nonEmpty, page, type Track } from "../../site/page.ts";

const SECTIONS: readonly Tab[] = [{ label: "Wi-Fi" }, { label: "Bluetooth" }, { label: "Audio" }, { label: "Keyboard" }];
const TOOLS: readonly Tab[] = [
  { label: "Timer", icon: "timer" },
  { label: "Alarm", icon: "alarm" },
];
const MODES: readonly Tab[] = [
  { label: "Calls", icon: "call" },
  { label: "Music", icon: "music_note" },
];
/** Calls and Music, each with what it means in its tip. */
const TIPPED: readonly Tab[] = [
  { label: "Calls", icon: "call", tip: "Your mic works; music sounds flatter." },
  { label: "Music", icon: "music_note", tip: "The best sound; the mic is off." },
];
const MOTION: readonly Tab[] = [{ label: "Always" }, { label: "On AC" }, { label: "Never" }];
const SIDES: readonly Tab[] = [{ label: "Output" }, { label: "Input" }, { label: "Options" }];
/** The audio panel's sides in Music mode: the headset has no microphone, so Input is disabled. */
const MUSIC_SIDES: readonly Tab[] = [{ label: "Output" }, { label: "Input", disabled: true }, { label: "Options" }];

/** A shell panel's room for its rows: the panel less its padding either side. */
const PANEL = "calc(var(--size-panel) - 2 * var(--space-s16))";

const LONG: Words = { short: "On AC", long: "Only while plugged in" };

/** A row of `choices`, `picked` lit as `state` would light it. */
function row(choices: readonly Tab[], picked: number, state: Shown = "rest"): HTMLElement {
  const { disabled, pinned } = stateOptions(state);
  return tabs({ choices, picked, ...(disabled ? { disabled } : {}), ...(pinned ? { pinned } : {}) });
}

/**
 * Calls and Music with `shown`'s tip drawn over it, under a room as tall as the card and its gap, so
 * the card floating over the row stays inside the sample. The room is a copy of the card, unseen.
 */
function tipped(shown: number): HTMLElement {
  const room = tooltip(TIPPED[shown]!.label, TIPPED[shown]!.tip!);
  room.style.visibility = "hidden";
  room.setAttribute("aria-hidden", "true");
  for (const each of [room, ...room.querySelectorAll<HTMLElement | SVGElement>("[data-probe]")]) delete each.dataset.probe;
  return within(PANEL, stack("s8", "start", room, tabs({ choices: TIPPED, tipShown: shown })));
}

/** Motion's three choices at rest, then lit as the list row they end lights them. */
function litLooks(): HTMLElement {
  return flow("s32", ...[false, true].map((pointed) => within(PANEL, tabs({ choices: MOTION, picked: 1, ...(pointed ? { pointed } : {}) }))));
}

/** The control center's sections with the view each shows under them, which follows the pick. */
function sections(): HTMLElement {
  const views = ["Networks near you, and the one you're on.", "Devices nearby, and the ones paired.", "Where sound goes, and how loud.", "Your layouts, and the keys they type."];
  const view = wrapped(views[0]!, "body", "on_surface_variant");
  const row = tabs({
    choices: SECTIONS,
    picked: 2,
    onPick: (index) => {
      view.textContent = views[index] ?? "";
    },
  });
  view.textContent = views[2]!;
  return stack("s16", "start", row, view);
}

/**
 * The audio panel's two rows, in the panel's room: Music disables Input under it. Input picked when
 * Music is picked stays picked and dimmed, until Output or Options is picked.
 */
function audio(): HTMLElement {
  const sides = tabs({ choices: SIDES, picked: 1 });
  const modes = tabs({ choices: MODES, onPick: (index) => setTabDisabled(sides, 1, index === 1) });
  return within(PANEL, stack("s16", "start", modes, sides));
}

const ROWS = [
  { name: "Views", choices: SECTIONS, picked: 2 },
  { name: "With symbols", choices: MODES, picked: 1 },
  { name: "Segmented control", choices: MOTION, picked: 1 },
  { name: "A choice disabled", choices: MUSIC_SIDES, picked: 0 },
  { name: "The pick disabled", choices: MUSIC_SIDES, picked: 1 },
] as const;

type MatrixState = "rest" | "lit" | "pressed" | "disabled";

const STRETCH = "the lit stretch";
const NEW = "the choice picked";
const OLD = "the choice it leaves";

/** The pick's tracks: the stretch's two edges, its flash, and the words of the two choices. */
function picking(reduced: boolean): NonEmpty<Track<Easing>> {
  const edge = (part: string, property: string, travel: "short" | "medium", cue?: "micro"): Track<Easing> =>
    reduced
      ? { part, on: STRETCH, target: ".k-tabs-lit", property, from: 0, to: 1, duration: "instant", curve: "linear" }
      : { part, on: STRETCH, target: ".k-tabs-lit", property, from: 0, to: 1, duration: travel, ...(cue ? { cue } : {}), curve: "emphasized_decel" };
  return [
    edge("leading edge", "--lead", "short"),
    edge("trailing edge", "--trail", "medium", "micro"),
    { part: "flash", on: STRETCH, target: ".k-tabs-lit", property: "--flash", from: 0, to: 1, duration: "micro", curve: "standard" },
    { part: "flash", on: STRETCH, target: ".k-tabs-lit", property: "--flash", from: 1, to: 0, duration: reduced ? "short" : "long", cue: "micro", curve: "standard" },
    { part: "words", on: NEW, target: '.k-tab[aria-selected="true"]', property: "--picked", from: 0, to: 1, duration: "short", curve: "standard" },
    { part: "words", on: OLD, target: ".k-tab[data-was]", property: "--picked", from: 1, to: 0, duration: "short", curve: "standard" },
  ];
}

/**
 * `well` as wide as its choices, in a box of its own, for a player: it moves parts inside its
 * sample, and the well alone would fill the player's own room, as wide as no surface a row of tabs
 * is on.
 */
function alone(well: HTMLElement): HTMLElement {
  return flow("s16", well);
}

/** A pick from choice `from` to `to` of the sections, as a move. */
function pickMove(name: string, what: string, from: number, to: number): Move {
  return {
    name,
    what,
    tracks: picking(false),
    reduced: picking(true),
    back: "cuts",
    sample: () => alone(tabs({ choices: SECTIONS, picked: to, from })),
  };
}

export default page({
  level: "molecules",
  slug: "tabs",
  title: "Tabs",
  lede: "One of a few views or values, picked along a rail of neon in one well.",
  code: { rust: "tabs::tabs", qml: "Tabs", unbuilt: "the neon rail: not built yet" },
  stage: { live: () => stack("s24", "start", sections(), audio(), row(MOTION, 1)), hint: "pick Music, then ← → on Input", daylight: true },
  variants: [
    { name: "Views", for: "a few views of one thing: the control center", sample: () => row(SECTIONS, 2) },
    { name: "With symbols", for: "a symbol helps tell them apart: Calls, Music", sample: () => row(MODES, 0) },
    { name: "Segmented control", for: "a setting's few values side by side", sample: () => row(MOTION, 1) },
    { name: "A tip, first choice", for: "what Calls means, from its choice's start", sample: () => tipped(0) },
    { name: "A tip, last choice", for: "what Music means, from its choice's end", sample: () => tipped(1) },
    { name: "Lit", for: "rest, then lit: the pick flares, the rail brightens", sample: litLooks },
    { name: "A choice disabled", for: "a view that can't open now: Input in Music mode", sample: () => row(MUSIC_SIDES, 0) },
    {
      name: "Nothing picked",
      for: "a row that doesn't apply: Calls, Music for USB",
      sample: () => within(PANEL, tabs({ choices: MODES, picked: null, disabled: true })),
    },
  ],
  sizes: doesntApply("always a small control tall: no louder than the view."),
  states: {
    shown: ["rest", "lit", "pressed", "disabled"],
    absent: {
      selected: "the lit stretch and accent words, in every row",
      loading: "a view still loading shows its own skeleton",
      empty: "a row always has a pick",
      error: "it has no wrong pick",
    },
    rows: nonEmpty(ROWS.map(({ name, choices, picked }) => ({ name, cell: (state: MatrixState) => row(choices, picked, state) }))),
    looks: {
      rest: "unlit rail, the pick's stretch lit; words `primary_lit`",
      lit: "the pick flares, the rail brightens; keyboard: the focus tube",
      pressed: "the next open choice's words go to the picked colour",
      disabled: "every part at `opacity.disabled_content`, the pick still shown",
    },
  },
  focus: {
    tubes: [{ name: "The well, keyboard on the row", tone: "accent", filled: false, content: false }],
    looks: {
      lit: "tube round the well, stretch and picked words glowing",
      signsOff: "tube and stretch `primary_glass`; words keep `primary_lit`, no glow",
    },
    signsOff: (index: number) => row(ROWS[index]!.choices, ROWS[index]!.picked, "signs-off"),
  },
  content: {
    text: [{ name: "A choice's words", words: LONG, sample: (words: string) => row([{ label: words }, { label: "Never" }], 0) }],
    missingPicture: doesntApply("a symbol is optional: a row's choices all have one or none."),
    counts: [
      { name: "Two", for: "the fewest: the clock's tools", sample: () => row(TOOLS, 0) },
      { name: "Three, one disabled", for: "the audio panel's sides in Music mode", sample: () => row(MUSIC_SIDES, 2) },
      { name: "Four", for: "the control center's sections", sample: () => row(SECTIONS, 2) },
      {
        name: "Too many for the row",
        for: "past its room, choices become a `Select`",
        sample: () => row([...SECTIONS, { label: "Display" }, { label: "Power" }], 0),
      },
    ],
  },
  motion: {
    arrives: doesntApply("a row of tabs comes with the surface it is on."),
    leaves: doesntApply("it goes with the surface it is on."),
    between: [
      pickMove("Picking, to the right", "The stretch's leading edge gets there over `short`, the trail over `medium`; the core flashes, the words cross-fade: Wi-Fi to Output.", 0, 2),
      pickMove("Picking, to the left", "The same the longest way, Keyboard back to Wi-Fi: the left edge leads, on `emphasized_decel`.", 3, 0),
      {
        name: "The keyboard comes to the row",
        what: "The tube round the well lights over `short` on `standard`; a pick with ← → moves only the stretch.",
        tracks: lights(".k-tabs > .k-ring", "the well", 0, 1),
        reduced: "same",
        back: "cuts",
        sample: () => alone(row(TOOLS, 1)),
      },
      {
        name: "A choice under the pointer",
        what: "Its words brighten to `on_surface` over `short` on `standard`, and back as the pointer leaves.",
        tracks: lights('.k-tab[aria-selected="false"]', "the choice not picked", 0, 1),
        reduced: "same",
        back: "plays",
        sample: () => alone(row(TOOLS, 1)),
      },
      {
        name: "Pressed",
        what: "Its words go to the picked colour over `micro`; letting go picks it.",
        tracks: press('.k-tab[aria-selected="false"]', "the choice not picked"),
        reduced: "same",
        back: "plays",
        sample: () => alone(row(TOOLS, 1)),
      },
      ...powerMoves(() => alone(row(TOOLS, 1, "lit"))),
    ],
  },
  keyboard: {
    keys: [
      { keys: ["←", "h"], does: "picks the one before, wrapping round, passing a disabled one" },
      { keys: ["→", "l"], does: "picks the one after, wrapping round, passing a disabled one" },
      { keys: ["Tab", "Shift+Tab"], does: "into the row, on its pick, or out: one stop" },
      { keys: ["Space", "Enter"], does: "nothing more: the keyboard's choice is already picked" },
    ],
    order: "One stop in reading order, on the pick, or the well while the pick is disabled; a disabled row is skipped.",
    lands: "On the pick when a surface opens on its tabs; a pick keeps it on the row.",
  },
  measures: {
    samples: nonEmpty([
      { name: "With symbols", for: "well, padding, choice, symbol and gap, rail", sample: () => row(MODES, 1) },
      { name: "Views", for: "the well filling a panel; the lit stretch", sample: () => within(PANEL, row(SECTIONS, 2)) },
    ]),
    measures: [
      { part: "Well height", token: "size-control_sm" },
      { part: "Well padding", token: "space-s4" },
      { part: "Choice sides, stretch inset", token: "space-s12" },
      { part: "Symbol → words", token: "space-s4" },
      { part: "Words' line", token: "type-button_small-line" },
      { part: "Well corners", token: "radius-full" },
      { part: "Rail at night", token: "tabs-rail" },
      { part: "Rail by day", token: "tabs-rail_day" },
    ],
    reflow: {
      note: "It fills its room, the choices sharing it; it never wraps, scrolls or cuts a choice.",
      sample: () => within("var(--size-column)", stack("s8", "start", row(MOTION, 1), text("Tabs as wide as a text column.", "small", "on_surface_variant"))),
    },
  },
});
