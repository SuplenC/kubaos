// The Command menu's "Install a package" View and the two ways into it: the Item "Install a
// package…", and the search's fallback row "Search packages for “…”" under every real match, which
// opens the View with what was typed already in its filter. The View is a list View that filters
// itself over the user's nixpkgs: an apt name's match first, then names, then descriptions. Each row
// ends in the version, Installed or KubaOS; ↵ installs as a job under the field, or on an Installed
// row asks before it removes.
//
// Built from the menu's parts (`menu-parts.ts`) and the library. The draft parts below fill what
// those can't say yet, each marked as one.

import type { Words } from "../../lib/content.ts";
import { descriptionList, type Fact } from "../../lib/description.ts";
import { emptyState } from "../../lib/empty-state.ts";
import { field } from "../../lib/field.ts";
import type { KeyHint } from "../../lib/keycap.ts";
import { filling, gap, row, stack } from "../../lib/layout.ts";
import type { Result } from "../../lib/list-detail.ts";
import type { Job } from "../../lib/progress-panel.ts";
import { clamped, text } from "../../lib/text.ts";
import { raw } from "../../lib/tokens.ts";
import { doesntApply, nonEmpty, page } from "../../site/page.ts";
import { settings } from "../../site/settings.ts";
import { actionPanel, back, confirmLine, ITEMS, type Item, jobs, measuresOf, panel, result, results, type ScreenName } from "./menu-parts.ts";

type Shown = "rest" | "selected" | "disabled" | "loading" | "empty";

// ---------------------------------------------------------------- the packages --

/** Who already has it: you added it (`kubaos.d` lists it), or the release ships it. */
type Have = "you" | "kubaos";

interface Package {
  readonly name: string;
  readonly version: string;
  readonly description: string;
  /** apt's names for it, from the apt-name table. */
  readonly apt?: readonly string[];
  readonly commands: string;
  readonly licence: string;
  readonly homepage: string;
  readonly have?: Have;
  readonly unfree?: boolean;
}

/** The sample's nixpkgs, as the approved sketch has it. */
const PACKAGES: readonly Package[] = [
  { name: "protobuf", version: "34.1", description: "Protocol Buffers: protoc and its libraries", apt: ["protobuf-compiler", "libprotobuf-dev"], commands: "protoc", licence: "BSD-3-Clause", homepage: "protobuf.dev" },
  { name: "protoc-gen-go", version: "1.36.10", description: "Go code generator for protoc", commands: "protoc-gen-go", licence: "BSD-3-Clause", homepage: "github.com/protocolbuffers/protobuf-go" },
  { name: "protoc-gen-prost", version: "0.4.0", description: "Rust code generator for protoc (prost)", commands: "protoc-gen-prost", licence: "Apache-2.0", homepage: "github.com/neoeinstein/protoc-gen-prost" },
  { name: "buf", version: "1.57.2", description: "Lints Protobuf, checks breaking changes, generates code", commands: "buf", licence: "Apache-2.0", homepage: "buf.build" },
  { name: "grpcurl", version: "1.9.3", description: "curl for gRPC servers", commands: "grpcurl", licence: "MIT", homepage: "github.com/fullstorydev/grpcurl" },
  { name: "openssl", version: "3.6.0", description: "TLS and cryptography: the library and its tool", apt: ["libssl-dev", "openssl"], commands: "openssl", licence: "Apache-2.0", homepage: "openssl.org" },
  { name: "ripgrep", version: "15.1.0", description: "Searches folders for a pattern", apt: ["ripgrep"], commands: "rg", licence: "Unlicense, MIT", homepage: "github.com/BurntSushi/ripgrep", have: "kubaos" },
  { name: "postgresql_17", version: "17.7", description: "PostgreSQL, the database: server and client", apt: ["postgresql", "postgresql-client"], commands: "psql, postgres", licence: "PostgreSQL", homepage: "postgresql.org", have: "you" },
  { name: "discord", version: "0.0.118", description: "Voice, video and text chat", commands: "discord", licence: "Unfree", homepage: "discord.com", have: "you", unfree: true },
  { name: "slack", version: "4.47.65", description: "Team chat", commands: "slack", licence: "Unfree", homepage: "slack.com", unfree: true },
  { name: "htop", version: "3.4.1", description: "Interactive process viewer", apt: ["htop"], commands: "htop", licence: "GPL-2.0", homepage: "htop.dev" },
];

interface Suite {
  readonly language: string;
  /** The apt names the Suite owns. */
  readonly owns: readonly string[];
  readonly description: string;
}

const SUITES: readonly Suite[] = [
  { language: "Python", owns: ["python3-pip", "python3", "python3-venv", "pipx"], description: "Python, uv and the language server: pip's job is uv's" },
  { language: "Go", owns: ["golang", "golang-go"], description: "Go, gopls and the debugger" },
  { language: "Node", owns: ["nodejs", "npm"], description: "Node, npm, Bun and the language server" },
  { language: "Rust", owns: ["cargo", "rustc"], description: "rustup, cargo, rust-analyzer and the linker setup" },
];

/** One row of the View: a package, or a Suite a name it owns gave; `apt` the apt name it matched. */
type Hit = { readonly kind: "package"; readonly pkg: Package; readonly apt?: string } | { readonly kind: "suite"; readonly suite: Suite; readonly apt: string };

/** The View's search: a Suite's or an apt name's match first, then names, then descriptions. */
function search(typed: string, packages: readonly Package[]): Hit[] {
  const query = typed.trim().toLowerCase();
  if (query === "") return [];
  const hits: Hit[] = SUITES.filter((suite) => suite.owns.includes(query)).map((suite) => ({ kind: "suite", suite, apt: query }));
  const taken = new Set<Package>();
  const add = (pkg: Package, apt?: string) => {
    taken.add(pkg);
    hits.push({ kind: "package", pkg, ...(apt ? { apt } : {}) });
  };
  for (const pkg of packages) if (pkg.apt?.includes(query)) add(pkg, query);
  for (const pkg of packages) if (!taken.has(pkg) && pkg.name.includes(query)) add(pkg);
  for (const pkg of packages) if (!taken.has(pkg) && pkg.description.toLowerCase().includes(query)) add(pkg);
  return hits;
}

/** The world a sample is drawn in: unfree packages on or off, and who has what now. */
interface World {
  readonly unfreeOff?: boolean;
  readonly packages?: readonly Package[];
}

const TRY = { title: "Try it in a terminal", keys: "⌃↵" };
const HOMEPAGE = { title: "Open homepage", keys: "⌃O" };
const COPY = { title: "Copy name", keys: "⌃⇧C" };

function actionsOf(hit: Hit): Result["actions"] {
  if (hit.kind === "suite") return [{ title: `Install the ${hit.suite.language} Suite`, keys: "↵" }];
  if (hit.pkg.have === "kubaos") return [TRY, HOMEPAGE, COPY];
  return [{ title: hit.pkg.have === "you" ? "Remove" : "Install", keys: "↵" }, TRY, HOMEPAGE, COPY];
}

/** The first Action's key and name, which ↵ runs; none on a KubaOS row. */
function enterHint(hit: Hit | undefined): KeyHint[] {
  if (!hit || (hit.kind === "package" && hit.pkg.have === "kubaos")) return [];
  return [["↵", hit.kind === "suite" ? "Install" : hit.pkg.have === "you" ? "Remove" : "Install"]];
}

const dimmed = (pkg: Package, world: World) => (pkg.unfree ?? false) && (world.unfreeOff ?? false) && pkg.have === undefined;

/** A hit as the menu's Result: the package symbol on its tile, the name over the description, the answer at the end. */
function hitResult(hit: Hit, index: number, typed: string, world: World): Result {
  const apt = hit.apt ? `apt's ${hit.apt} · ` : "";
  if (hit.kind === "suite") {
    const item: Item = { title: `Install the ${hit.suite.language} Suite`, subtitle: `${apt}${hit.suite.description}`, extension: "kubaos", symbol: "code", answer: "Suite", actions: actionsOf(hit) };
    return { ...result(item, index), hints: [...enterHint(hit), ["⌃K", "Actions"]] };
  }
  const { pkg } = hit;
  const answer = pkg.have === "kubaos" ? "KubaOS" : pkg.have === "you" ? "Installed" : pkg.version;
  const item: Item = {
    title: pkg.name,
    subtitle: `${apt}${pkg.description}`,
    extension: "kubaos",
    symbol: "package",
    answer,
    actions: actionsOf(hit),
    ...(dimmed(pkg, world) ? { unavailable: "Unfree packages are off" } : {}),
  };
  const shown = result(item, index, typed);
  return {
    ...shown,
    // Draft: the `unfree` tag as the row's Neutral chip, the library's fact at a row's end.
    row: { ...shown.row, ...(pkg.unfree ? { chips: [{ kind: "Neutral", label: "unfree" }] } : {}) },
    hints: [...enterHint(hit), ["⌃K", "Actions"]],
  };
}

// ---------------------------------------------------------------- draft parts --

/** What the pane says of a package, past what the Result carries. */
interface PaneWords {
  readonly title: string;
  readonly description: string;
  readonly state: string;
  readonly facts: readonly Fact[];
}

function paneWords(pkg: Package): PaneWords {
  const state = pkg.have === "kubaos" ? "Comes with KubaOS: nothing to install." : pkg.have === "you" ? "Installed: you added it." : "Not installed.";
  return {
    title: `${pkg.name} ${pkg.version}`,
    description: pkg.description,
    state,
    facts: [
      { label: "Commands", value: pkg.commands },
      ...(pkg.apt ? [{ label: "apt's name", value: pkg.apt.join(", ") }] : []),
      { label: "Licence", value: pkg.licence },
      { label: "Homepage", value: pkg.homepage },
      { label: "From", value: "your nixpkgs" },
    ],
  };
}

/**
 * Draft part: a package's pane. The menu's pane (`list-detail.ts`) shows a Result's title, subtitle
 * and kind; a package's shows its name and version, its description, its state in the kind's place,
 * then its facts as a DescriptionList `space.s16` under them, over the pane's own Actions and keys.
 * It rewrites each pane the menu draws, so the crossfade between rows is the menu's own.
 */
function packagePane(menu: HTMLElement, words: (title: string) => PaneWords | undefined): HTMLElement {
  const room = menu.querySelector<HTMLElement>(".k-menu-pane-room");
  if (!room) return menu;
  const rewrite = (content: Element) => {
    if (!(content instanceof HTMLElement) || content.dataset.empty !== undefined || content.dataset.package !== undefined) return;
    const top = content.firstElementChild as HTMLElement | null;
    const mark = top?.firstElementChild;
    const said = words(top?.children[2]?.textContent ?? "");
    if (!top || !mark || !said) return;
    content.dataset.package = "";
    const fresh = stack(
      0,
      "start",
      mark,
      gap("s16"),
      clamped(said.title, "heading", "on_surface", 3),
      gap("s4"),
      clamped(said.description, "body", "on_surface_variant", 4),
      gap("s8"),
      text(said.state, "label", "on_surface_variant"),
      gap("s16"),
      filling(descriptionList(said.facts)),
    );
    top.replaceWith(filling(fresh));
  };
  [...room.children].forEach(rewrite);
  new MutationObserver((changes) => changes.forEach((change) => change.addedNodes.forEach((node) => rewrite(node as Element)))).observe(room, { childList: true });
  return menu;
}

/**
 * Draft part: the View's own empty state. The menu's list says "No results" or "Nothing here yet";
 * this View says its own words, on the library's EmptyState, in the same room.
 */
function ownEmpty(menu: HTMLElement, symbol: string, title: string, body: string): HTMLElement {
  menu.querySelector(".k-menu-empty")?.replaceChildren(emptyState({ icon: symbol, title, body }));
  return menu;
}

// ---------------------------------------------------------------- the View --

const PLACEHOLDER = "Search packages, or paste an apt name";

/** The View's head: Back, then its filter, the keyboard in it unless the Action panel has it. */
function viewHead(filter: HTMLElement, backPinned?: "lit" | "pressed"): HTMLElement {
  const head = row("s8", "centre", back(backPinned), filling(filter));
  head.classList.add("m-head");
  return head;
}

const filterField = (typed: string, lit: boolean) => field({ placeholder: PLACEHOLDER, icon: "search", ...(typed ? { value: typed } : {}), ...(lit ? { pinned: "lit" as const } : {}) });

interface ViewSpec extends World {
  readonly typed?: string;
  readonly current?: number;
  readonly screen?: ScreenName;
  readonly rows?: number;
  /** The Action panel open on the selected row, its entry lit. */
  readonly actionsAt?: number;
  readonly confirming?: boolean;
  readonly jobs?: readonly Job[];
  /** The filter, a live sample's own field. */
  readonly filter?: HTMLElement;
  readonly onTake?: (index: number) => void;
}

/** The "Install a package" View. */
function view(spec: ViewSpec = {}): HTMLElement {
  const typed = spec.typed ?? "";
  const packages = spec.packages ?? PACKAGES;
  const hits = search(typed, packages);
  const shown = hits.map((hit, index) => hitResult(hit, index, typed, spec));
  const current = spec.current ?? 0;
  const hit = hits[current];
  const measures = measuresOf(spec.screen ?? "full");
  const open = spec.actionsAt !== undefined && hit !== undefined;
  const footer = spec.confirming && hit?.kind === "package" ? { footer: confirmLine(`Remove ${hit.pkg.name}? It's taken out at the next switch.`) } : {};
  const menu = panel({
    screen: spec.screen ?? "full",
    head: viewHead(spec.filter ?? filterField(typed, !open)),
    query: "",
    results: shown,
    current,
    hints: [["↑↓", "Select"], ...enterHint(hit), ["⌃K", "Actions"], ["Esc", typed ? "Clear" : "Back"]],
    ...(spec.rows ? { rows: spec.rows } : {}),
    ...(spec.jobs?.length ? { under: jobs(spec.jobs) } : {}),
    ...(open ? { over: [actionPanel(actionsOf(hit), measures, spec.actionsAt)] } : {}),
    ...footer,
    ...(spec.onTake ? { onTake: spec.onTake } : {}),
  });
  if (typed === "") ownEmpty(menu, "package", "Search every package", "A name, a word from what it does, or the apt name from a vendor's page.");
  else if (hits.length === 0) ownEmpty(menu, "search_off", `No package called “${typed.trim()}”`, "Try a shorter name, or a word from what it does.");
  return packagePane(menu, (title) => {
    const pkg = packages.find((each) => each.name === title);
    return pkg ? paneWords(pkg) : undefined;
  });
}

/** Who has `name` now, in a copy of the sample's packages. */
const having = (name: string, have: Have | undefined): Package[] => PACKAGES.map((pkg) => (pkg.name === name ? { ...pkg, have } : pkg)) as Package[];

/** The index of `name`'s row among the hits for `typed`. */
const rowOf = (typed: string, name: string, packages: readonly Package[] = PACKAGES) => search(typed, packages).findIndex((hit) => hit.kind === "package" && hit.pkg.name === name);

// ---------------------------------------------------------------- the root search --

/** The Item that opens the View, found by install, package, apt, nix. */
const INSTALL: Item = {
  title: "Install a package…",
  subtitle: "Search every package, by name or apt name",
  extension: "kubaos",
  symbol: "package",
  keywords: ["install", "package", "apt", "nix"],
  actions: [{ title: "Open", keys: "↵" }],
};

/** The fallback row Kotodama adds under the matches while they leave rows empty. */
const fallback = (query: string): Item => ({
  title: `Search packages for “${query}”`,
  subtitle: "Opens Install a package with your words in it",
  extension: "kubaos",
  symbol: "package",
  actions: [{ title: "Open", keys: "↵" }],
});

const ROOT_HINTS: readonly KeyHint[] = [
  ["↵", "Open"],
  ["⌃K", "Actions"],
];

/** The root search's Results: the real matches, then the fallback where they leave rows empty. */
function rootResults(query: string, screen: ScreenName = "full"): { results: Result[]; fallbackAt: number; installAt: number } {
  const items = [...ITEMS, INSTALL];
  const matches = results(query, items).map((each) => ({ ...each, hints: ROOT_HINTS }));
  const installAt = matches.findIndex((each) => each.row.title === INSTALL.title);
  if (query === "" || matches.length >= measuresOf(screen).rows) return { results: matches, fallbackAt: -1, installAt };
  return { results: [...matches, { ...result(fallback(query), matches.length), hints: ROOT_HINTS }], fallbackAt: matches.length, installAt };
}

function rootSearch(query: string, extra: { current?: number; search?: HTMLElement; onTake?: (index: number) => void; screen?: ScreenName; rows?: number } = {}): HTMLElement {
  const head = row("s8", "centre", filling(extra.search ?? field({ placeholder: "Search apps, projects and windows. Sums work too", icon: "search", ...(query ? { value: query } : {}), pinned: "lit" })));
  head.classList.add("m-head");
  return panel({
    screen: extra.screen ?? "full",
    head,
    query,
    results: rootResults(query, extra.screen).results,
    hints: [["↑↓", "Select"], ["⌃K", "Actions"], ["Esc", query ? "Clear" : "Close"]],
    ...(extra.current !== undefined ? { current: extra.current } : {}),
    ...(extra.rows ? { rows: extra.rows } : {}),
    ...(extra.onTake ? { onTake: extra.onTake } : {}),
  });
}

// ---------------------------------------------------------------- the stage --

/** A demo's wait, by a duration token: how long the sample's stand-in switch takes, and how long its line stays done. */
const waitOf = (token: string) => Number.parseFloat(raw(`duration-${token}`)) * (raw(`duration-${token}`).endsWith("ms") ? 1 : 1000) / settings().speed;

/**
 * The stage: the View, opened from “protoc”. Type to search; ↑ ↓ select; ↵ installs as a job under
 * the field, or on an Installed row asks first; Ctrl+K the Action panel; Esc clears, then goes Back
 * to the search, where ↵ on the fallback row opens the View again.
 */
function live(unfreeOff: boolean): HTMLElement {
  const room = document.createElement("span");
  let at: "root" | "view" = "view";
  let rootQuery = "protoc";
  let typed = "protoc";
  let current = 0;
  let actionsAt: number | null = null;
  let confirming = false;
  let packages: Package[] = [...PACKAGES];
  let running: Job[] = [];
  let lastDrawn: HTMLElement | null = null;

  const indexNow = () => {
    const rows = lastDrawn ? [...lastDrawn.querySelectorAll(".k-command .k-list-row")] : [];
    const index = rows.findIndex((each) => each.hasAttribute("data-current"));
    return index >= 0 ? index : current;
  };
  const makeView = (value: string) =>
    field({
      placeholder: PLACEHOLDER,
      icon: "search",
      ...(value ? { value } : {}),
      onInput: (next) => {
        typed = next;
        current = 0;
        actionsAt = null;
        confirming = false;
        draw(true);
      },
    });
  const makeRoot = (value: string) =>
    field({
      placeholder: "Search apps, projects and windows. Sums work too",
      icon: "search",
      ...(value ? { value } : {}),
      onInput: (next) => {
        rootQuery = next;
        current = 0;
        draw(true);
      },
    });
  let viewField = makeView(typed);
  let rootField = makeRoot(rootQuery);

  const hitsNow = () => search(typed, packages);
  const setHave = (name: string, have: Have | undefined) => {
    packages = packages.map((pkg) => (pkg.name === name ? ({ ...pkg, have } as Package) : pkg));
  };

  const install = (pkg: Package) => {
    const job: Job = { title: `Installing ${pkg.name}`, state: "running", progress: -1, message: "Switching" };
    running = [...running, job];
    draw(true);
    window.setTimeout(() => {
      const done: Job = { ...job, state: "succeeded", message: "Done" };
      running = running.map((each) => (each === job ? done : each));
      setHave(pkg.name, "you");
      draw(true);
      window.setTimeout(() => {
        running = running.filter((each) => each !== done);
        draw(true);
      }, waitOf("toast"));
    }, waitOf("undo"));
  };

  /** ↵ on a row, or an Action run from the panel. */
  const run = (hit: Hit | undefined, action: string) => {
    if (!hit || hit.kind !== "package") return;
    if (action === "Install" && !dimmed(hit.pkg, { unfreeOff })) install(hit.pkg);
    if (action === "Remove") confirming = true;
  };

  const take = (index: number) => {
    current = index;
    if (at === "root") {
      const { fallbackAt, installAt } = rootResults(rootQuery);
      if (index !== fallbackAt && index !== installAt) return;
      typed = index === fallbackAt ? rootQuery : "";
      viewField = makeView(typed);
      at = "view";
      current = 0;
      draw(true);
      return;
    }
    const hit = hitsNow()[index];
    const first = hit ? actionsOf(hit)[0] : undefined;
    if (first?.keys === "↵") run(hit, first.title);
    draw(true);
  };

  const draw = (focus: boolean) => {
    const shown =
      at === "view"
        ? view({ typed, current, unfreeOff, packages, jobs: running, confirming, filter: viewField, onTake: take, ...(actionsAt !== null ? { actionsAt } : {}) })
        : rootSearch(rootQuery, { current, search: rootField, onTake: take });
    shown.querySelector(".m-head .k-icon-button, .m-head .k-button")?.addEventListener("click", () => {
      at = "root";
      current = 0;
      draw(true);
    });
    room.replaceChildren(shown);
    lastDrawn = shown;
    // The Action panel holds the keyboard while it is open: the filter rests.
    const holder = actionsAt !== null ? shown.querySelector<HTMLElement>(".m-actions .k-menu") : null;
    if (holder) holder.focus();
    else if (focus) (at === "view" ? viewField : rootField).focus();
  };

  // Caught on the way down, before the menu hands the keys to its list.
  room.addEventListener(
    "keydown",
    (event) => {
      const stop = () => {
        event.preventDefault();
        event.stopPropagation();
      };
      current = indexNow();
      if (at === "root") {
        if (event.key === "Escape" && rootQuery) {
          stop();
          rootQuery = "";
          rootField = makeRoot("");
          draw(true);
        }
        return;
      }
      const hit = hitsNow()[current];
      const ctrlK = event.ctrlKey && event.key.toLowerCase() === "k";
      if (actionsAt !== null && hit) {
        const actions = actionsOf(hit);
        stop();
        if (event.key === "ArrowDown" || event.key === "ArrowUp") actionsAt = Math.max(0, Math.min(actions.length - 1, actionsAt + (event.key === "ArrowDown" ? 1 : -1)));
        else if (event.key === "Enter") {
          const action = actions[actionsAt]?.title ?? "";
          actionsAt = null;
          run(hit, action);
        } else if (event.key === "Escape" || ctrlK) actionsAt = null;
        draw(true);
        return;
      }
      if (ctrlK) {
        stop();
        if (hit && !(hit.kind === "package" && dimmed(hit.pkg, { unfreeOff }))) actionsAt = 0;
        draw(true);
        return;
      }
      if (confirming) {
        confirming = false;
        if (event.key === "Enter" && hit?.kind === "package") {
          stop();
          setHave(hit.pkg.name, undefined);
          draw(true);
          return;
        }
        if (event.key === "Escape") {
          stop();
          draw(true);
          return;
        }
        // Any other key drops the question, then does its own.
        requestAnimationFrame(() => {
          current = indexNow();
          draw(true);
        });
        return;
      }
      if (event.key === "Escape") {
        stop();
        if (typed) {
          typed = "";
          viewField = makeView("");
        } else at = "root";
        current = 0;
        draw(true);
      }
    },
    { capture: true },
  );
  draw(false);
  return room;
}

// ---------------------------------------------------------------- the samples --

const OPENED = "protoc";

/** The narrow panel with a few rows: the state matrix's size. */
const few = { screen: "narrow" as const, rows: 4 };

const NAME: Words = { short: "buf", long: "python313Packages.grpcio-tools-protoc-plugins-and-generators" };

export default page<Shown>({
  level: "shell",
  slug: "menu-packages",
  title: "Install a package",
  lede: "A Command menu View over your nixpkgs: find a package by name, description or apt name, and install it.",
  code: { unbuilt: "Not built yet" },
  from: nonEmpty(["list-detail", "field", "list", "chip", "empty-state", "description-list", "menu", "keycap", "progress-bar"]),
  stage: {
    live: () => live(false),
    switches: { each: [{ label: "Unfree packages", choices: ["On", "Off"] }], live: (picked) => live(picked[0] === 1) },
    hint: "type; ↑ ↓; ↵ installs; Ctrl+K; Esc clears, then Back",
    daylight: true,
  },
  variants: [
    { name: "Search: the fallback", for: "nothing else matches protoc: the fallback row alone", sample: () => rootSearch(OPENED) },
    { name: "Search: the Item", for: "install: the Item, the fallback under it", sample: () => rootSearch("install") },
    { name: "Opened with protoc", for: "the fallback's words in the filter", sample: () => view({ typed: OPENED }) },
    { name: "Empty filter", for: "the Item opened it: Search every package", sample: () => view() },
    { name: "No match", for: "No package called …", sample: () => view({ typed: "protobuff" }) },
    { name: "An apt name", for: "its package tops the list, apt's name first", sample: () => view({ typed: "protobuf-compiler" }) },
    { name: "A Suite's name", for: "the Suite's row, answer Suite", sample: () => view({ typed: "python3-pip" }) },
  ],
  sizes: [
    { name: "Full HD", for: "the pane beside the rows", sample: () => view({ typed: OPENED }) },
    { name: "1280 × 800", for: "no pane; the footer has the row's keys", sample: () => view({ typed: OPENED, screen: "narrow" }) },
  ],
  groups: [
    {
      title: "The row's end",
      rows: nonEmpty([
        { name: "Installed", for: "kubaos.d lists it", sample: () => view({ typed: "postgres" }) },
        { name: "KubaOS", for: "the release ships it", sample: () => view({ typed: "ripgrep" }) },
        { name: "Unfree", for: "the unfree tag; Installed beside it", sample: () => view({ typed: "chat" }) },
        { name: "Unfree off", for: "dimmed, why in the subtitle", sample: () => view({ typed: "chat", unfreeOff: true }) },
      ]),
    },
    {
      title: "The pane",
      rows: nonEmpty([
        { name: "Not installed", for: "name and version, facts, Install", sample: () => view({ typed: "protobuf-compiler" }) },
        { name: "Installed", for: "Remove first", sample: () => view({ typed: "postgres" }) },
        { name: "KubaOS", for: "nothing to install; no ↵", sample: () => view({ typed: "ripgrep" }) },
        { name: "Suite", for: "the Suite's Item", sample: () => view({ typed: "golang" }) },
      ]),
    },
    {
      title: "Action panel",
      rows: nonEmpty([
        { name: "To install", for: "Install, Try, Open homepage, Copy name", sample: () => view({ typed: OPENED, actionsAt: 0 }) },
        { name: "Installed", for: "Remove first", sample: () => view({ typed: "postgres", actionsAt: 0 }) },
        { name: "KubaOS", for: "no Install", sample: () => view({ typed: "ripgrep", actionsAt: 0 }) },
      ]),
    },
    {
      title: "Install and remove",
      rows: nonEmpty([
        { name: "Job running", for: "the switch under the field", sample: () => view({ typed: OPENED, current: rowOf(OPENED, "protobuf"), jobs: [{ title: "Installing protobuf", state: "running", progress: -1, message: "Switching" }] }) },
        {
          name: "Job done",
          for: "the row reads Installed",
          sample: () => view({ typed: OPENED, current: rowOf(OPENED, "protobuf"), packages: having("protobuf", "you"), jobs: [{ title: "Installing protobuf", state: "succeeded", progress: -1, message: "Done" }] }),
        },
        { name: "Remove asks", for: "↵ again, in the red confirm line", sample: () => view({ typed: "chat", current: rowOf("chat", "discord"), confirming: true }) },
      ]),
    },
  ],
  states: {
    shown: ["rest", "selected", "disabled", "loading", "empty"],
    absent: {
      lit: "the filter holds the keyboard, as in every list View",
      pressed: "a row runs on press, as in the search",
      error: "a failed switch: asked, not in the sketch",
    },
    rows: [
      {
        name: "The View",
        cell: (state) => {
          if (state === "selected") return view({ ...few, typed: OPENED, current: 1 });
          if (state === "disabled") return view({ ...few, typed: "chat", unfreeOff: true });
          if (state === "loading") return view({ ...few, typed: OPENED, jobs: [{ title: "Installing protobuf", state: "running", progress: -1, message: "Switching" }] });
          if (state === "empty") return view({ ...few, typed: "protobuff" });
          return view({ ...few, typed: OPENED });
        },
      },
    ],
    looks: {
      rest: "the first row selected; the filter's tube lit",
      selected: "`secondary_container` behind the row",
      disabled: "unfree off: dimmed, why in the subtitle",
      loading: "the switch spins under the field",
      empty: "its own EmptyState: No package called …",
    },
  },
  focus: doesntApply("as every list View: Command menu Views."),
  content: {
    text: [{ name: "A package's name", words: NAME, sample: (words: string) => view({ typed: "protoc", packages: [{ ...PACKAGES[1]!, name: words }, ...PACKAGES] }) }],
    missingPicture: doesntApply("every row has the package symbol on its tile."),
    counts: [
      { name: "None", for: "No package called …", sample: () => view({ typed: "protobuff" }) },
      { name: "One", for: "the pane on it", sample: () => view({ typed: "grpc" }) },
      { name: "Many", for: "the list scrolls", sample: () => view({ typed: "o" }) },
    ],
  },
  motion: {
    arrives: doesntApply("pushed as every View is: Command menu Views."),
    leaves: doesntApply("popped as every View is: Command menu Views."),
    between: doesntApply("the selection, pane, panel and jobs move as in the menu."),
  },
  keyboard: {
    keys: [
      { keys: ["↑", "↓"], does: "select a row" },
      { keys: ["Enter"], does: "the first Action: Install, or Remove after asking" },
      { keys: ["Ctrl+K"], does: "the Action panel" },
      { keys: ["Esc"], does: "clears the filter, else Back to the search" },
    ],
    order: "No Tab stops: the filter keeps the keyboard, as in every list View.",
    lands: "In the filter, on the first row; Back lands in the search.",
  },
  measures: {
    samples: nonEmpty([{ name: "The View", for: "rows, pane, facts, footer", sample: () => view({ typed: OPENED }) }]),
    measures: [
      { part: "Pane: state to facts", token: "space-s16" },
      { part: "Pane: facts to Actions", token: "space-s24" },
      { part: "Between facts", token: "space-s8" },
    ],
    reflow: doesntApply("the panel's own, as the Command menu's."),
  },
});
