// Drives the motion players of the built site (`dist/`) in headless Chromium and holds them to
// their recipes: seeking on the plot holds the exact frame, and each track's ball sits on its
// curve at the progress the browser is playing, for every easing and each of `neon.strike`'s
// steps, with the move's own tracks, reduced motion's, light mode's and the flicker off's. Each
// part alone moves with the whole, or with its own ball where a later track on its property wins
// the whole, a mark seeks to its moment, and the arrow keys step a 60 Hz frame.
//
//   node scripts/player-test.ts [--shard K/N] [PAGE...]
//
// `--shard K/N` checks the Kth of N slices of the pages in their settings (`shardOf`, every Nth
// page and setting), so CI shares them out among N jobs, a heavy page's settings in several. Each
// page's balls and seconds, its settings' in this run together, are printed once it and every page
// before it are done, so a run cut short still says what the pages up to there cost. It names
// every player that disagrees and fails. The browser is nixpkgs' Playwright Chromium
// (`PLAYWRIGHT_BROWSERS_PATH`, set by `nix develop`).
//
// Each call into the page waits for the renderer, which the players in view keep busy playing; a
// player out of view holds, as the page's live samples do. A seek is one call to find where to
// click, the click, and one call to read what it held. Each page in each setting runs in a page of
// its own, `MOCKUPS_JOBS` of them at once, one per CPU unless set: the players' playing keeps a CPU
// busy each, so more than that only takes turns. What it says reads by page, then setting, whatever
// finishes first.

import { existsSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { type Browser, chromium, type Page } from "playwright-core";
import { chosen, chromiumPath, inOrder, jobs, serve, shardOf } from "./browser.ts";

const FRAME = 1000 / 60;

/** How far a ball may sit from where its progress says, in the plot's pixels. */
const PIXEL = 0.01;

/** How far apart the ball's progress and the browser's may be. */
const PROGRESS = 1e-3;

/** What one page in one setting found: each disagreement, said, and how many balls it checked. */
class Findings {
  readonly failed: string[] = [];
  balls = 0;

  check(ok: boolean, what: string): void {
    if (!ok) this.failed.push(what);
  }
}

/** What one player shows held at a time: per ball, its progress, where it sits, and what plays. */
interface Held {
  time: number;
  /** The play control's words: "Play" once a seek has paused the player. */
  control: string | null;
  balls: { part: string; progress: number; cy: number; want: number; onCurve: boolean; played: number[]; alone: number[]; followed: boolean }[];
  head: number;
  cx: number[];
}

/** Reads player `index`'s plot, balls and the animated values of its sample and its parts alone. */
async function held(page: Page, index: number): Promise<Held> {
  return page.evaluate((index) => {
    const player = document.querySelectorAll<HTMLElement>(".page-player")[index]!;
    const plot = player.querySelector<SVGSVGElement>(".page-plot")!;
    const stage = player.querySelector(".page-player-stage")!;
    const alone = [...player.querySelectorAll(".page-part-stage")];
    // The player's clock is its own script animations: a CSS animation or transition on the
    // sample (a spinner's spin) runs on the component's clock, not the player's.
    const time = Number(stage.getAnimations({ subtree: true }).find((animation) => !(animation instanceof CSSAnimation || animation instanceof CSSTransition))?.currentTime ?? 0);
    // A length is read in logical pixels, as its recipe holds it.
    const value = (element: Element, property: string) => {
      const style = getComputedStyle(element);
      const [, pixels] = /^(.*)px$/.exec(style.getPropertyValue(property)) ?? [];
      return pixels === undefined ? Number(style.getPropertyValue(property)) : Number(pixels) / (Number(style.getPropertyValue("--scale")) || 1);
    };
    const curves = [...plot.querySelectorAll<SVGPathElement>(".page-plot-curve")];
    const undashed = (curve: SVGPathElement, test: (curve: SVGPathElement) => boolean) => {
      const dash = curve.style.strokeDasharray;
      curve.style.strokeDasharray = "none";
      const result = test(curve);
      curve.style.strokeDasharray = dash;
      return result;
    };
    const circles = [...plot.querySelectorAll<SVGCircleElement>(".page-plot-ball")];
    const keyOf = (ball: SVGCircleElement) => `${ball.dataset.target}|${ball.dataset.property}`;
    const balls = circles.map((ball, i) => {
      const target = ball.dataset.target!;
      const property = ball.dataset.property!;
      const progress = Number(ball.dataset.progress);
      const centre = new DOMPoint(Number(ball.getAttribute("cx")), Number(ball.getAttribute("cy")));
      return {
        part: target,
        progress,
        cy: Number(ball.getAttribute("cy")),
        // Where the ball's progress of 0 and 1 are drawn: its track's `from` and `to`.
        want: Number(ball.dataset.y0) + (Number(ball.dataset.y1) - Number(ball.dataset.y0)) * progress,
        // On the curve as drawn, not only where the plot's formula says: on its whole stroke, a
        // dash of it or a gap between two.
        onCurve: undashed(curves[i]!, (curve) => curve.isPointInStroke(centre)),
        played: [...stage.querySelectorAll(target)].map((element) => value(element, property)),
        alone: alone[i] ? [...alone[i]!.querySelectorAll(target)].map((element) => value(element, property)) : [],
        // A later track on the same target and property wins it on the whole sample, from its
        // lead's value on: the whole plays the last one's.
        followed: circles.some((other, j) => j > i && keyOf(other) === keyOf(ball)),
      };
    });
    const head = Number(plot.querySelector(".page-plot-head")!.getAttribute("x1"));
    const control = player.querySelector(".page-player-controls .site-control")?.textContent ?? null;
    return { time: time % Number(plot.dataset.total), control, balls, head, cx: balls.map((_, i) => Number(plot.querySelectorAll(".page-plot-ball")[i]!.getAttribute("cx"))) };
  }, index);
}

/** Clicks player `index`'s plot where time `t` is drawn. */
async function seek(page: Page, index: number, t: number): Promise<void> {
  const { x, y } = await page.evaluate(
    ({ index, t }) => {
      const plot = document.querySelectorAll<SVGSVGElement>(".page-plot")[index]!;
      // As Playwright scrolls a locator into view: centred, and only when it isn't all in view,
      // so the site's pinned toolbar never covers the click.
      let box = plot.getBoundingClientRect();
      if (box.top < 0 || box.bottom > innerHeight) {
        plot.scrollIntoView({ block: "center" });
        box = plot.getBoundingClientRect();
      }
      const zoom = box.width / plot.clientWidth;
      const x0 = Number(plot.dataset.x0);
      const x1 = Number(plot.dataset.x1);
      return { x: box.x + (x0 + (t / Number(plot.dataset.total)) * (x1 - x0)) * zoom, y: box.y + box.height / 3 };
    },
    { index, t },
  );
  await page.mouse.click(x, y);
}

/** The times worth seeking a move to: inside each of its tracks' spans and each strike's steps. */
async function moments(page: Page, index: number): Promise<number[]> {
  return page.evaluate((index) => {
    const player = document.querySelectorAll<HTMLElement>(".page-player")[index]!;
    const plot = player.querySelector<HTMLElement>(".page-plot")!;
    // The loop's ends too, so a move done at once, with one mark, is sampled either side of it.
    const marks = [0, Number(plot.dataset.total), ...[...player.querySelectorAll(".page-plot-mark")].map((mark) => Number(mark.getAttribute("data-at")))].sort((a, b) => a - b);
    // Between each two marks: a quarter, half and three quarters of the way, so each eased span and
    // each strike step is sampled away from the keyframes' edges.
    const times: number[] = [];
    for (let i = 1; i < marks.length; i++) {
      for (const share of [0.25, 0.5, 0.75]) times.push(marks[i - 1]! + share * (marks[i]! - marks[i - 1]!));
    }
    return times;
  }, index);
}

/** The values each player's tracks go between, from the page's own recipes, by move and set. */
async function ranges(page: Page): Promise<Map<string, { from: number; to: number }[]>> {
  const recipes = (await page.evaluate(() => window.kubaos.motion())) as Record<string, unknown> | null;
  const found = new Map<string, { from: number; to: number }[]>();
  for (const list of Object.values(recipes ?? {})) {
    if (!Array.isArray(list)) continue;
    for (const move of list as { name: string; tracks: unknown; reduced: unknown; daylight?: unknown; unflickered?: unknown }[]) {
      const at = (end: { value: number } | { logicalPx: number }) => ("value" in end ? end.value : end.logicalPx);
      const of = (tracks: unknown) =>
        (tracks as { from: Parameters<typeof at>[0]; to: Parameters<typeof at>[0] }[]).map((track) => ({ from: at(track.from), to: at(track.to) }));
      found.set(`${move.name}|tracks`, of(move.tracks));
      if (move.reduced !== "same") found.set(`${move.name}|reduced`, of(move.reduced));
      if (move.daylight) found.set(`${move.name}|daylight`, of(move.daylight));
      if (move.unflickered) found.set(`${move.name}|unflickered`, of(move.unflickered));
    }
  }
  return found;
}

async function testPage(page: Page, origin: string, level: string, slug: string, query: string, set: string, found: Findings): Promise<void> {
  await page.goto(`${origin}/index.html?${query}#/${level}/${slug}`);
  await page.evaluate(() => window.kubaos.ready);
  await page.waitForFunction((want) => document.getElementById("page")?.dataset.page === want, slug);
  // Every glow on the page, the players' parts alone among them, is drawn: masked, never a block.
  const bare = await page.evaluate(() => [...document.querySelectorAll<HTMLElement>(".k-glow")].filter((glow) => !glow.style.maskImage).length);
  found.check(bare === 0, `${slug} (${query}): ${bare} glows drawn without their mask`);
  const values = await ranges(page);
  const names = await page.locator(".page-player-words > :first-child").allTextContents();
  for (const [index, name] of names.entries()) {
    const where = `${slug}, ${name} (${query})`;
    const tracks = values.get(`${name}|${set}`) ?? values.get(`${name}|tracks`)!;
    let checked = 0;
    for (const t of await moments(page, index)) {
      await seek(page, index, t);
      const shown = await held(page, index);
      found.check(shown.control === "Play", `${where}: seeking didn't pause`);
      shown.balls.forEach((ball, i) => {
        const range = tracks[i]!;
        // A track that holds still (reduced motion's 0 to 0) has no way to go: it plays on its
        // ball's progress while it holds its value.
        const progressOf = (v: number) =>
          range.to === range.from ? (Math.abs(v - range.from) <= 1e-6 ? ball.progress : Number.NaN) : (v - range.from) / (range.to - range.from);
        const playing = ball.played.map(progressOf);
        found.check(Math.abs(ball.cy - ball.want) <= PIXEL, `${where} at ${shown.time} ms: ${ball.part}'s ball at y ${ball.cy}, its progress ${ball.progress} is drawn at ${ball.want}`);
        found.check(ball.onCurve, `${where} at ${shown.time} ms: ${ball.part}'s ball is off its curve`);
        found.check(Math.abs(shown.cx[i]! - shown.head) <= 1, `${where} at ${shown.time} ms: ${ball.part}'s ball isn't on the playhead`);
        if (ball.followed) {
          // Its part alone plays it alone: held to its own ball, as the whole is to the last's.
          for (const v of ball.alone) {
            const p = progressOf(v);
            found.check(Math.abs(p - ball.progress) <= PROGRESS, `${where} at ${shown.time} ms: ${ball.part} alone plays at ${p}, its ball says ${ball.progress}`);
          }
        } else {
          for (const p of playing) {
            found.check(Math.abs(p - ball.progress) <= PROGRESS, `${where} at ${shown.time} ms: ${ball.part} plays at ${p}, its ball says ${ball.progress}`);
          }
          for (const v of ball.alone) {
            found.check(Math.abs(v - (ball.played[0] ?? v)) <= 1e-6, `${where} at ${shown.time} ms: ${ball.part} alone plays ${v}, the whole ${ball.played[0]}`);
          }
        }
        checked++;
        found.balls++;
      });
    }
    found.check(checked > 0, `${where}: nothing checked`);

    // A mark goes to its exact moment, and → steps one frame from there.
    const ticks = page.locator(".page-player").nth(index).locator(".page-plot-mark");
    const mark = ticks.nth(Math.min(1, (await ticks.count()) - 1));
    const at = Number(await mark.getAttribute("data-at"));
    const total = Number(await page.locator(".page-plot").nth(index).getAttribute("data-total"));
    // The loop's end is the next loop's start: a mark there holds a microsecond before it, and →
    // stays on the last frame.
    const last = Math.ceil(total / FRAME - 1e-6) - 1;
    const want = Math.min(at, total - 1e-3);
    await mark.locator("rect").dispatchEvent("pointerdown", { pointerId: 1, button: 0, isPrimary: true });
    const marked = await held(page, index);
    found.check(Math.abs(marked.time - want) < 1e-6, `${where}: the mark at ${at} ms held ${marked.time} ms`);
    await page.locator(".page-plot-box").nth(index).focus();
    await page.keyboard.press("ArrowRight");
    const stepped = await held(page, index);
    const frame = Math.min(Math.floor(want / FRAME + 1e-6) + 1, last);
    found.check(Math.abs(stepped.time - frame * FRAME) < 1e-6, `${where}: → from ${at} ms held ${stepped.time} ms, not frame ${frame}'s ${frame * FRAME}`);
    await page.keyboard.press("Shift+ArrowLeft");
    const back = await held(page, index);
    found.check(Math.abs(back.time - Math.max(0, frame - 10) * FRAME) < 1e-6, `${where}: Shift+← held ${back.time} ms`);

    // Pointing at a part, by its stage, its curve, its legend key or its row, picks it everywhere:
    // its row, its curve, its ball, its stage, and an outline of its layers on the whole.
    const player = page.locator(".page-player").nth(index);
    const alone = player.locator(".page-part-alone");
    // The parts alone stack one under another, each a full row, in the legend's order.
    const stacked = await player.evaluate((element) => {
      // A key's words are its first line of words; the rest is the other mode's room, unseen.
      const words = (key: Element | null) => key?.querySelector(".page-plot-words > :first-child")?.textContent;
      const keys = [...element.querySelectorAll(".page-plot-legend .page-plot-key")].map(words);
      const rows = [...element.querySelectorAll<HTMLElement>(".page-part-alone")];
      // A move of one part has no parts alone; a move of more has one per legend key.
      if (rows.length !== (keys.length > 1 ? keys.length : 0)) return false;
      const width = element.querySelector<HTMLElement>(".page-plot-box")?.getBoundingClientRect().width ?? 0;
      return rows.every((row, i) => {
        const box = row.getBoundingClientRect();
        const above = rows[i - 1]?.getBoundingClientRect();
        return (!above || box.top >= above.bottom) && Math.abs(box.width - width) < 0.5 && words(row.querySelector(".page-plot-key")) === keys[i];
      });
    });
    found.check(stacked, `${where}: the parts alone don't stack one under another in the legend's order`);
    const pointers = (i: number) => [
      alone.nth(i),
      player.locator(".page-plot-legend .page-plot-key").nth(i),
      player.locator(`tr[data-pick="${i}"][data-pick-set="${set}"]`).first(),
    ];
    for (let i = 0; i < (await alone.count()); i++) {
      for (const pointer of pointers(i)) {
        if ((await pointer.count()) === 0) continue;
        // In the middle of the window: scrolled only just into view, it can sit under the site's toolbar, which takes the pointer.
        await pointer.evaluate((element) => element.scrollIntoView({ block: "center" }));
        await pointer.hover();
        const picked = await player.evaluate((element, i) => {
          const of = (selector: string) => [...element.querySelectorAll(`${selector}[data-picked]`)].map((item) => item.getAttribute("data-pick"));
          return {
            curves: of(".page-plot-curve"),
            balls: of(".page-plot-ball"),
            stages: of(".page-part-alone"),
            rows: of("tr"),
            outlines: element.querySelectorAll(".page-player-outline").length,
            want: String(i),
          };
        }, i);
        const one = (list: (string | null)[]) => list.length === 1 && list[0] === picked.want;
        found.check(one(picked.curves) && one(picked.balls) && one(picked.stages) && one(picked.rows) && picked.outlines > 0, `${where}: part ${i} picked ${JSON.stringify(picked)}`);
        await page.mouse.move(0, 0);
      }
    }
    // A curve is found by the pointer too: the last track's, drawn over any it shares a curve with.
    if ((await alone.count()) > 0) {
      // In the middle of the window, clear of the site's toolbar, which stays at its top.
      await player.locator(".page-plot").evaluate((plot) => plot.scrollIntoView({ block: "center" }));
      const spot = await player.evaluate((element) => {
        const hit = [...element.querySelectorAll<SVGPathElement>(".page-plot-curve-hit")].at(-1)!;
        const plot = hit.ownerSVGElement!;
        const length = hit.getTotalLength();
        const box = plot.getBoundingClientRect();
        const zoom = box.width / plot.clientWidth;
        const at = (share: number) => {
          const point = hit.getPointAtLength(length * share);
          return { x: box.left + point.x * zoom, y: box.top + point.y * zoom };
        };
        // Along the curve, as near its middle as the pointer can reach it: inside the move, away
        // from the axes, and clear of the page's pinned bands, which a tall plot scrolls under.
        const shares = Array.from({ length: 41 }, (_, i) => 0.5 + (i % 2 === 0 ? 1 : -1) * Math.ceil(i / 2) * 0.01);
        const spot = shares.map(at).find(({ x, y }) => document.elementFromPoint(x, y) === hit) ?? at(0.5);
        return { ...spot, want: hit.getAttribute("data-pick") };
      });
      await page.mouse.move(spot.x, spot.y);
      const curve = await player.evaluate((element) => element.querySelector(".page-plot-curve[data-picked]")?.getAttribute("data-pick") ?? null);
      found.check(curve === spot.want, `${where}: hovering curve ${spot.want} picked ${curve}`);
      await page.mouse.move(0, 0);
    }
  }
}

async function main(): Promise<void> {
  const args = process.argv.slice(2);
  const at = args.indexOf("--shard");
  const shard = at < 0 ? undefined : args[at + 1];
  if (at >= 0 && shard === undefined) throw new Error("--shard needs K/N");
  const named = at < 0 ? args : args.filter((_, index) => index !== at && index !== at + 1);
  const dist = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../dist");
  if (!existsSync(path.join(dist, "index.html"))) throw new Error(`no built site in ${dist}: run \`just mockups-build\``);
  const origin = await serve(dist);
  const browser = await chromium.launch({ executablePath: chromiumPath() });
  const tabs: Tab[] = [];
  let failures = 0;
  let balls = 0;
  // Each page's balls and the seconds its settings took, one after another, as they are done.
  const spent = new Map<string, { balls: number; took: number; settings: number }>();
  const errors: string[] = [];
  const report = (what: string) => {
    failures++;
    process.stderr.write(`player-test: ${what}\n`);
  };
  try {
    // `all` draws every move in a player of its own, at its sample's own size.
    const base = "all&text=short&window=Default";
    const settings = [
      ["mode=dark&scale=1&speed=1&reduced=off&flicker=on", "tracks"],
      ["mode=light&scale=1.5&speed=1&reduced=off&flicker=on", "daylight"],
      ["mode=dark&scale=1&speed=2&reduced=off&flicker=on", "tracks"],
      ["mode=dark&scale=1&speed=1&reduced=on&flicker=on", "reduced"],
      ["mode=dark&scale=1&speed=1&reduced=off&flicker=off", "unflickered"],
    ] as const;
    const count = jobs();
    tabs.push(await open(browser));
    const first = tabs[0]!.page;
    await first.goto(`${origin}/index.html?${base}&${settings[0][0]}`);
    await first.evaluate(() => window.kubaos.ready);
    const pages = chosen(await first.evaluate(() => window.kubaos.pages), named);
    const every = pages.flatMap(({ level, slug }) => settings.map(([query, set]) => ({ level, slug, query: `${base}&${query}`, set })));
    const items = shard === undefined ? every : shardOf(every, shard);
    if (shard !== undefined) process.stdout.write(`player-test: shard ${shard}, ${items.length} of ${every.length} pages in their settings\n`);
    // How many of each page's settings this run checks, so its line prints once they are done.
    const settingsOf = new Map<string, number>();
    for (const { slug } of items) settingsOf.set(slug, (settingsOf.get(slug) ?? 0) + 1);
    tabs.push(...(await Promise.all(Array.from({ length: Math.min(count, items.length) - 1 }, () => open(browser)))));
    await inOrder(
      items,
      count,
      async ({ level, slug, query, set }, worker) => {
        const tab = tabs[worker]!;
        const found = new Findings();
        const start = Date.now();
        // A throw names its page and settings, as the pages run side by side.
        await testPage(tab.page, origin, level, slug, query, set, found).catch((error: unknown) => {
          throw new Error(`${slug} (${query}): ${error instanceof Error ? error.message : String(error)}`);
        });
        return { found, errors: tab.errors.splice(0), took: Date.now() - start };
      },
      ({ found, errors: thrown, took }, { slug }) => {
        for (const what of found.failed) report(what);
        balls += found.balls;
        errors.push(...thrown);
        const page = spent.get(slug) ?? { balls: 0, took: 0, settings: 0 };
        page.balls += found.balls;
        page.took += took;
        page.settings++;
        spent.set(slug, page);
        if (page.settings === settingsOf.get(slug)) process.stdout.write(`player-test: ${slug}: ${page.balls} balls, ${(page.took / 1000).toFixed(1)} s\n`);
      },
    );
  } finally {
    for (const tab of tabs) clearInterval(tab.collector);
    for (const tab of tabs) errors.push(...tab.errors.splice(0));
    if (errors.length > 0) report(`the page failed: ${errors.join("; ")}`);
    await browser.close();
  }
  if (failures > 0) {
    process.stderr.write(`player-test: ${failures} failed\n`);
    process.exit(1);
  }
  process.stdout.write(`player-test: every player holds its recipe, ${balls} balls checked\n`);
}

/** A worker's page, with the errors it has thrown since its last page, and its collector. */
interface Tab {
  readonly page: Page;
  readonly errors: string[];
  readonly collector: NodeJS.Timeout;
}

/** Opens a page in a context of its own, so its pointer, focus and hover are its own. */
async function open(browser: Browser): Promise<Tab> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1, reducedMotion: "no-preference" });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("crash", () => errors.push(`the page crashed at ${page.url()}`));
  // The players restyle their samples every frame, and what that leaves behind is the renderer's
  // garbage, which Chromium collects along with the script heap's: that heap stays so small that
  // it hardly ever does. Left alone, a page of many players grows by a gigabyte every quarter of a
  // minute, and five of them run a 16 GB runner out of memory; collected every second, each stays
  // near 300 MB.
  const session = await context.newCDPSession(page);
  let collecting = false;
  const collector = setInterval(() => {
    if (collecting) return;
    collecting = true;
    session
      .send("HeapProfiler.collectGarbage")
      .catch(() => undefined)
      .finally(() => (collecting = false));
  }, 1000);
  return { page, errors, collector };
}

main().catch((error: unknown) => {
  process.stderr.write(`player-test: ${error instanceof Error ? error.message : String(error)}\n`);
  process.exit(1);
});
