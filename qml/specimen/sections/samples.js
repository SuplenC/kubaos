.pragma library

// What the components page's sections share, as the iced page's modules share it
// (`crates/kubaos-specimen/src/pages/components/buttons.rs` and `media.rs`).

// The states a button is shown in, left to right: resting, hovered, pressed, focused, focused with
// the signs off, and disabled.
var buttonStates = ["Resting", "Hovered", "Pressed", "Focused", "Signs off", "Disabled"];
var kinds = ["Filled", "Tonal", "Text", "Danger", "Success", "Warning"];
var sizes = ["Sm", "Md", "Lg"];
// The columns of the icon button tables: the rows' names, then one per state.
var columns = [2, 1, 1, 1, 1, 1, 1];
// The states each half of a label button table shows: a table of all six squeezes a large button,
// so each table is two, resting to pressed, then focused to disabled.
var halves = [[0, 1, 2], [3, 4, 5]];
// The columns of a half table: the rows' names, then one per state.
var buttonColumns = [1, 1, 1, 1];
// How much longer than English a translation runs, as the mockups' stand-in shows it.
var translation = 1.4;

// What a button of `kind` shows on the Button page (`SAMPLES` in
// `design/mockups/src/pages/atoms/button.ts`): its words, short and long, its symbol, and whether
// the symbol trails the words.
function words(kind) {
    switch (kind) {
    case "Tonal":
        return { short: "Save log", long: "Save the installation log", icon: "save", trailing: false };
    case "Text":
        return { short: "Back", long: "Back to the keyboard layout", icon: "arrow_back", trailing: false };
    case "Danger":
        return { short: "Erase disk", long: "Erase the disk and install", icon: "warning", trailing: false };
    case "Success":
        return { short: "Finish", long: "Finish and restart the computer", icon: "check", trailing: false };
    case "Warning":
        return { short: "Restart now", long: "Restart now and lose the open windows", icon: "warning", trailing: false };
    default:
        return { short: "Continue", long: "Continue to the disks", icon: "arrow_forward", trailing: true };
    }
}

// What an icon button of `kind` shows on the IconButton page (`SAMPLES` in
// `design/mockups/src/pages/atoms/icon-button.ts`): its symbol and its label, short and long.
function iconWords(kind) {
    switch (kind) {
    case "Tonal":
        return { icon: "settings", short: "Settings", long: "Settings for notifications and sounds" };
    case "Text":
        return { icon: "close", short: "Close", long: "Close the panel and go back" };
    case "Danger":
        return { icon: "power_settings_new", short: "Shut down", long: "Shut down the computer now" };
    case "Success":
        return { icon: "check", short: "Finish", long: "Finish and restart the computer" };
    case "Warning":
        return { icon: "restart_alt", short: "Restart now", long: "Restart now and lose the open windows" };
    default:
        return { icon: "add", short: "New", long: "New snapshot of the home folder" };
    }
}

// The name the Hint page's samples show, short and long.
var hintName = { short: "Close", long: "Close the panel and go back to the desktop" };

// The rows in a colour other than the accent: Tonal and Text sharing, sm, and Text in the error's,
// sm and md, with the words and symbol each shows.
var coloured = [
    { kind: "Tonal", size: "Sm", colour: "Sharing", short: "Share this screen", long: "Share the whole left screen", icon: "desktop_windows" },
    { kind: "Text", size: "Sm", colour: "Sharing", short: "Region", long: "Draw a region to share", icon: "screenshot_region" },
    { kind: "Text", size: "Sm", colour: "Error", short: "Delete", long: "Delete the downloaded files", icon: "delete" },
    { kind: "Text", size: "Md", colour: "Error", short: "Delete", long: "Delete the downloaded files", icon: "delete" }
];

// `english` as the mockups' stand-in translation (`translated` in
// `design/mockups/src/lib/content.ts`): its letters accented, and its words run on until it is 40%
// longer.
function translated(english) {
    const accents = { a: "á", e: "é", i: "í", o: "ö", u: "ü", c: "ç", n: "ñ", s: "š", y: "ý", z: "ž", A: "Á", E: "É", I: "Í", O: "Ö", U: "Ü", C: "Ç", N: "Ñ", S: "Š", Y: "Ý", Z: "Ž" };
    const accent = words => Array.from(words, ch => accents[ch] || ch).join("");
    const said = english.split(" ");
    const wanted = english.length * translation;
    let out = accent(english);
    for (let i = 0; out.length < wanted; i++)
        out += ` ${accent(said[i % said.length])}`;
    return out;
}

// A button size's name over its table, lowercase as sizes are written, then its height from
// `metrics`, `K.ButtonMetrics`, which a library can't import.
function sizeName(size, metrics) {
    return `${size.toLowerCase()} · ${metrics.of(size).height}`;
}

// The install that failed, as a log has it: the errors' and the logs' lines.
var install = [
    {
        level: "step",
        text: "==> Partitioning /dev/nvme0n1"
    },
    {
        level: "info",
        text: "Wiping the old partition table"
    },
    {
        level: "debug",
        text: "sgdisk --zap-all /dev/nvme0n1"
    },
    {
        level: "warn",
        text: "/dev/nvme0n1p2 is mounted at /run/media/kuba/data"
    },
    {
        level: "error",
        text: "Problem opening /dev/nvme0n1 for reading! Error is 16 (Device or resource busy)"
    },
    {
        level: "error",
        text: "partition: sgdisk exited 2"
    }
];

// The picture the media samples load: `from` fading into `to`, the accent into the cold accent, as
// the iced page draws it.
function picture(from, to) {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 10"><defs><linearGradient id="g"><stop offset="0" stop-color="${from.toString()}"/><stop offset="1" stop-color="${to.toString()}"/></linearGradient></defs><rect width="16" height="10" fill="url(#g)"/></svg>`;
    return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

var monthNames = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
var weekdayNames = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

// The ISO week number of the week with the day `ms`, a Thursday, in it.
function weekOf(ms) {
    const year = new Date(ms).getUTCFullYear();
    return 1 + Math.floor((ms - Date.UTC(year, 0, 1)) / (7 * 86400000));
}

// A calendar's `month` of `year`, its weeks from the `first` weekday, 0 Sunday, with its
// `holidays` by their days, on the day `today`.
function month(year, month, first, holidays, today) {
    const before = (new Date(Date.UTC(year, month - 1, 1)).getUTCDay() - first + 7) % 7;
    const at = index => Date.UTC(year, month - 1, 1 - before + index);
    const day = index => {
        const date = new Date(at(index));
        const said = date.toISOString().slice(0, 10);
        return {
            date: said,
            day: date.getUTCDate(),
            inMonth: date.getUTCMonth() === month - 1,
            today: said === today,
            weekend: date.getUTCDay() % 6 === 0,
            holiday: holidays[said] ?? ""
        };
    };
    const run = (length, made) => Array.from({ length: length }, (_, index) => made(index));
    return {
        year: year,
        month: month,
        title: `${monthNames[month - 1]} ${year}`,
        weekdays: run(7, column => weekdayNames[(first + column) % 7]),
        weeks: run(6, week => ({
            number: weekOf(at(week * 7 + (4 - first + 7) % 7)),
            days: run(7, column => day(week * 7 + column))
        }))
    };
}
