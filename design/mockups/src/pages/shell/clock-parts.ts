// The clock popup, a DRAFT, from the library's parts with the shots' stand-ins: Tuesday 27 October
// 2026, 21:47 in Warsaw, home, and the cities of `weather-data.ts`. One panel, as tall as what it
// holds, in two views:
//
// - The clock view: the time large and the date under it beside home's weather card; the other
//   cities' cards; the month, and beside it the picked day.
// - The weather view: Back and the city's name, its banner, its warning, twelve hours, six tiles,
//   the week, and where the forecast comes from, and its warnings where MeteoAlarm's are read.
//
// A press on a weather card turns the panel to that city's weather: the views change as a side
// panel's content changes view (the clock view slides and fades out to the left, the weather view
// slides and fades in from the right) while the card's live sky grows into the banner's place;
// Back mirrors it, the sky shrinking into the card it came from. Reduced motion swaps the views.
// The clock's pages build their samples from these. This file is no page.
//
// The clock's settings live in the Settings app's Date & time section
// (`apps/settings/sections/date-time.ts`); the popup holds none.

import "./clock.css";
import { banner } from "../../lib/banner.ts";
import { button } from "../../lib/button.ts";
import { calendar, type Day } from "../../lib/calendar.ts";
import { card } from "../../lib/card.ts";
import { descriptionList } from "../../lib/description.ts";
import { icon } from "../../lib/icon.ts";
import { container, equalShares, fill, filling, gap, grid, row, stack } from "../../lib/layout.ts";
import { hang, sheet, swapViews } from "../../lib/sheet.ts";
import { dayStrip } from "../../lib/day-strip.ts";
import { focusRing } from "../../lib/focus.ts";
import { advance, clamped, text, wrapped } from "../../lib/text.ts";
import { floatingTooltip, tooltip } from "../../lib/tooltip.ts";
import { cubic, durationMs } from "../../lib/tokens.ts";
import { type CardSky, carry, cityCard, cityRow, type HomeState, homeWeatherCard, MOST_CITIES, type WeatherCard, weatherBanner, type WeatherBannerOptions } from "../../lib/weather-card.ts";
import { settings } from "../../site/settings.ts";
import { setClockOpen } from "../../lib/clock-pill.ts";
import { barScreen, EVERYDAY } from "./bar-parts.ts";
import { TALL } from "./control-center-parts.ts";
import { type City, CITIES, CONDITIONS, clockOf, dayName, dayRange, degrees, HOME, hourOf, hoursOf, offsetOf, readingsOf, symbolOf, tilesOf, UNREACHABLE, UPDATED, type Warning } from "./weather-data.ts";

export { TALL };

/** Today, at the shots' moment. */
const TODAY: Day = { year: 2026, month: 10, day: 27 };

/** Poland's holidays round the shots' day: home's country's, as `kubaos-clock` reads them. */
const HOLIDAYS: Readonly<Record<string, string>> = {
  "2026-11-01": "All Saints' Day",
  "2026-11-11": "Independence Day",
  "2026-12-25": "Christmas Day",
  "2026-12-26": "Second Day of Christmas",
};

/** Whose weather: home's, or a city's by its index in `CITIES`. */
export type Whose = "home" | number;

/** What home's card shows: a reading, offline a while, offline past a day, or no home city. */
export type HomeShown = "reading" | "aged" | "no connection" | "no city";

export interface ClockOptions {
  /** The view open: the clock's, or a city's weather. */
  readonly view?: "clock" | "weather";
  /** Whose weather the weather view shows. */
  readonly whose?: Whose;
  /** How many other cities, of `CITIES`: none to eight. */
  readonly cities?: number;
  /** The cities' order to take them in, by their index in `CITIES`, for a sample of long names. */
  readonly order?: readonly number[];
  readonly home?: HomeShown;
  /** The picked day in the month. */
  readonly picked?: Day;
  /** The weather view's day, from today. */
  readonly day?: number;
  /** Takes presses: the cards open the weather, Back goes back, the week and the month pick. */
  readonly live?: boolean;
  /** The warnings' credit's card shown, as the pointer on it shows it. */
  readonly tip?: boolean;
}

/** A duration token in milliseconds under the speed setting; none with reduced motion. */
function ms(name: string): number {
  return settings().reduced ? 0 : durationMs(name) / settings().speed;
}

const easing = (name: string) => `cubic-bezier(${cubic(`easing-${name}`).join(", ")})`;

const DATE = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
const DAY_TITLE = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long", timeZone: "UTC" });

const utc = (day: Day) => Date.UTC(day.year, day.month - 1, day.day);
const DAY_MS = 86_400_000;

/** The ISO week of `day`. */
function weekOf(day: Day): number {
  const at = new Date(utc(day));
  const thursday = utc(day) + (3 - ((at.getUTCDay() + 6) % 7)) * DAY_MS;
  const year = new Date(thursday).getUTCFullYear();
  return 1 + Math.floor((thursday - Date.UTC(year, 0, 1)) / (7 * DAY_MS));
}

/** `day`'s place in its year, from 1. */
const dayOfYear = (day: Day) => 1 + Math.round((utc(day) - Date.UTC(day.year, 0, 1)) / DAY_MS);

const holidayOf = (day: Day) => HOLIDAYS[`${day.year}-${String(day.month).padStart(2, "0")}-${String(day.day).padStart(2, "0")}`];

/** How many days `year` has. */
const daysIn = (year: number) => Math.round((Date.UTC(year + 1, 0, 1) - Date.UTC(year, 0, 1)) / DAY_MS);

const PLURAL = new Intl.PluralRules("en-GB");

/** The working days left in a month, a message by the count's plural form. */
const WORKING = { one: "{count} working day", other: "{count} working days" } as const;

/** Working days after `day` to its month's end: Monday to Friday, holidays left out. */
function workingDaysLeft(day: Day): number {
  const last = new Date(Date.UTC(day.year, day.month, 0)).getUTCDate();
  let count = 0;
  for (let d = day.day + 1; d <= last; d++) {
    const at = { ...day, day: d };
    const weekday = new Date(utc(at)).getUTCDay();
    if (weekday !== 0 && weekday !== 6 && !holidayOf(at)) count++;
  }
  return count;
}

/** The city `whose` names. */
const placeOf = (whose: Whose): City => (whose === "home" ? HOME : CITIES[whose]!);

/** A city's sky on a day from today: now's hour today, midday on another. */
function skyOf(place: City, day: number, seed: number): CardSky {
  return { hour: day === 0 ? hourOf(place) : 13, weather: place.week[day]!, readings: readingsOf(place, day), seed };
}

/** Home's card as `shown` says, or none with no home city. */
function homeState(shown: HomeShown, home: City): HomeState {
  if (shown === "no city") return { state: "no city" };
  if (shown === "no connection") return { state: "no connection", place: home.name };
  return {
    state: "reading",
    sky: skyOf(home, 0, 3),
    place: home.name,
    temperature: degrees(home.temperature),
    condition: CONDITIONS[home.weather],
    high: degrees(home.high),
    low: degrees(home.low),
    ...(shown === "aged" ? { age: "2 h ago" } : {}),
  };
}

/**
 * The picked day beside the month: its date, its week, its day of the year, the working days left,
 * its holiday, and home's forecast for it, which there is none of with no home city.
 */
function pickedDay(day: Day, homed: boolean): HTMLElement {
  const today = utc(day) === utc(TODAY);
  const title = text(today ? `Today, ${DAY_TITLE.format(utc(day))}` : DAY_TITLE.format(utc(day)), "body_strong");
  const holiday = holidayOf(day);
  // Labels of one short word, so none wraps in the list's label column at the popup's width; the
  // values carry the rest of the words.
  const left = workingDaysLeft(day);
  const facts = descriptionList([
    { label: "Week", value: String(weekOf(day)) },
    { label: "Day", value: `${dayOfYear(day)} of ${daysIn(day.year)}` },
    { label: "Left", value: WORKING[PLURAL.select(left) === "one" ? "one" : "other"].replace("{count}", String(left)) },
    ...(holiday ? [{ label: "Holiday", value: holiday }] : []),
  ]);
  const ahead = Math.round((utc(day) - utc(TODAY)) / DAY_MS);
  const parts: HTMLElement[] = [filling(title), filling(facts)];
  if (homed && ahead >= 0 && ahead < 7) {
    const weather = HOME.week[ahead]!;
    const [high, low] = dayRange(HOME, ahead);
    parts.push(row("s8", "centre", icon(symbolOf(weather), "var(--type-body-icon)", "var(--color-on_surface_variant)"), text(`${degrees(high)} / ${degrees(low)} · ${CONDITIONS[weather]}`, "body", "on_surface_variant")));
  }
  const box = stack("s12", "start", ...parts);
  box.classList.add("ck-picked");
  return box;
}

/** A view drawn, with the cards it holds, so it can let their skies go. */
interface View {
  readonly element: HTMLElement;
  readonly cards: WeatherCard[];
  /** The card each city's weather turns from and back into, by whose it is. */
  readonly cardOf: (whose: Whose) => WeatherCard | null;
  /** The view's rows, top to bottom. */
  readonly rows: HTMLElement[];
}

function clockView(options: ClockOptions, open: (whose: Whose, from: WeatherCard) => void): View {
  const cards: WeatherCard[] = [];
  const byWhose = new Map<Whose, WeatherCard>();
  const time = stack("s4", "start", text("21:47", "hero_number"), text(DATE.format(utc(TODAY)), "body_large", "on_surface_variant"));
  time.classList.add("ck-time");
  const shown = options.home ?? "reading";
  const home = homeWeatherCard({ home: homeState(shown, HOME), ...(options.live && shown !== "no city" ? { onPress: () => open("home", home) } : {}) });
  cards.push(home);
  if (shown !== "no city") byWhose.set("home", home);
  const top = document.createElement("div");
  top.className = "ck-top";
  top.append(time, home.element);
  const rows: HTMLElement[] = [top];
  const order = options.order ?? CITIES.map((_, i) => i);
  const count = Math.min(MOST_CITIES, options.cities ?? 4);
  if (count > 0) {
    const made = order.slice(0, count).map((index) => {
      const place = CITIES[index]!;
      const each = cityCard({
        sky: skyOf(place, 0, index * 5),
        name: place.name,
        time: clockOf(hourOf(place)),
        temperature: degrees(place.temperature),
        offset: offsetOf(place),
        ...(options.live ? { onPress: () => open(index, each) } : {}),
      });
      byWhose.set(index, each);
      cards.push(each);
      return each.element;
    });
    rows.push(cityRow(made));
  }
  let picked = options.picked ?? TODAY;
  let details = pickedDay(picked, shown !== "no city");
  const month = calendar({
    shown: { year: picked.year, month: picked.month },
    today: TODAY,
    picked,
    firstWeekday: 1,
    holidays: HOLIDAYS,
    weekNumbers: false,
    weekLine: true,
    onPick: (day) => {
      picked = day;
      const fresh = pickedDay(day, shown !== "no city");
      details.replaceWith(fresh);
      details = fresh;
    },
  });
  const lower = document.createElement("div");
  lower.className = "ck-lower";
  lower.append(month, details);
  rows.push(lower);
  const element = document.createElement("div");
  element.className = "ck-view";
  element.append(...rows);
  return { element, cards, cardOf: (whose) => byWhose.get(whose) ?? null, rows };
}

/** A city's twelve hours on a day: hour, symbol, temperature, chance of rain. */
function hoursRow(place: City, day: number): HTMLElement {
  const box = document.createElement("div");
  box.className = "ck-hours";
  for (const hour of hoursOf(place, day)) {
    const cell = stack("s4", "centre", text(hour.label, "small", "on_surface_variant"), icon(hour.symbol, "var(--type-body-icon)", "var(--color-on_surface)"), text(hour.temperature, "body_strong"), text(hour.rain, "small", "cold"));
    cell.classList.add("ck-hour");
    box.append(cell);
  }
  equalShares(box, 12, 0);
  return box;
}

/** The six tiles: wind, humidity, UV index, air quality, sunrise, sunset. */
function tilesRow(place: City, day: number): HTMLElement {
  return grid(3, "s8", tilesOf(place, day).map((tile) => card({ header: { glyph: tile.symbol, title: tile.value, subtitle: tile.name } })));
}

function bannerOf(place: City, day: number): WeatherBannerOptions {
  const [high, low] = dayRange(place, day);
  const r = readingsOf(place, day);
  return { sky: skyOf(place, day, 7), temperature: degrees(day === 0 ? place.temperature : high), condition: CONDITIONS[place.week[day]!], feels: degrees(r.feels), high: degrees(high), low: degrees(low) };
}

/** How many lines of the banner's width a warning's words are kept to. */
const WARNING_LINES = 3;

/**
 * A warning's banner: its words as its feed gives them, plain, cut to `WARNING_LINES` lines of the
 * room its words have (`cutToLines`), then its credit whole; cut again whenever that room changes.
 */
function warningBanner(warning: Warning): HTMLElement {
  const said = warning.words.replace(/\s+/g, " ").trim();
  const words = said === "" || /[.!?…]( ?[»›]|["'”“’‘»›«‹)\]])*$/.test(said) ? said : `${said}.`;
  const bodyOf = (room: number) => [cutToLines(words, (some) => linesOf(some, room) <= WARNING_LINES), warning.credit].filter((part) => part !== "").join(" ");
  const box = banner({ tone: "Warning", icon: "warning", title: warning.title, body: bodyOf(Infinity), plain: true });
  let body = box.querySelectorAll<HTMLElement>(".k-text")[1];
  const room = body?.parentElement;
  if (!body || !room) return box;
  let width = -1;
  new ResizeObserver(() => {
    if (!body || room.clientWidth === width || room.clientWidth === 0) return;
    width = room.clientWidth;
    const scale = Number.parseFloat(getComputedStyle(room).getPropertyValue("--scale")) || 1;
    const fresh = wrapped(bodyOf(width / scale), "body", "on_surface_variant");
    body.replaceWith(fresh);
    body = fresh;
  }).observe(room);
  return box;
}

/**
 * `words` cut to what `fits` takes: all of them, or up to the end of the last whole sentence that
 * fits, or, where the first sentence alone doesn't, up to the last whole word that fits with an
 * ellipsis after it, a comma, a colon, a full stop or an ellipsis left at the cut going with it; a
 * first word that doesn't fit alone is cut at its last character that does. `words.js`'s
 * `cutToLines`.
 */
function cutToLines(words: string, fits: (some: string) => boolean): string {
  if (words === "" || fits(words)) return words;
  const ends = sentenceEnds(words);
  const sentences = longestFitting(ends.length, (count) => fits(words.slice(0, ends[count - 1])));
  if (sentences > 0) return words.slice(0, ends[sentences - 1]);
  const all = words.split(" ");
  const cut = (count: number) => `${all.slice(0, count).join(" ").replace(/[.,;:…]+$/, "")}…`;
  const whole = longestFitting(all.length - 1, (count) => fits(cut(count)));
  if (whole > 0) return cut(whole);
  const letters = Array.from(all[0]!);
  const part = (count: number) => `${letters.slice(0, count).join("")}…`;
  return part(Math.max(1, longestFitting(letters.length - 1, (count) => fits(part(count)))));
}

/**
 * Where each sentence in `words` ends: after its stop and any quote or bracket closing on it
 * (French's guillemet after a space), with a space after them and neither a small letter nor a
 * figure after that; a capital or a letter of a script with no capitals starts one. A full stop
 * ends one only after a word of more than three letters and no figure that isn't a shortening, so
 * "ca. 10 cm", "St. Gallen" and "evtl. Gewitter" go on. `words.js`'s `sentenceEnds`.
 */
function sentenceEnds(words: string): number[] {
  const ends: number[] = [];
  for (let at = 0; at < words.length - 1; at++) {
    if (!/[.!?…]/.test(words[at]!)) continue;
    let end = at + 1;
    // French sets its closing guillemet off by a space; one with a word after it opens a quote.
    if (words[end] === " " && /[»›]/.test(words[end + 1] ?? "") && (words[end + 2] ?? " ") === " ") end += 2;
    while (CLOSING.test(words[end] ?? "")) end++;
    if (words[end] !== " ") continue;
    const next = words[end + 1] ?? "";
    if (/[0-9]/.test(next) || next !== next.toUpperCase()) continue;
    if (words[at] === "." && !endsSentence(words.slice(words.lastIndexOf(" ", at) + 1, at))) continue;
    ends.push(end);
  }
  return ends;
}

/** A quote or a bracket that closes on a sentence's stop: German and Danish close theirs with « and ‹. */
const CLOSING = /["'”“’‘»›«‹)\]]/;

/** Whether `word`, standing before a full stop, can end a sentence: more than three letters, no figure, and none of the longer shortenings a warning uses. `words.js`'s `endsSentence`. */
function endsSentence(word: string): boolean {
  const letters = word.replace(NOT_LETTERS, "");
  return !/[0-9]/.test(word) && letters.length > 3 && !SHORTENINGS.includes(letters.toLowerCase());
}

/** Shortenings of more than three letters that a full stop follows mid-sentence. */
const SHORTENINGS = ["approx", "bzgl", "evtl", "excl", "exkl", "incl", "inkl", "mind", "teilw", "vorr", "zzgl"];

/** What isn't a letter, for `endsSentence`: a figure, a space, a mark or a symbol, so every script's letters count. */
const NOT_LETTERS = /[\s0-9.,;:!?…()[\]{}"'«»„“”‘’‹›\/\\\-‐–—%°*+=<>&#@_|~^`$€£]/g;

/** The most of `count` things that `fits` takes, the fewest first: it takes every number up to some and none past it. */
function longestFitting(count: number, fits: (count: number) => boolean): number {
  let low = 0;
  let high = count;
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    if (fits(middle)) low = middle;
    else high = middle - 1;
  }
  return low;
}

/** How many lines `words` in `body` take across `room`, broken between words as a wrapped text breaks them, and a word wider than a line run on over as many as it takes. */
function linesOf(words: string, room: number): number {
  const width = (some: string) => advance("body", some);
  let lines = 0;
  let line = "";
  for (const word of words.split(" ")) {
    const longer = line === "" ? word : `${line} ${word}`;
    if (width(longer) <= room) {
      line = longer;
      continue;
    }
    if (line !== "") lines += 1;
    let rest = Array.from(word);
    while (rest.length > 1 && width(rest.join("")) > room) {
      const taken = Math.max(1, longestFitting(rest.length - 1, (count) => width(rest.slice(0, count).join("")) <= room));
      lines += 1;
      rest = rest.slice(taken);
    }
    line = rest.join("");
  }
  return line === "" ? lines : lines + 1;
}

function weatherView(options: ClockOptions, back: () => void): View & { readonly banner: WeatherCard } {
  const place = placeOf(options.whose ?? "home");
  let day = options.day ?? 0;
  const head = row("s12", "centre", button({ label: "Clock", kind: "Text", icon: "chevron_left", size: "Sm" }), text(place.name, "heading"));
  head.querySelector("button")?.addEventListener("click", () => options.live && back());
  const big = weatherBanner(bannerOf(place, day));
  const rows: HTMLElement[] = [head];
  if (typeof place.warning === "object" && "title" in place.warning) rows.push(warningBanner(place.warning));
  else if (typeof place.warning === "object") rows.push(filling(clamped(place.warning.noSource, "small", "on_surface_variant")));
  else if (place.warning === "unreachable") rows.push(filling(clamped(UNREACHABLE, "small", "on_surface_variant")));
  let hours = hoursRow(place, day);
  let tiles = tilesRow(place, day);
  const week = dayStrip({
    days: Array.from({ length: 7 }, (_, d) => {
      const [high, low] = dayRange(place, d);
      return { name: dayName(d), symbol: symbolOf(place.week[d]!), high: degrees(high), low: degrees(low) };
    }),
    picked: day,
    onPick: (index) => {
      day = index;
      big.show(bannerOf(place, day));
      const freshHours = hoursRow(place, day);
      hours.replaceWith(freshHours);
      hours = freshHours;
      const freshTiles = tilesRow(place, day);
      tiles.replaceWith(freshTiles);
      tiles = freshTiles;
    },
  });
  const updated = text(`Updated ${UPDATED}`, "small", "on_surface_variant");
  updated.classList.add("ck-updated");
  const credits = place.warningsFrom ? [credit(FORECAST_CREDIT), gap("s16"), warningsCredit(options.tip ?? false)] : [credit(FORECAST_CREDIT)];
  const foot = row(0, "centre", ...credits, fill(), updated);
  rows.push(hours, tiles, week, filling(foot));
  const element = document.createElement("div");
  element.className = "ck-view";
  element.append(head, big.element, ...rows.slice(1));
  return { element, cards: [big], cardOf: () => null, rows, banner: big };
}

/** A source the weather view credits: its words, what a screen reader says of it, and its site. */
interface Credit {
  readonly words: string;
  readonly label: string;
  readonly site: string;
}

/** Where the weather's data comes from, which its licence asks the line to link to. */
const FORECAST_CREDIT: Credit = {
  words: "Weather from Open-Meteo, air from CAMS",
  label: "Weather from Open-Meteo, air from CAMS: opens Open-Meteo's site",
  site: "https://open-meteo.com",
};

/** Where the warnings come from, which MeteoAlarm's terms ask every application to link. */
const WARNINGS_CREDIT: Credit = {
  words: "Warnings from MeteoAlarm",
  label: "Warnings from MeteoAlarm: opens MeteoAlarm's site",
  site: "https://meteoalarm.org",
};

/** The disclaimer MeteoAlarm's terms ask every redistributor to publish, word for word, in its two sentences. */
const DISCLAIMER = [
  "Time delays between this website and the www.meteoalarm.org website are possible.",
  "For the most up-to-date awareness information as published by the participating National Meteorological and Hydrological Services, please refer to www.meteoalarm.org.",
] as const;

/**
 * The warnings' credit, a line as the forecast's is, `space.s16` after it, with MeteoAlarm's
 * disclaimer on its card while the pointer or the keyboard is on it, its end on the line's end.
 * It keeps its width: the forecast's credit gives way first.
 */
function warningsCredit(shown: boolean): HTMLElement {
  return floatingTooltip(credit(WARNINGS_CREDIT), tooltip(DISCLAIMER[0], DISCLAIMER[1]), { side: "above", held: "end", shown });
}

/**
 * The weather view's credit to a source, which its licence asks for beside the data: at rest
 * the plain line it was, `small` in `on_surface_variant`, with no shape, symbol or underline.
 * Under the pointer its words go to `on_surface`; with the keyboard it takes the focus ring, and
 * Enter or Space opens the source's site, as a press does; the last credit is the view's last
 * stop. Where the forecast's and "Updated" don't both fit, it ends in an ellipsis and "Updated"
 * keeps its width.
 */
function credit(source: Credit): HTMLElement {
  const link = document.createElement("a");
  link.className = "ck-credit";
  link.href = source.site;
  link.target = "_blank";
  link.rel = "noopener";
  link.setAttribute("aria-label", source.label);
  const words = clamped(source.words, "small", "on_surface_variant");
  words.style.color = "var(--words)";
  // The control reaches past the words by a control's padding, out of the layout's way, so the
  // line stands where it was and the ring stands off its words.
  const reach = document.createElement("span");
  reach.className = "ck-credit-reach";
  link.append(words, reach);
  focusRing(reach, "control", "accent", false).dataset.pressable = "";
  // A link opens on Enter alone; the line is pressed as a control is, so Space opens it too.
  link.addEventListener("keydown", (event) => {
    if (event.key !== " ") return;
    event.preventDefault();
    link.click();
  });
  return link;
}

/** The popup, and how its owner turns it. */
export interface ClockPopup {
  readonly element: HTMLElement;
  /** Turns to `whose`'s weather, from its card where it has one. */
  toWeather(whose: Whose): void;
  /** Back to the clock view. */
  toClock(): void;
  /**
   * Called as the card starts turning to `view`, from inside it or from the bar: the bar's light
   * moves to that half of the clock.
   */
  onTurn: ((view: "clock" | "weather") => void) | null;
}

/** One part's move, running forwards from its first keyframe to its last, held at both ends. */
function moved(element: Element, frames: Keyframe[], duration: number, curve: string, delay = 0): Animation {
  return element.animate(frames, { duration, delay, easing: easing(curve), fill: "both" });
}

/** A turn's moves, and what settles it once they are done. */
interface Turning {
  readonly played: Animation[];
  readonly land: () => void;
}

/**
 * The turn between the views, each way a move of its own that runs forwards, the two views never
 * both to be read at once. The views change as a panel's content changes view (`swapViews`): to
 * the weather, the clock view slides `space.s24` to the left and fades, and the weather view slides
 * in from the right and fades in once it has gone; back to the clock, the same mirrored.
 *
 * The card's own live sky is the one thing that carries across: it grows into the banner's place,
 * or the banner's shrinks back into the card's (`carry`), over `long` on `emphasized_decel`, still
 * drawing, its words travelling on it, sliding with neither view. Its two boxes are read in the
 * views' resting layouts, before either moves. The panel's height eases from the one view's to the
 * other's over `long` on `emphasized_decel`.
 */
function turn(body: HTMLElement, clock: View, weather: View & { readonly banner: WeatherCard }, from: WeatherCard | null, back: boolean): Turning {
  const long = ms("long");
  const short = ms("short");
  // The sky's two boxes first, in the resting layouts.
  const carried = from ? carry(back ? weather.banner : from, back ? from : weather.banner, body, { duration: long, easing: easing("emphasized_decel"), fade: short, fadeEasing: easing("standard") }) : null;
  const heights = [{ height: `${clock.element.offsetHeight}px` }, { height: `${weather.element.offsetHeight}px` }];
  const played: Animation[] = [moved(body, back ? heights.reverse() : heights, long, "emphasized_decel")];
  played.push(...(back ? swapViews(weather.element, clock.element, -1) : swapViews(clock.element, weather.element, 1)));
  // Only the carried sky moves: the leaving clock view's others hold still while it goes.
  if (!back) for (const card of clock.cards) if (card !== from) card.sky?.pause();
  return carried ? { played: [...played, ...carried.moves], land: carried.land } : { played, land: () => {} };
}

/** Runs `then` once the views just drawn have laid out and drawn their skies. */
function drawn(then: () => void): void {
  requestAnimationFrame(() => requestAnimationFrame(then));
}

/** The popup's content: the container padding at its sides, `space.s20` above and below. */
export function clockPopupOf(options: ClockOptions = {}): ClockPopup {
  const body = document.createElement("div");
  body.className = "ck-body";
  const box = container(body);
  box.classList.add("ck-popup");
  let busy = false;
  let shown: View;
  let whose: Whose = options.whose ?? "home";

  const freshClock = () => clockView(options, (to, from) => go(to, from));
  const freshWeather = (to: Whose) => weatherView({ ...options, whose: to, day: 0 }, () => back());
  const free = (view: View) => {
    for (const each of view.cards) each.dispose();
    view.element.remove();
  };

  /**
   * Turns between `clock` and `weather`, `weather` lying over `clock` meanwhile, and settles on
   * the weather or, `back`, on the clock.
   */
  function play(clock: View, weather: View & { readonly banner: WeatherCard }, from: WeatherCard | null, back: boolean): void {
    busy = true;
    // Until the move starts, the view it starts from is all there is: the other is drawn unseen
    // and the panel keeps the first's height.
    body.style.height = `${(back ? weather : clock).element.offsetHeight}px`;
    weather.element.classList.add("ck-turning");
    (back ? clock : weather).element.style.opacity = "0";
    drawn(() => {
      const { played, land } = turn(body, clock, weather, from, back);
      body.style.height = "";
      clock.element.style.opacity = "";
      weather.element.style.opacity = "";
      void Promise.all(played.map((each) => each.finished)).then(
        () => {
          for (const each of played) each.cancel();
          land();
          weather.element.classList.remove("ck-turning");
          free(back ? weather : clock);
          shown = back ? clock : weather;
          busy = false;
        },
        () => (busy = false),
      );
    });
  }

  function go(to: Whose, from: WeatherCard | null): void {
    if (busy || !shown.element.isConnected) return;
    whose = to;
    popup.onTurn?.("weather");
    const clock = shown;
    const weather = freshWeather(to);
    body.append(weather.element);
    if (settings().reduced) {
      free(clock);
      shown = weather;
      return;
    }
    play(clock, weather, from, false);
  }

  function back(): void {
    if (busy) return;
    popup.onTurn?.("clock");
    const weather = shown as View & { readonly banner: WeatherCard };
    const clock = freshClock();
    body.prepend(clock.element);
    if (settings().reduced) {
      free(weather);
      shown = clock;
      return;
    }
    play(clock, weather, clock.cardOf(whose), true);
  }

  if ((options.view ?? "clock") === "weather") {
    shown = weatherView(options, () => back());
    body.append(shown.element);
  } else {
    shown = freshClock();
    body.append(shown.element);
  }

  const popup: ClockPopup = {
    element: box,
    toWeather: (to) => {
      if (shown.rows[0]?.classList.contains("ck-top")) go(to, shown.cardOf(to));
    },
    toClock: () => {
      if (!shown.rows[0]?.classList.contains("ck-top")) back();
    },
    onTurn: null,
  };
  return popup;
}

/** The popup's content alone. */
export function clockPopup(options: ClockOptions = {}): HTMLElement {
  return clockPopupOf(options).element;
}

/**
 * A screen `width` logical pixels wide, its bar given way as that width needs, the popup open on
 * the top edge, centred under the clock, its capsule filled and the edge light under the half that
 * is open: the time's for the clock view, the weather's for the weather view. Live, the bar's time
 * turns the popup to the clock and its temperature to home's weather, and the light travels to that
 * half, its leading edge over `medium` and its trailing one over `long`.
 */
export function clockOnScreen(options: ClockOptions = {}, width = 1440, height = TALL, reveal?: number): HTMLElement {
  const room = barScreen(width, height, { content: { ...EVERYDAY, ...(options.home === "no city" ? { noHome: true } : {}) } });
  room.element.dataset.open = "";
  const popup = clockPopupOf(options);
  const clock = room.element.querySelector<HTMLElement>(".k-clock-pill");
  const halfOf = (view: "clock" | "weather") => clock?.querySelector(view === "weather" ? ".k-clock-pill-weather" : ".k-clock-pill-when") ?? null;
  const view = options.view ?? "clock";
  if (clock) setClockOpen(clock, view);
  const card = sheet({ content: popup.element, edge: "top", ...(clock ? { under: clock } : {}), ...(halfOf(view) ? { lit: halfOf(view)! } : {}), ...(reveal !== undefined ? { reveal } : {}) });
  hang(room, card);
  if (options.live && clock) {
    let travelling = 0;
    const turn = (to: "clock" | "weather") => {
      if (clock.dataset.open === to) return;
      window.clearTimeout(travelling);
      room.element.dataset.toward = to === "weather" ? "right" : "left";
      room.element.dataset.swapping = "";
      travelling = window.setTimeout(() => delete room.element.dataset.swapping, ms("long"));
      setClockOpen(clock, to);
      card.light(halfOf(to));
    };
    // The card says when it turns, whether a press inside it or on the bar turned it.
    popup.onTurn = turn;
    // The pill's weather opens home's weather; anywhere else on the pill opens the clock.
    clock.addEventListener("click", (event) => {
      if ((event.target as Element).closest(".k-clock-pill-weather")) popup.toWeather("home");
      else popup.toClock();
    });
  }
  return room.element;
}
