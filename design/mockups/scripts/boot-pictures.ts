// Draws the boot screens' pictures out of the Boot page itself (`src/pages/shell/boot-parts.ts`),
// in headless Chromium, at each scale the splash and GRUB draw at, and writes them where the
// install reads them: the passphrase's field in its states, what is typed into it, the notes
// under it, and GRUB's key hints. Plymouth and GRUB draw no blur, no glow and no font of their
// own, so every one of these is the mockup's own drawing of the library's parts, from the tokens.
//
//   node scripts/boot-pictures.ts [--port N]
//
// Writes, at 1× and @2×:
// - `system/files/plymouth/kubaos/`: `field-{lit,error,busy}` (the field's box, its tube, glow and
//   icon), `empty-{lit,error}` (the placeholder and the caret), `typed-{lit,busy}-N` (N bullets,
//   and the caret while it takes keys), each cut from one box round the field and its glow, so
//   the splash lays them all on one place; and `note-{hint,caps,busy,wrong}`, each its own size.
// - `system/files/grub/kubaos/`: `hints` (the menu's key hints), the boxes GRUB stretches round
//   its entries (`select_*`, `item_*`) and its text screens (`terminal_box_*`), and, at 1×, its
//   backdrop (`background`).
// - `system/files/fonts/`: the fonts both draw their own text in.
//
// The pictures are cut on a transparent background: the splash and GRUB lay them on the same
// backdrop the page draws under them. It starts Vite on a free port from 5188 up, never 5174,
// and stops it after; `--port` takes a dev server of your own instead. `just boot-pictures` runs
// it, and `just branding` with the rest of the boot assets.

import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { createServer as listen } from "node:net";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Page } from "playwright-core";
import { createServer, type ViteDevServer } from "vite";
import { chromiumPath, throughNode } from "./browser.ts";

const SITE = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const REPO = path.resolve(SITE, "../..");
const PLYMOUTH = path.join(REPO, "system/files/plymouth/kubaos");
const GRUB = path.join(REPO, "system/files/grub/kubaos");
const FONTS = path.join(REPO, "system/files/fonts");
const GUI_FONTS = path.join(REPO, "crates/kubaos-ui/assets/fonts");
/** Geist, Geist Medium and Geist Mono, as `kubaos-ui` embeds them, with their licence. */
const FONT_FILES = ["Geist-Regular.ttf", "Geist-Medium.ttf", "Geist-OFL.txt", "GeistMono-Regular.ttf"];
const REVIEW_PORT = 5174;
const FIRST_FREE_PORT = 5188;
/** The scales the splash picks its pictures at, and GRUB its theme, with each one's file suffix. */
const SCALES = [
  { scale: 1, suffix: "" },
  { scale: 2, suffix: "@2x" },
] as const;
/**
 * Bullets past the room scroll the value left under the caret; a few more than fit show each
 * step of that, and every longer passphrase draws as the last.
 */
const SCROLLED = 3;

interface Box {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

// What each cut shows: the field's box with nothing in it, what is in it with no box, or the
// page as it is. The backdrop and the sign never show.
const STYLE = `
html, body, :has(.boot-screen), .boot-screen, .boot-splash { background: transparent !important; box-shadow: none !important; }
.neon-sign, .boot-lock { visibility: hidden !important; }
html[data-cut="backdrop"] .boot-splash { background: var(--color-surface_container_lowest) !important; }
html[data-cut="backdrop"] .boot-splash > * { visibility: hidden !important; }
html:is([data-cut="box"], [data-cut="content"]) .boot-note { visibility: hidden !important; }
html[data-cut="box"] .k-field-clip, html[data-cut="box"] .k-field-caret { visibility: hidden !important; }
html[data-cut="content"] .k-field { background: transparent !important; }
html[data-cut="content"] .k-field::before { display: none !important; }
html[data-cut="content"] .k-field > :not(.k-field-clip):not(.k-field-caret) { visibility: hidden !important; }
`;

async function freePort(): Promise<number> {
  for (let port = FIRST_FREE_PORT; port < FIRST_FREE_PORT + 100; port++) {
    const free = await new Promise<boolean>((done) => {
      const probe = listen();
      probe.once("error", () => done(false));
      probe.listen(port, "127.0.0.1", () => probe.close(() => done(true)));
    });
    if (free) return port;
  }
  throw new Error(`no free port from ${FIRST_FREE_PORT}`);
}

async function server(port: number | null): Promise<{ origin: string; vite: ViteDevServer | null }> {
  if (port === REVIEW_PORT) throw new Error(`${REVIEW_PORT} is the review server's: start your own, or leave --port out`);
  if (port !== null) return { origin: `http://127.0.0.1:${port}`, vite: null };
  const at = await freePort();
  const vite = await createServer({ root: SITE, logLevel: "error", server: { port: at, strictPort: true, hmr: false } });
  await vite.listen();
  return { origin: `http://127.0.0.1:${at}`, vite };
}

/** The Boot page's `state` alone at `scale`, drawn and still, with the cuts' style on it. */
async function open(page: Page, origin: string, state: string, scale: number): Promise<void> {
  const query = new URLSearchParams({ solo: state, mode: "dark", scale: String(scale), chrome: "off" });
  await page.goto(`${origin}/index.html?${query.toString()}#/shell/boot`);
  await page.waitForFunction(() => "kubaos" in window);
  await page.evaluate(() => window.kubaos.ready);
  await page.addStyleTag({ content: STYLE });
  await settle(page);
}

/** Two frames, so what the page just changed is laid out and painted. */
async function settle(page: Page): Promise<void> {
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
}

async function rect(page: Page, selector: string): Promise<Box> {
  const found = await page.evaluate((css) => {
    const element = document.querySelector(css);
    if (!element) return null;
    const { x, y, width, height } = element.getBoundingClientRect();
    return { x, y, width, height };
  }, selector);
  if (!found) throw new Error(`the Boot page draws no ${selector}`);
  return found;
}

/** `box` cut out of the page, on a transparent background, into `file`. */
async function cut(page: Page, box: Box, file: string): Promise<void> {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
  const shot = await cdp.send("Page.captureScreenshot", { format: "png", clip: { ...box, scale: 1 }, captureBeyondViewport: true });
  await cdp.detach();
  writeFileSync(file, Buffer.from(shot.data, "base64"));
}

/** Whole device pixels round `box`, so no cut starts or ends between two. */
function whole(box: Box): Box {
  const x = Math.floor(box.x);
  const y = Math.floor(box.y);
  return { x, y, width: Math.ceil(box.x + box.width) - x, height: Math.ceil(box.y + box.height) - y };
}

async function setCut(page: Page, mode: "box" | "content" | "all" | "backdrop"): Promise<void> {
  await page.evaluate((cutting) => (document.documentElement.dataset.cut = cutting), mode);
  await settle(page);
}

/** Types `count` characters into the page's field: what a passphrase shows is only its length. */
async function typeInto(page: Page, count: number): Promise<void> {
  await page.evaluate((n) => document.querySelector(".k-field")!.dispatchEvent(new CustomEvent("value", { detail: "x".repeat(n) })), count);
  await settle(page);
}

/** How many bullets fit before the value scrolls, and then a few more. */
async function bulletsDrawn(page: Page): Promise<number> {
  const room = await rect(page, ".k-field-room");
  for (let n = 1; n < 200; n++) {
    await typeInto(page, n);
    const words = await rect(page, ".k-field-line");
    if (words.x < room.x - 0.5 || words.x + words.width > room.x + room.width + 0.5) return n + SCROLLED;
  }
  throw new Error("the field never filled");
}

async function plymouth(page: Page, origin: string, scale: number, suffix: string): Promise<void> {
  const out = (name: string) => path.join(PLYMOUTH, `${name}${suffix}.png`);
  // The box every layer of the field is cut from: the lit field's glow, which reaches furthest.
  await open(page, origin, "rest", scale);
  const glow = whole(await rect(page, ".k-glow"));
  const lit = whole(await rect(page, ".k-field"));
  const states = [
    { state: "rest", name: "lit", note: "hint" },
    { state: "error", name: "error", note: "wrong" },
    { state: "loading", name: "busy", note: "busy" },
    { state: "caps-lock-on", name: "", note: "caps" },
  ];
  let most = 0;
  for (const { state, name, note } of states) {
    await open(page, origin, state, scale);
    await setCut(page, "all");
    await cut(page, whole(await rect(page, ".boot-note")), out(`note-${note}`));
    if (name === "") continue;
    // The same box round each state's field, so the splash lays every layer on one place.
    const here = whole(await rect(page, ".k-field"));
    const box = { ...glow, x: here.x - (lit.x - glow.x), y: here.y - (lit.y - glow.y) };
    await setCut(page, "box");
    await cut(page, box, out(`field-${name}`));
    await setCut(page, "content");
    const content = await contentBox(page);
    if (name !== "busy") {
      await typeInto(page, 0);
      await cut(page, await content(), out(`empty-${name}`));
    }
    if (name === "error") continue;
    if (most === 0) most = await bulletsDrawn(page);
    for (let n = 1; n <= most; n++) {
      await typeInto(page, n);
      await cut(page, await content(), out(`typed-${name}-${n}`));
    }
  }
}

/**
 * The box what is typed is cut from, as it is now: the field's height, from `space.s4` before
 * its room, where the caret may reach, to the end of the caret or the bullets. The splash puts it
 * at the same place in the field whatever it holds.
 */
async function contentBox(page: Page): Promise<() => Promise<Box>> {
  const field = whole(await rect(page, ".k-field"));
  const room = whole(await rect(page, ".k-field-room"));
  const reach = await page.evaluate(() => {
    const probe = document.createElement("span");
    probe.style.cssText = "position: absolute; width: var(--space-s4)";
    document.querySelector(".k-field")!.append(probe);
    const width = probe.getBoundingClientRect().width;
    probe.remove();
    return width;
  });
  return async () => {
    const ends = await page.evaluate(() =>
      [".k-field-line", ".k-field-placeholder", ".k-field-caret"]
        .map((css) => document.querySelector(css))
        .filter((element): element is Element => element !== null && getComputedStyle(element).visibility !== "hidden")
        .map((element) => element.getBoundingClientRect().right),
    );
    const x = room.x - reach;
    return { x, y: field.y, width: Math.ceil(Math.max(...ends)) - x, height: field.height };
  };
}

/**
 * A box GRUB stretches round what it holds, as its nine pieces `PREFIX_{nw,n,ne,w,c,e,sw,s,se}`:
 * `box` cut at `side` across and `top` down from each corner, an edge and the middle a device
 * pixel long.
 */
async function nineSlice(page: Page, box: Box, side: number, top: number, prefix: string): Promise<void> {
  const { x, y, width, height } = box;
  const right = x + width - side;
  const foot = y + height - top;
  const pieces: Record<string, Box> = {
    nw: { x, y, width: side, height: top },
    n: { x: x + side, y, width: 1, height: top },
    ne: { x: right, y, width: side, height: top },
    w: { x, y: y + top, width: side, height: 1 },
    c: { x: x + side, y: y + top, width: 1, height: 1 },
    e: { x: right, y: y + top, width: side, height: 1 },
    sw: { x, y: foot, width: side, height: top },
    s: { x: x + side, y: foot, width: 1, height: top },
    se: { x: right, y: foot, width: side, height: top },
  };
  for (const [name, piece] of Object.entries(pieces)) await cut(page, piece, `${prefix}_${name}.png`);
}

/** The length custom property `name` as the boot screen draws it, in device pixels. */
async function measure(page: Page, name: string): Promise<number> {
  return page.evaluate((property) => {
    const probe = document.createElement("span");
    probe.style.cssText = `position: absolute; width: var(${property})`;
    document.querySelector(".boot-splash")!.append(probe);
    const width = probe.getBoundingClientRect().width;
    probe.remove();
    return width;
  }, name);
}

/**
 * GRUB's pictures: the key hints, the lit entry's box and the box an entry not lit keeps (GRUB
 * puts an entry's words inside its box's borders, so every entry needs the same ones), and the
 * text screens' box, its corners the surface radius.
 */
async function grub(page: Page, origin: string, scale: number, suffix: string): Promise<void> {
  const out = (name: string) => path.join(GRUB, `${name}${suffix}`);
  await open(page, origin, "variant-boot-menu", scale);
  await setCut(page, "all");
  await cut(page, whole(await rect(page, ".boot-foot .k-key-hints")), `${out("hints")}.png`);
  // The borders are the room a row leaves round its words: across, to where they start; down,
  // half what the row's height leaves round their line.
  await page.addStyleTag({ content: ".boot-menu .k-text { visibility: hidden !important; }" });
  await settle(page);
  const lit = whole(await rect(page, ".boot-menu > :nth-child(1)"));
  const words = await rect(page, ".boot-menu > :nth-child(1) .k-text");
  const side = Math.round(words.x - lit.x);
  const top = Math.floor((lit.height - (await measure(page, "--type-body_strong-line"))) / 2);
  await nineSlice(page, lit, side, top, out("select"));
  await nineSlice(page, whole(await rect(page, ".boot-menu > :nth-child(2)")), side, top, out("item"));
  if (scale === 1) {
    // One flat colour, as a picture: theme.txt's desktop-image, and GRUB_BACKGROUND, which makes
    // GRUB's terminal draw black as see-through, so the editor and the shell sit on the backdrop.
    await setCut(page, "backdrop");
    const screen = whole(await rect(page, ".boot-splash"));
    await cut(page, { x: screen.x, y: screen.y, width: 16, height: 16 }, path.join(GRUB, "background.png"));
  }
  await open(page, origin, "grub-shell", scale);
  await page.addStyleTag({ content: ".boot-terminal > * { visibility: hidden !important; }" });
  await setCut(page, "all");
  const corner = Math.ceil(await measure(page, "--radius-surface"));
  await nineSlice(page, whole(await rect(page, ".boot-terminal")), corner, corner, out("terminal_box"));
}

async function main(): Promise<void> {
  const at = process.argv.indexOf("--port");
  const port = at >= 0 ? Number(process.argv[at + 1]) : null;
  mkdirSync(PLYMOUTH, { recursive: true });
  mkdirSync(GRUB, { recursive: true });
  const { origin, vite } = await server(port);
  const browser = await chromium.launch({ executablePath: chromiumPath() });
  try {
    const context = await browser.newContext({ viewport: { width: 4096, height: 2400 }, deviceScaleFactor: 1 });
    await throughNode(context, origin);
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    // Plymouth's label plugin draws the messages other programs send in Geist, and GRUB's .pf2
    // fonts are rendered from these on the machine (`install_grub_theme`).
    mkdirSync(FONTS, { recursive: true });
    for (const file of FONT_FILES) copyFileSync(path.join(GUI_FONTS, file), path.join(FONTS, file));
    for (const { scale, suffix } of SCALES) {
      await plymouth(page, origin, scale, suffix);
      await grub(page, origin, scale, suffix);
    }
    if (errors.length > 0) throw new Error(`the Boot page failed: ${errors.join("; ")}`);
    process.stdout.write(`wrote the boot pictures into ${path.relative(REPO, PLYMOUTH)} and ${path.relative(REPO, GRUB)}\n`);
  } finally {
    await browser.close();
    await vite?.close();
  }
}

await main();
