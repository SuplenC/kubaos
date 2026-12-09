// The IconTile page: `docs/design/components/icon-tile.md`. What an app or a sender looks like in a
// row: a symbol or a picture on a tinted square of one size, so a list of them reads as one set.

import appIcon from "../../../../../branding/png/kubaos-icon-128.png?url";
import photo from "../../../../../branding/photo/neon-sign-lit.jpg?url";
import type { Words } from "../../lib/content.ts";
import { dialog } from "../../lib/dialog.ts";
import { declare } from "../../lib/probe.ts";
import { iconTile, measure, TILE_MEASURES, TILE_SIZES, type TileOptions, type TileSize } from "../../lib/icon-tile.ts";
import { filling, row, stack, within } from "../../lib/layout.ts";
import { clamped, text } from "../../lib/text.ts";
import { APP_ICONS } from "../../site/app-icons.ts";
import { el, label } from "../../site/dom.ts";
import { doesntApply, nonEmpty, page } from "../../site/page.ts";
import { MODES, painted } from "../../site/parts/swatches.ts";
import { settings } from "../../site/settings.ts";

const NAME: Words = { short: "Kitchen", long: "Kitchen and living room, the 5 GHz network upstairs" };
/** A path no picture is at: what a picture that can't be read leaves. */
const NOWHERE = "data:image/png;base64,AAAA";

/** What each size sits beside, by the type the words beside it are set in. */
const BESIDE: Record<TileSize, string> = {
  Sm: "beside one line of `body_strong`",
  Md: "beside a title over a subtitle",
  Lg: "over a `headline` name",
};

/** A tile beside its words, laid out as the row it sits in lays it out. */
function besideWords(size: TileSize, options: Partial<TileOptions> = {}, name = "Kitchen"): HTMLElement {
  const tile = iconTile({ glyph: "wifi", size, ...options });
  // A network's name varies: cut with an ellipsis where it doesn't fit.
  const title = declare(clamped(name, "body_strong", "on_surface"), { variable: true });
  if (size === "Sm") return row("s12", "centre", tile, title);
  if (size === "Md") return row("s12", "centre", tile, filling(stack(0, "start", title, text("Connected · WPA2", "small", "on_surface_variant"))));
  return stack("s12", "centre", tile, text(name, "headline", "on_surface"));
}

/** A column of rows of different kinds, each tile one size: the set reads as one. */
function senders(): HTMLElement {
  const rows: [Partial<TileOptions>, string, string][] = [
    [{ glyph: "terminal", picture: appIcon }, "KubaOS", "Updates are ready"],
    [{ glyph: "notifications", photo }, "Aiko", "Sent a photo"],
    [{ glyph: "wifi", accent: true }, "Shinjuku-5G", "Connected · 5 GHz"],
    [{ glyph: "keyboard" }, "English (US)", "A layout"],
    [{ glyph: "warning", danger: true }, "Battery", "5% left: plug in now"],
  ];
  return stack(
    "s12",
    "start",
    ...rows.map(([options, title, line]) => row("s12", "centre", iconTile({ glyph: "terminal", size: "Md", ...options }), stack(0, "start", text(title, "body_strong", "on_surface"), text(line, "small", "on_surface_variant")))),
  );
}

/** What the measurement of `picture` found, as the measures table prints a value. */
function found(picture: string): HTMLElement {
  const line = el("span", "");
  void measure(picture).then((drawing) => {
    const coverage = drawing ? String(Math.round(drawing.coverage * 100) / 100) : "";
    // A label's box is whole device pixels, where the sample in its card has to start and end.
    line.replaceChildren(label(drawing ? `${drawing.plate ? "plate" : "shape"}, coverage = ${coverage}` : "can't be read", "mono", "on_surface"));
  });
  return line;
}

/** An app's icon on a tile of every size, in dark and in light, under what its measurement found. */
function measured(picture: string): HTMLElement {
  const tiles = (mode: (typeof MODES)[number]) => painted(settings().theme, mode, row("s16", "centre", ...TILE_SIZES.map((size) => iconTile({ glyph: "terminal", size, picture }))));
  return stack("s12", "start", found(picture), row("s16", "start", ...MODES.map(tiles)));
}

/** Names with no picture and no symbol: one word, several, a lowercase start and another script. */
/** A dialog another program opens, its app's tile on the title's line on the dialog's own fill. */
function onDialog(): HTMLElement {
  return dialog({ title: "Restart", body: "Updates are installed. Restart now?", caller: { name: "KubaOS", picture: appIcon }, antagonists: [{ label: "Cancel" }], protagonists: [{ label: "Restart" }] }).element;
}

const NAMES = ["Blender", "LM Studio", "k9s", "日本語入力"] as const;

/** A tile of `size` with a picture, one with a symbol and one per name with its initial, each over its name. */
function initials(size: TileSize): HTMLElement {
  const named = (tile: HTMLElement, name: string) => stack("s8", "centre", tile, label(name, "small", "on_surface_variant"));
  const tiles = () => [
    named(iconTile({ size, picture: appIcon, name: "KubaOS" }), "KubaOS"),
    named(iconTile({ glyph: "terminal", size }), "a symbol"),
    ...NAMES.map((name) => named(iconTile({ name, size }), name)),
  ];
  return row("s16", "start", ...MODES.map((mode) => painted(settings().theme, mode, row("s16", "start", ...tiles()))));
}

type MatrixState = "rest" | "loading";

const ROWS: readonly { name: string; options: TileOptions }[] = [
  { name: "A symbol", options: { glyph: "terminal", size: "Md" } },
  { name: "An app's icon", options: { glyph: "terminal", size: "Md", picture: appIcon } },
  { name: "A photo", options: { glyph: "notifications", size: "Md", photo } },
  { name: "An app's icon, no symbol", options: { name: "k9s", size: "Md", picture: appIcon } },
];

export default page({
  level: "molecules",
  slug: "icon-tile",
  title: "IconTile",
  lede: "A symbol or a picture on a tinted square of one size, so a list of apps, senders or devices reads as one set.",
  code: { rust: "icon_tile::icon_tile", qml: "IconTile" },
  stage: {
    live: () => row("s48", "start", senders(), stack("s16", "start", ...TILE_SIZES.map((size) => besideWords(size)))),
    hint: "a mark: its row lights, not the tile",
    daylight: true,
  },
  variants: [
    { name: "A symbol", for: "something KubaOS draws", sample: () => iconTile({ glyph: "keyboard", size: "Md" }) },
    { name: "Accent", for: "a row in use: the network connected", sample: () => iconTile({ glyph: "wifi", size: "Md", accent: true }) },
    { name: "Danger", for: "a critical notification", sample: () => iconTile({ glyph: "warning", size: "Md", danger: true }) },
    ...APP_ICONS.map((app) => ({ name: app.name, for: app.for, sample: () => measured(app.picture) })),
    { name: "A photo", for: "covers the tile", sample: () => iconTile({ glyph: "notifications", size: "Md", photo }) },
    { name: "On a dialog", for: "an app's tile: `surface_container` at night, to show", sample: onDialog },
    ...TILE_SIZES.map((size) => ({ name: `Initials, ${size.toLowerCase()}`, for: "no picture and no symbol", sample: () => initials(size) })),
  ],
  sizes: nonEmpty(TILE_SIZES.map((size) => ({ name: size.toLowerCase(), for: BESIDE[size], sample: () => besideWords(size) }))),
  states: {
    shown: ["rest", "loading"],
    absent: {
      lit: "a mark: its row lights",
      pressed: "takes no press",
      disabled: "dims with its row",
      selected: "the look is the row's",
      empty: "a symbol, else the name's initial",
      error: "an unreadable picture leaves the symbol",
    },
    rows: nonEmpty(ROWS.map(({ name, options }) => ({ name, cell: (state: MatrixState) => iconTile({ ...options, pending: state === "loading" }) }))),
    looks: {
      rest: "symbol, plate or photo on `surface_container_highest`",
      loading: "the symbol, else the initial, holds the place",
    },
  },
  focus: doesntApply("it takes no input and has no line: its row lights."),
  content: {
    text: [{ name: "The words beside it", words: NAME, sample: (words: string) => within("var(--size-panel)", besideWords("Md", {}, words)) }],
    missingPicture: [
      { name: "No picture", for: "the symbol", sample: () => iconTile({ glyph: "notifications", size: "Md" }) },
      { name: "No picture, no symbol", for: "the name's initial", sample: () => iconTile({ name: "k9s", size: "Md" }) },
      { name: "Can't be read", for: "the symbol stays", sample: () => iconTile({ glyph: "notifications", size: "Md", picture: NOWHERE }) },
    ],
    counts: [
      { name: "One", for: "a row alone", sample: () => besideWords("Md") },
      { name: "Many, of every kind", for: "every row one size", sample: senders },
    ],
  },
  motion: {
    arrives: doesntApply("it comes with its row."),
    leaves: doesntApply("it goes with its row."),
    between: doesntApply("its picture replaces the symbol in the same box, with no fade."),
  },
  keyboard: doesntApply("it takes no input: its row takes the keys."),
  measures: {
    samples: nonEmpty(TILE_SIZES.map((size) => ({ name: size.toLowerCase(), for: "its side and symbol", sample: () => iconTile({ glyph: "wifi", size }) }))),
    measures: nonEmpty([
      ...TILE_SIZES.map((size) => ({ part: `Side, ${size.toLowerCase()}`, token: TILE_MEASURES[size].side })),
      ...TILE_SIZES.map((size) => ({ part: `Symbol, ${size.toLowerCase()}`, token: TILE_MEASURES[size].icon })),
      { part: "Round a shape", token: "space-s4" },
      { part: "Corner, cuts a plate", token: "radius-control" },
      { part: "Tile → words", token: "space-s12" },
    ]),
    reflow: doesntApply("a fixed side at every window size."),
  },
});
