// The BadgedIcon page: `docs/design/components/badge.md`, the badged symbol. A symbol with a badge
// centred on its top right corner, a count or a dot, which takes the room it hangs past the symbol
// on both sides so the symbol stays centred; or an app's tile with a sign on that corner, cut out
// of the tile, as a dialog shows the app that asks.

import steam from "../../assets/apps/steam.svg?url";
import { BADGED_SIZES, type BadgedOptions, type BadgedSize, badgedIcon, type Sign, signedTile } from "../../lib/badge.ts";
import { filling, flow, row, within } from "../../lib/layout.ts";
import { pill } from "../../lib/pill.ts";
import { powerMoves } from "../../site/moves.ts";
import { doesntApply, nonEmpty, page } from "../../site/page.ts";

/** What each size sits beside. */
const BESIDE: Record<BadgedSize, string> = {
  s16: "the bar's, in a pill",
  s20: "beside `body` or `body_strong`",
  s24: "beside `subheading`, or a two-line row",
};

/** The bar's group of symbols in a pill: updates, the proxy, notifications. */
function bar(): HTMLElement {
  return pill({
    lone: false,
    content: [
      badgedIcon({ name: "system_update_alt", badged: true, count: 3 }),
      badgedIcon({ name: "vpn_lock", badged: true }),
      badgedIcon({ name: "notifications", badged: true, accent: true }),
    ],
  });
}

const COUNTS: readonly { name: string; options: Partial<BadgedOptions> }[] = [
  { name: "No badge", options: {} },
  { name: "A dot", options: { badged: true } },
  { name: "One digit", options: { badged: true, count: 3 } },
  { name: "Two digits", options: { badged: true, count: 42 } },
  { name: "Past 99", options: { badged: true, count: 128 } },
];

/** The signs a dialog badges an app's tile with: its kind's, or a symbol of its own. */
const SIGNS: readonly { name: string; sign: Sign }[] = [
  { name: "Info", sign: { name: "info", color: "primary" } },
  { name: "Warning", sign: { name: "warning", color: "warning" } },
  { name: "Error", sign: { name: "error", color: "error" } },
  { name: "Its own", sign: { name: "deployed_code", color: "primary" } },
];

/** Steam's tile, or with no picture its initial's, with `sign` on its corner. */
function signed(sign: Sign = SIGNS[0]!.sign, picture = true): HTMLElement {
  return signedTile({ tile: { name: "Steam", size: "Sm", ...(picture ? { picture: steam } : {}) }, sign, label: "Steam" });
}

/** Each sign on Steam's tile and on an initial's, side by side `space.s16` apart. */
function signs(): HTMLElement {
  return row("s16", "centre", ...SIGNS.map(({ sign }) => signed(sign)), ...SIGNS.map(({ sign }) => signed(sign, false)));
}

/** Every count at `size`, side by side `space.s16` apart: each box its own width. */
function counts(size: BadgedSize): HTMLElement {
  return row("s16", "centre", ...COUNTS.map(({ options }) => badgedIcon({ name: "notifications", size, ...options })));
}

export default page({
  level: "molecules",
  slug: "badged-icon",
  title: "BadgedIcon",
  lede: "A symbol or an app's tile with a badge on its top right corner: how many wait, a dot, or a sign.",
  code: { qml: "BadgedIcon", unbuilt: "Rust: not built yet" },
  stage: {
    live: () => within("100%", filling(flow("s32", bar(), counts("s16"), counts("s20"), counts("s24"), signs()))),
    hint: "a mark: nothing to press",
    daylight: true,
  },
  variants: [
    { name: "A count", for: "how many: security updates waiting", sample: () => badgedIcon({ name: "system_update_alt", badged: true, count: 3 }) },
    { name: "A dot", for: "new or wrong, no number: a failed proxy", sample: () => badgedIcon({ name: "vpn_lock", badged: true }) },
    { name: "In the accent", for: "unread, not wrong", sample: () => badgedIcon({ name: "notifications", badged: true, accent: true }) },
    { name: "A fixed meaning", for: "only a dot: the mic an app records from, `microphone`", sample: () => badgedIcon({ name: "mic", badged: true, meaning: "microphone" }) },
    { name: "No badge", for: "the symbol alone, its box as wide", sample: () => badgedIcon({ name: "notifications" }) },
    { name: "A sign", for: "a dialog's kind on the app's tile", sample: () => signed() },
    { name: "Each sign", for: "info, warning, error, a symbol of its own", sample: () => row("s16", "centre", ...SIGNS.map(({ sign }) => signed(sign))) },
  ],
  sizes: nonEmpty(BADGED_SIZES.map((size) => ({ name: size.slice(1), for: BESIDE[size], sample: () => counts(size) }))),
  states: {
    shown: ["rest", "empty"],
    absent: {
      lit: "a mark: its pill or row lights",
      pressed: "takes no press",
      disabled: "dims with what it sits in",
      selected: "holds no choice",
      loading: "no badge until the count is known",
      error: "the badge's colour already says it",
    },
    rows: nonEmpty(BADGED_SIZES.map((size) => ({ name: size.slice(1), cell: (state: "rest" | "empty") => badgedIcon({ name: "notifications", size, ...(state === "rest" ? { badged: true, count: 3 } : {}) }) }))),
    looks: {
      rest: "`error` pill with `on_error`, or `primary` with `on_primary`",
      empty: "the symbol alone, no room for a badge",
    },
  },
  focus: doesntApply("it takes no input and has no line: its pill or row lights."),
  content: {
    text: doesntApply("its only words are the count, at most three characters: 99+."),
    missingPicture: [
      { name: "The app's icon", for: "a sign on the app's picture", sample: () => signed() },
      { name: "No icon", for: "a sign on the app's initial", sample: () => signed(SIGNS[0]!.sign, false) },
    ],
    counts: nonEmpty(COUNTS.map(({ name, options }) => ({ name, for: options.badged ? (options.count === undefined ? "`count` 0" : `the count, ${String(options.count)}`) : "`badged` off", sample: () => badgedIcon({ name: "notifications", ...options }) }))),
  },
  motion: {
    arrives: doesntApply("it shows at once, its box taking its room; a pill eases to its new width."),
    leaves: doesntApply("it goes at once, on the frame its count ends."),
    between: powerMoves(() => counts("s16")),
  },
  keyboard: doesntApply("it takes no input; the bar's actions are Items in the Command menu."),
  measures: {
    samples: nonEmpty([
      { name: "A count at 16", for: "symbol, badge on its corner, room both sides", sample: () => badgedIcon({ name: "notifications", badged: true, count: 3 }) },
      { name: "99+ at 24", for: "the widest badge on the largest symbol", sample: () => badgedIcon({ name: "notifications", size: "s24", badged: true, count: 128 }) },
      { name: "A sign on sm", for: "the sign on the tile's corner, the cut round it", sample: () => signed() },
    ]),
    measures: [
      { part: "The bar's symbol", token: "icon-s16" },
      { part: "A row's symbol", token: "icon-s20" },
      { part: "A two-line row's symbol", token: "icon-s24" },
      { part: "Count height, one-digit width", token: "size-badge" },
      { part: "Dot", token: "size-badge_dot" },
      { part: "Beside a longer count", token: "space-s4" },
      { part: "A sign's tile", token: "size-control_sm" },
      { part: "The sign", token: "size-badge" },
      { part: "Cut round the sign", token: "stroke-thin" },
    ],
    reflow: doesntApply("its box is the symbol's and the badge's, at every window size."),
  },
});
