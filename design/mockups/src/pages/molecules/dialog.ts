// The Dialog and Scrim page: `docs/design/components/dialog.md`. A question over a dimmed screen,
// raised to the ladder's step 3, headed by who asks, its tile and name; a Danger one for a step
// that destroys something, and a prompt for what only you can type; a Warning or an Error lit by a
// tube along its edge. Another program's dialog takes markup or its own lines, can make Cancel the default and can answer itself on a timed bar. Never shorter than 5:2
// of its width, nor taller than 4:5 of it or its room less 48 above and below, past which its
// middle scrolls. The keyboard goes into it, goes round it, and goes back as it closes.

import steam from "../../assets/apps/steam.svg?url";
import { button } from "../../lib/button.ts";
import type { Words } from "../../lib/content.ts";
import { centreIn, type DialogOptions, dialog, dialogOver, scrim, TUBE_STRIKE, type TubeLight } from "../../lib/dialog.ts";
import { list } from "../../lib/list.ts";
import { still as window } from "../templates/window.ts";
import { field, labelled } from "../../lib/field.ts";
import { FILES, KOBO, KUBAOS, POLKIT } from "../callers.ts";
import { flow, page as pageOf, row } from "../../lib/layout.ts";
import { type Curve, doesntApply, type Easing, type Move, nonEmpty, page, type Track } from "../../site/page.ts";

const TITLE: Words = { short: "Restart now?", long: "Restart now to finish installing the updates you downloaded?" };
const BODY: Words = {
  short: "Everything open closes. I'll be back in a few seconds.",
  long: "Everything open closes, and anything you haven't saved is lost. The updates install while the screen is dark, and I'll be back in about a minute.",
};

const QUESTION: DialogOptions = {
  caller: KUBAOS,
  title: "Restart now?",
  body: "Everything open closes. I'll be back in a few seconds.",
  antagonists: [{ label: "Cancel" }],
  protagonists: [
    { label: "Restart", icon: "restart_alt" },
    { label: "Shut down", kind: "Tonal", icon: "power_settings_new" },
  ],
};

/** An action whose name, as long as a translation can make it, leaves its buttons no room for one
 *  line: they stack, Restart on top and Cancel at the foot. */
const STACKED: DialogOptions = {
  ...QUESTION,
  body: BODY.long,
  protagonists: [{ label: "Restart and install the updates", icon: "restart_alt" }, QUESTION.protagonists[1]!],
};

/** One line and three buttons: shorter than its least height, which it keeps. */
const SHORT: DialogOptions = { ...QUESTION, body: "Everything open closes." };

/** The photos a long Danger dialog lists. */
const PHOTOS = Array.from({ length: 40 }, (_, index) => `holiday-${String(index + 1).padStart(2, "0")}.jpg`);

/** Forty files to delete: more than a short window shows, so its middle scrolls. */
const LONG: DialogOptions = {
  tone: "Danger",
  caller: FILES,
  title: "Delete 40 files?",
  body: "These go for good, not to the bin:",
  lists: PHOTOS,
  antagonists: [{ label: "Cancel" }],
  protagonists: [{ label: "Delete 40 files", kind: "Danger", icon: "warning" }],
};

/** Another program's news: OK alone. */
const NEWS: DialogOptions = { caller: { name: "backup.sh" }, title: "Backup", body: "Backup finished: 12,480 files, 38.2 GB, in 4 min 12 s.", protagonists: [{ label: "OK" }] };
const WARNING: DialogOptions = { kind: "Warning", caller: { name: "Lutris" }, title: "Lutris", body: "Wine 9.0 is not installed. The game may not start.", protagonists: [{ label: "OK" }] };
const ERROR: DialogOptions = {
  kind: "Error",
  caller: { name: "Steam", picture: steam },
  title: "Steam - Fatal Error",
  body: "Steam requires the 32-bit graphics driver, which is missing or broken.",
  protagonists: [{ label: "OK" }],
};

/** Another program's question: the app's tile and name over its title. */
const CALLED: DialogOptions = {
  title: "Restart",
  body: "Updates are installed. Restart now?",
  caller: { name: "update.sh" },
  antagonists: [{ label: "Cancel" }],
  protagonists: [{ label: "Restart" }],
};

const DANGER: DialogOptions = {
  tone: "Danger",
  caller: KOBO,
  title: "Last chance",
  body: "Everything on Samsung SSD 990 PRO (nvme0n1, 2 TB) gets erased. There's no undo.",
  antagonists: [{ label: "Cancel" }],
  protagonists: [{ label: "Erase and install", kind: "Danger", icon: "warning" }],
};

/** The password prompt: the field it asks for, wrong once when `wrong`. */
function prompt(wrong = false, waiting = false): DialogOptions {
  const password = field({ icon: "key", secret: true, ...(wrong ? { value: "hunter", state: "Invalid" as const } : {}) });
  return {
    caller: POLKIT,
    title: "Authentication required",
    body: "Installing btop needs your password.",
    asks: labelled("Password for Kuba", password, wrong ? { note: "That didn't work. Fat fingers? Try again.", invalid: true } : {}),
    antagonists: [{ label: "Cancel" }],
    protagonists: [{ label: "Authenticate", ...(waiting ? { disabled: true } : {}) }],
  };
}

/** Kōbō's power menu once Power off is picked: a spinner and its words where the buttons were. */
const BUSY: DialogOptions = {
  caller: KOBO,
  title: "Power off or restart?",
  body: "Nothing has been written to any disk yet.",
  antagonists: [{ label: "Cancel" }],
  protagonists: [
    { label: "Power off", icon: "power_settings_new" },
    { label: "Restart", kind: "Tonal", icon: "restart_alt" },
  ],
  busy: "Powering off…",
};

/** `options`' dialog over its scrim in a window's room, drawn still, the keyboard on where it lands. */
function still(options: DialogOptions): HTMLElement {
  const room = document.createElement("span");
  room.className = "k-dialog-room";
  room.append(scrim(), dialog({ ...options, landed: true }).element);
  return room;
}

/** `options`' dialog drawn still in a room an app's least height tall (`size.app_min_height`),
 *  which caps it: its middle scrolls, `down` of the way. */
function capped(options: DialogOptions, down = 0): HTMLElement {
  const room = still(options);
  room.dataset.tall = "";
  room.style.setProperty("--tall", "var(--size-app_min_height)");
  const scroller = room.querySelector<HTMLElement>(".k-dialog-scroll")!;
  requestAnimationFrame(() => {
    scroller.scrollTop = Math.round((scroller.scrollHeight - scroller.clientHeight) * down);
  });
  return room;
}

/** Forty lines at the top, half way and the end, side by side where the stage holds them, else under one another. */
function fortyLines(): HTMLElement {
  const three = flow("s16", capped(LONG), capped(LONG, 0.5), capped(LONG, 1));
  // As wide as its stage, so the three wrap rather than scroll it.
  three.style.width = "100%";
  return three;
}

/**
 * A window with four things to ask about, each opening its dialog over the scrim. It opens on the
 * first's, so the stage shows a dialog at once; the keyboard goes in only when the reader opens one.
 */
function live(): HTMLElement {
  const room = document.createElement("span");
  room.className = "k-dialog-room";
  room.dataset.live = "";
  room.style.setProperty("--room", "100%");
  // The room fills its pane but is never narrower than the dialog with the scrim beside it, as
  // a drawn-still room is, so the stage stands its panes one under the other before it clips one.
  room.style.minWidth = "calc(var(--size-dialog) + 2 * var(--space-s32))";
  room.style.setProperty("--tall", "calc(var(--size-column) * 3 / 4)");
  const openers: [string, () => DialogOptions][] = [
    ["Restart…", () => QUESTION],
    ["Erase the disk…", () => DANGER],
    ["Install btop…", () => prompt()],
    ["Delete the photos…", () => LONG],
  ];
  const buttons = openers.map(([label, options], index) => {
    const opener = button({ label, kind: index === 0 ? "Tonal" : "Text", size: "Sm" });
    opener.addEventListener("click", () => open(opener, options()));
    return opener;
  });
  const behind = row("s8", "centre", ...buttons);
  behind.classList.add("k-dialog-behind");
  room.append(behind);
  const first = ask(buttons[0]!, QUESTION);
  for (const each of [first.element, first.element.previousElementSibling as HTMLElement]) each.dataset.atRest = "";

  function open(opener: HTMLElement, options: DialogOptions): void {
    const asked = ask(opener, options);
    centreIn(room, asked.element);
    asked.land();
  }

  /** `options`' dialog over the scrim, what it covers out of the keyboard's reach until it is answered. */
  function ask(opener: HTMLElement, options: DialogOptions): ReturnType<typeof dialog> {
    const dim = scrim();
    const asked = dialog(options);
    room.append(dim, asked.element);
    behind.inert = true;
    // The room has no size until it is on the page, and its size follows the stage's.
    const centring = new ResizeObserver(() => centreIn(room, asked.element));
    centring.observe(room);
    asked.onAnswer = () => {
      centring.disconnect();
      behind.inert = false;
      for (const each of [dim, asked.element]) {
        each.dataset.leaving = "";
        each.addEventListener("transitionend", (event) => {
          if (event.propertyName === "opacity") each.remove();
        });
      }
      opener.focus({ focusVisible: true, preventScroll: true } as FocusOptions);
    };
    return asked;
  }

  return room;
}

/**
 * A lit kind's tube striking on once its dialog has landed, on `on`, each light through `curve`:
 * `neon.strike`, or `standard` with the flicker off (`TUBE_STRIKE`, `lib/dialog.ts`).
 */
export function tubeStrike<C extends Curve>(on: string, curve: C): Track<C>[] {
  const parts: Record<TubeLight, string> = { "--tube-core": "the tube's core", "--tube-glow": "its glow", "--tube-wash": "its wash" };
  return TUBE_STRIKE.lights.map((light) => ({
    part: parts[light],
    on,
    target: ".k-dialog-neon",
    property: light,
    from: 0,
    to: 1,
    duration: TUBE_STRIKE.over,
    cue: TUBE_STRIKE.after,
    curve,
  }));
}

const SCRIM = "the scrim";
const WARNING_ON = "a warning";

function onWarning(tracks: readonly Track[]): Track<Easing>[] {
  return tracks.map((each) => ({ ...each, on: WARNING_ON }) as Track<Easing>);
}
const DIALOG = "the dialog";

const ARRIVES: Move = {
  name: "Opening",
  what: "The scrim and dialog fade in over `long` on `emphasized_decel`, the dialog rising `space.s16`; reduced, a fade capped at `short`.",
  tracks: [
    { part: SCRIM, on: "a question", target: ".k-scrim", property: "opacity", from: 0, to: 1, duration: "long", curve: "emphasized_decel" },
    { part: `${DIALOG}'s fade`, on: "a question", target: ".k-dialog", property: "opacity", from: 0, to: 1, duration: "long", curve: "emphasized_decel" },
    { part: `${DIALOG}'s rise`, on: "a question", target: ".k-dialog", property: "--dialog-rise", from: 1, to: 0, duration: "long", curve: "emphasized_decel" },
  ],
  reduced: [
    { part: SCRIM, on: "a question", target: ".k-scrim", property: "opacity", from: 0, to: 1, duration: "short", curve: "emphasized_decel" },
    { part: `${DIALOG}'s fade`, on: "a question", target: ".k-dialog", property: "opacity", from: 0, to: 1, duration: "short", curve: "emphasized_decel" },
  ],
  back: "cuts",
  sample: () => still(QUESTION),
};

/** A warning arriving as any dialog does, its tube striking on once it has landed. */
const STRIKES: Move = {
  name: "A warning's tube",
  what: "It lands, then the tube strikes on over `medium` as the neon sign does; reduced, it is lit already.",
  tracks: nonEmpty([...onWarning(ARRIVES.tracks), ...tubeStrike(WARNING_ON, "neon.strike")]),
  reduced: nonEmpty(onWarning(ARRIVES.reduced as readonly Track<Easing>[])),
  unflickered: nonEmpty([...onWarning(ARRIVES.tracks), ...tubeStrike(WARNING_ON, "standard")]),
  back: "cuts",
  sample: () => still(WARNING),
};

const LEAVES: Move = {
  name: "Closing",
  what: "Both fade out over `medium` on `emphasized_accel`; the keyboard goes back to what opened it.",
  tracks: [
    { part: SCRIM, on: "a question", target: ".k-scrim", property: "opacity", from: 1, to: 0, duration: "medium", curve: "emphasized_accel" },
    { part: DIALOG, on: "a question", target: ".k-dialog", property: "opacity", from: 1, to: 0, duration: "medium", curve: "emphasized_accel" },
  ],
  reduced: [
    { part: SCRIM, on: "a question", target: ".k-scrim", property: "opacity", from: 1, to: 0, duration: "short", curve: "emphasized_accel" },
    { part: DIALOG, on: "a question", target: ".k-dialog", property: "opacity", from: 1, to: 0, duration: "short", curve: "emphasized_accel" },
  ],
  back: "cuts",
  sample: () => still(QUESTION),
};

/** An app's window at its least, its rows behind the question it asks over itself. */
function overWindow(): HTMLElement {
  const frame = window(
    pageOf(
      list([
        { title: "Samsung SSD 990 PRO", subtitle: "nvme0n1, 2 TB, Windows 11", opens: true },
        { title: "Install beside Windows", subtitle: "KubaOS takes the free space and leaves the rest", toggle: false },
      ]),
    ),
  );
  dialogOver(frame, DANGER, () => {}, true);
  return frame;
}

export default page({
  level: "molecules",
  slug: "dialog",
  title: "Dialog and Scrim",
  lede: "A question over a dimmed screen, raised to step 3, with the keyboard kept inside until it is answered.",
  code: { rust: "dialog::dialog, dialog::prompt, dialog::scrim", qml: "Dialog, Scrim" },
  stage: {
    live,
    hint: "answer it, then press a button; Tab goes round, Esc closes",
    daylight: true,
    unscaled: true,
  },
  variants: [
    { name: "A question", for: "before something that can't wait to be undone", sample: () => still(QUESTION) },
    { name: "Short", for: "keeps its least height, `aspect.dialog`", sample: () => still(SHORT) },
    { name: "Long", for: "its middle scrolls; title and buttons stay", sample: () => capped(LONG, 0.5) },
    { name: "Danger", for: "before destroying: `error` edge, the keyboard on Cancel", sample: () => still(DANGER) },
    { name: "Over an app's window", for: "the scrim to the window's corners, the rest out of reach", sample: overWindow },
    { name: "A prompt", for: "what only you can type", sample: () => still(prompt()) },
    { name: "A prompt, answered wrong", for: "the field Invalid; the dialog and keyboard stay", sample: () => still(prompt(true)) },
    { name: "Waiting", for: "the action disabled until it can be taken", sample: () => still(prompt(false, true)) },
    { name: "Busy", for: "answered, at work: no key, no press", sample: () => still(BUSY) },
    { name: "Info", for: "news or a question: no tube", sample: () => still(NEWS) },
    { name: "Warning", for: "the tube lit `warning`; tone stays Normal", sample: () => still(WARNING) },
    { name: "Error", for: "the tube lit `error`; not Danger, OK stays Filled", sample: () => still(ERROR) },
    { name: "Another program's", for: "the app's tile and name over its title", sample: () => still(CALLED) },
    { name: "Cancel the default", for: "the keyboard lands on Cancel; Enter backs out", sample: () => still({ ...CALLED, defaultCancel: true }) },
    { name: "Answers itself", for: "a timed bar and its caption under the body", sample: () => still({ ...CALLED, timeout: { left: 18, of: 30 } }) },
    {
      name: "Markup",
      for: "`<b>`, `<i>`, `<a>` and the entities",
      sample: () => still({ ...NEWS, markup: true, body: 'Installed <b>14 updates</b>, <i>one needs a restart</i>. Notes at <a href="https://kubaos.dev/notes">kubaos.dev/notes</a> &amp; in the log.' }),
    },
    { name: "Its own lines", for: "`noWrap`: the caller's lines, in `mono`", sample: () => still({ ...NEWS, noWrap: true, body: "nvme0n1   2.0 TB   41% used\nsda       4.0 TB   87% used" }) },
  ],
  sizes: doesntApply("one width, `size.dialog`; as tall as it holds, within `aspect.dialog` and its room."),
  states: {
    shown: ["rest"],
    absent: {
      lit: "not a control: its buttons and field light",
      pressed: "a press on it or the scrim does nothing",
      disabled: "open or not there",
      selected: "holds no choice",
      loading: "busy, a variant: a spinner for its buttons",
      empty: "always asks something",
      error: "a wrong answer is its field's Invalid state",
    },
    rows: [
      { name: "A question", cell: () => still(QUESTION) },
      { name: "Danger", cell: () => still(DANGER) },
      { name: "A prompt", cell: () => still(prompt()) },
      { name: "Long", cell: () => capped(LONG, 0.5) },
    ],
    looks: {
      rest: "`surface_container_highest` at night, `…_high` by day, over `opacity.scrim`",
    },
  },
  focus: doesntApply("no line of its own: its buttons and field light as their pages say."),
  content: {
    text: [
      { name: "The title", words: TITLE, sample: (words: string) => still({ ...QUESTION, title: words }) },
      { name: "The body", words: BODY, sample: (words: string) => still({ ...QUESTION, body: words }) },
    ],
    missingPicture: doesntApply("its tile is an IconTile: an unread picture leaves its symbol or initial."),
    counts: [
      { name: "One action", for: "Cancel and the action", sample: () => still(prompt()) },
      { name: "Two protagonists", for: "another way forward, before the Enter one", sample: () => still(QUESTION) },
      { name: "Stacked buttons", for: "names too long: Enter's on top, Cancel at the foot", sample: () => still(STACKED) },
      { name: "Forty lines", for: "its middle at the top, half way, the end", sample: fortyLines },
    ],
  },
  motion: {
    arrives: [ARRIVES, STRIKES],
    leaves: [LEAVES],
    between: doesntApply("it doesn't change while open; its buttons and field move on their own."),
  },
  keyboard: {
    keys: [
      { keys: ["Tab", "Shift+Tab"], does: "round its field and buttons, never out" },
      { keys: ["Up", "Down"], does: "from a button, scroll a tall middle a line" },
      { keys: ["Page Up", "Page Down"], does: "from a button, scroll it a page" },
      { keys: ["Home", "End"], does: "from a button, scroll it to its start or end" },
      { keys: ["Enter"], does: "presses the button; in the field, its action" },
      { keys: ["Space"], does: "presses the button; in the field, a space" },
      { keys: ["Esc"], does: "does what Cancel does" },
      { keys: ["Any key"], does: "while busy, nothing" },
    ],
    order: "What it asks, the antagonists, then the protagonists, round; disabled ones and what is behind skipped.",
    lands: "Opening: what it asks, else Cancel on Danger or when Cancel is the default, else the lead protagonist. Closing: back on what opened it.",
  },
  measures: {
    samples: nonEmpty([
      { name: "A prompt", for: "width, padding, title, and the gaps down to the buttons", sample: () => still(prompt()) },
      { name: "A question", for: "Cancel at the start, two protagonists at the end", sample: () => still(QUESTION) },
      { name: "Short", for: "its least height", sample: () => still(SHORT) },
      { name: "An app's, answering itself", for: "the app's tile, the timed bar and its caption", sample: () => still({ ...CALLED, timeout: { left: 18, of: 30 } }) },
      { name: "Long", for: "its most height, the fades at the middle's edges", sample: () => capped(LONG, 0.5) },
    ]),
    measures: [
      { part: "Width", token: "size-dialog" },
      { part: "Least height", token: "aspect-dialog" },
      { part: "Most height", token: "aspect-dialog_tallest" },
      { part: "Clear of its room", token: "space-s48" },
      { part: "Inset, top and sides", token: "space-s32" },
      { part: "Content to the buttons", token: "space-s24" },
      { part: "Under the buttons: 32 less 16", token: "space-s16" },
      { part: "Button bar's box to sides", token: "space-s16" },
      { part: "Every button's side padding", token: "space-s16" },
      { part: "Who asks, its tile", token: "size-control_md" },
      { part: "Its head to the body", token: "space-s16" },
      { part: "A lit kind's tube", token: "focus-tube" },
      { part: "Body to the timed bar", token: "space-s16" },
      { part: "Tile to the name", token: "space-s12" },
      { part: "Above what it asks", token: "space-s16" },
      { part: "Between buttons", token: "space-s8" },
      { part: "Name line", token: "type-heading-line" },
      { part: "Title line", token: "type-body-line" },
      { part: "Button", token: "size-control_md" },
      { part: "Corner", token: "radius-content" },
      { part: "Rim", token: "stroke-hairline_device_px" },
      { part: "The middle's fades", token: "space-s16" },
      { part: "Shadow drop", token: "elevation-3-ambient-y" },
      { part: "Shadow blur", token: "elevation-3-ambient-blur" },
      { part: "Rise as it opens", token: "space-s16" },
    ],
    reflow: doesntApply("one width in the middle of the scrim; an app's least window holds it with room."),
  },
});
