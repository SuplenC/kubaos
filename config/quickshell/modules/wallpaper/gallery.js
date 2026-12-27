.pragma library

// The wallpaper picker's logic (`docs/design/components/wallpaper-picker.md`): what a key does,
// where a step along the wall or between floors lands, the words and chips under the picture in
// front of you, which of the Lock's moves each picture plays between the views, how lit the room is
// through a lamp's strike, and the colours: a picture's scheme as matugen keeps it, the roles a
// frame draws in, and the room's, which keep the picture's hues and rise from the tokens' own
// neutral as the room lights.

const VIEWS = ["picture", "desktop", "lock"];

// What `key` (a `Qt.Key_…`, with `text` its character) does on the open gallery: "before", "after",
// "up", "down", a view's name, "step", "depth", "wake", "apply", "cancel", or "" for a key it
// doesn't take. `own` says the keyboard is on the gallery itself rather than one of its controls,
// whose Space and Enter press it.
function action(key, text, own, keys) {
    if (key === keys.left || text === "h")
        return "before";
    if (key === keys.right || text === "l")
        return "after";
    if (key === keys.up || text === "k")
        return "up";
    if (key === keys.down || text === "j")
        return "down";
    if (text === "1" || text === "2" || text === "3")
        return VIEWS[Number(text) - 1];
    if (text === "f" || text === "F" || (key === keys.space && own))
        return "step";
    if (text === "d" || text === "D")
        return "depth";
    if (text === "w" || text === "W")
        return "wake";
    if ((key === keys.enter || key === keys.ret) && own)
        return "apply";
    if (key === keys.escape)
        return "cancel";
    return "";
}

// Whether a held key's repeats go on doing `action`: only the walk along the wall and between the
// floors does; a held key that flips something would flip it back and forth.
function repeats(action) {
    return action === "before" || action === "after" || action === "up" || action === "down";
}

// The picture in front of you on each floor, by the floor's name, for the listing `floors` (each
// `{ name, pictures }`): the one it was where it is still listed, else the one now where it stood
// (`seen`, by name, held to the floor's end), else `applied` on its floor, else the floor's first.
// The gallery keeps the picture, not its place, so a listing that lands while it is open changes
// nothing you see.
function remapped(floors, fronts, seen, applied) {
    const made = {};
    for (const floor of floors) {
        const pictures = floor.pictures;
        const was = fronts[floor.name];
        if (was !== undefined && pictures.includes(was))
            made[floor.name] = was;
        else if (was !== undefined && seen[floor.name] !== undefined && pictures.length > 0)
            made[floor.name] = pictures[Math.min(seen[floor.name], pictures.length - 1)];
        else if (pictures.includes(applied))
            made[floor.name] = applied;
        else
            made[floor.name] = pictures[0] ?? "";
    }
    return made;
}

// The pictures waiting for their scheme once `paths` are asked for, the next first: `paths` in
// their order, each once, ahead of those already `waiting`, none `checked` already (asked for
// since the gallery opened, by path) nor the one `making` now.
function wanting(waiting, paths, checked, making) {
    const fresh = [];
    for (const path of paths) {
        if (path !== "" && path !== making && checked[path] === undefined && !fresh.includes(path))
            fresh.push(path);
    }
    return fresh.concat(waiting.filter(path => !fresh.includes(path) && path !== making && checked[path] === undefined));
}

// `schemes` with `path`'s scheme `made`: the same object when it already holds one equal to it,
// so a picture checked again and unchanged relights nothing; a new one when it differs.
function withScheme(schemes, path, made) {
    if (path in schemes && JSON.stringify(schemes[path]) === JSON.stringify(made))
        return schemes;
    return Object.assign({}, schemes, {
        [path]: made
    });
}

// What the gallery asks schemes for on floor `pictures` with `at` in front: the front, then its
// neighbours nearest first, then the rest of the floor.
function schemeOrder(pictures, at) {
    const near = [0, 1, -1, 2, -2].map(by => pictures[at + by]).filter(path => path !== undefined && path !== "");
    return near.concat(pictures.filter(path => path !== "" && !near.includes(path)));
}

// The picture `by` along from `at` on a floor of `count`, held to its ends; -1 when it doesn't
// move.
function stepped(at, by, count) {
    if (count === 0)
        return -1;
    const to = Math.min(Math.max(at + by, 0), count - 1);
    return to === at ? -1 : to;
}

// Whether the floor `level` of `floors` (each `{ count }`) can be gone to: an empty folder only
// from the wall's Picture view, where its frame holding the EmptyState can show.
function canGoTo(level, floors, view, full) {
    if (level < 0 || level >= floors.length)
        return false;
    return floors[level].count > 0 || (view === "picture" && !full);
}

// The kicker's words after the 壁紙 accent: the folder, then which of how many, or that it is empty.
function kicker(folder, index, count) {
    if (count === 0)
        return `${folder} · empty`;
    const two = n => String(n).padStart(2, "0");
    return `${folder} · ${two(index + 1)} / ${two(count)}`;
}

// A folder's name on its floor, as `dot-theme folders` names it: yours is Mine, a set its name.
function floorName(name) {
    if (name === "yours")
        return "Mine";
    const words = name.replace(/[-_]+/g, " ");
    return words.charAt(0).toUpperCase() + words.slice(1);
}

// A picture's name on its placard: its file's, dashes as spaces, its first letter a capital.
function nameOf(path) {
    const words = path.split("/").pop().replace(/\.[^.]+$/, "").replace(/[-_]+/g, " ");
    return words.charAt(0).toUpperCase() + words.slice(1);
}

function floorIcon(name) {
    return name === "yours" ? "person" : "wallpaper";
}

// A picture's chips: Current on the applied one, a video's (held still with reduce motion), and
// its depth, on or off, where it has a cut-out.
function chips(applied, video, depth, flat, reduced) {
    const made = [];
    if (applied)
        made.push({
            text: "Current",
            kind: "Selected",
            icon: "check"
        });
    if (video)
        made.push({
            text: reduced ? "Video, still" : "Video",
            kind: "Neutral",
            icon: reduced ? "motion_photos_paused" : "motion_photos_on"
        });
    if (depth)
        made.push({
            text: flat ? "Depth off" : "Depth",
            kind: flat ? "Neutral" : "Cold",
            icon: "deployed_code"
        });
    return made;
}

// Why the depth switch says what it says.
function depthWords(depth, flat) {
    if (!depth)
        return "No cut-out: this picture is flat.";
    return flat ? "Off: one layer." : "The city stands off the sky.";
}

// The Lock's phase for a picture in `view`: the lock in front of you awake when `awake`.
function phaseOf(view, main, awake) {
    if (view === "picture")
        return "picture";
    if (view === "desktop")
        return "desktop";
    return main && awake ? "awake" : "rest";
}

// The Lock's move a picture plays going from view `from` to `to` (`lockmoves.js`): the one in front
// of you the whole move, from an awake lock the unlocking's own, the others a simpler one.
function viewMove(from, to, main, awake) {
    if (from === "desktop" && to === "lock")
        return main ? "locking" : "sideToLock";
    if (from === "lock" && to === "desktop")
        return main ? (awake ? "fromAwake" : "touching") : "sideToDesktop";
    if (from === "picture" && to === "desktop")
        return main ? "toDesktop" : "toDesktopSide";
    if (from === "desktop" && to === "picture")
        return main ? "toPicture" : "toPictureSide";
    if (from === "picture" && to === "lock")
        return main ? "pictureToLock" : "pictureToLockSide";
    if (from === "lock" && to === "picture")
        return main ? (awake ? "awakeToPicture" : "lockToPicture") : "lockToPictureSide";
    return "";
}

// How lit the room is `t` of the way through a lamp's strike (0 to 1): the neon sign's flicker,
// held at each of `steps` for an even share of the strike and lit at its end; Steady (`flicker`
// off) goes between the steps as fades.
function strikeAt(steps, flicker, t) {
    if (t <= 0)
        return 0;
    if (t >= 1)
        return 1;
    const points = [0].concat(steps, [1]);
    const at = t * (points.length - 1);
    const i = Math.floor(at);
    if (flicker)
        return points[i];
    return points[i] + (points[i + 1] - points[i]) * (at - i);
}

// A picture's colours in matugen's JSON of it (`dot-theme scheme`), `{ dark, light }`, each by
// matugen's names as `colors.json` holds them; null for JSON that isn't one. Read once, as it
// arrives.
function schemesOf(text) {
    let read;
    try {
        read = JSON.parse(text);
    } catch (e) {
        return null;
    }
    const colours = read && read.colors;
    if (!colours || typeof colours !== "object")
        return null;
    const made = {
        dark: {},
        light: {}
    };
    let found = false;
    for (const name of Object.keys(colours)) {
        for (const mode of ["dark", "light"]) {
            const each = colours[name] && colours[name][mode];
            if (each && /^#[0-9a-fA-F]{6}$/.test(each.color)) {
                made[mode][name] = each.color;
                found = true;
            }
        }
    }
    return found ? made : null;
}

// The dark room before any lamp has struck: every one of matugen's colours at its `neutral`
// lightness and no chroma, the same for every picture.
function neutralRoom(neutral) {
    const made = {};
    for (const name of Object.keys(neutral))
        made[name] = hexOf({
            l: neutral[name],
            c: 0,
            h: 0
        });
    return made;
}

// The roles a picture's frame draws in (`Lock.scheme`), by the roles' names, from its colours by
// matugen's: `source` maps a role to the matugen colour it comes from (`Tokens.source`).
function rolesOf(colours, source) {
    const made = {};
    if (!colours)
        return made;
    for (const role of Object.keys(source)) {
        const value = colours[source[role]];
        if (value !== undefined)
            made[role] = value;
    }
    return made;
}

// sRGB "#rrggbb" to OKLCH `{ l, c, h }`, as CSS's `oklch(from …)` reads it.
function oklch(hex) {
    const channel = i => {
        const v = parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16) / 255;
        return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
    };
    const r = channel(0);
    const g = channel(1);
    const b = channel(2);
    const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
    const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
    const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
    return {
        l: L,
        c: Math.sqrt(A * A + B * B),
        h: Math.atan2(B, A)
    };
}

// OKLCH back to sRGB "#rrggbb", each channel held to its range.
function hexOf(colour) {
    const A = colour.c * Math.cos(colour.h);
    const B = colour.c * Math.sin(colour.h);
    const l = Math.pow(colour.l + 0.3963377774 * A + 0.2158037573 * B, 3);
    const m = Math.pow(colour.l - 0.1055613458 * A - 0.0638541728 * B, 3);
    const s = Math.pow(colour.l - 0.0894841775 * A - 1.291485548 * B, 3);
    const linear = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
    const byte = v => {
        const clamped = Math.min(1, Math.max(0, v));
        const encoded = clamped <= 0.0031308 ? 12.92 * clamped : 1.055 * Math.pow(clamped, 1 / 2.4) - 0.055;
        return Math.round(encoded * 255).toString(16).padStart(2, "0");
    };
    return `#${linear.map(byte).join("")}`;
}

// Each matugen colour's OKLCH lightness in the tokens' own palette of a mode (`fallback`, by role,
// as `Tokens.palette.dark`), through `source`: the dark room's neutral, the same for every picture.
function neutralOf(source, fallback) {
    const made = {};
    for (const role of Object.keys(source)) {
        const value = fallback[role];
        if (typeof value === "string" && /^#[0-9a-fA-F]{6}$/.test(value))
            made[source[role]] = oklch(value).l;
    }
    return made;
}

// The room's colours `lit` of the way lit (0 to 1), by matugen's names: each of `colours` keeps its
// hue, its chroma rising from none and its lightness from `neutral`'s as the room lights, so with
// the lamps off every picture's room is the same neutral room and a new picture's colours come in
// only as its lamp strikes, never through another hue.
function roomOf(colours, neutral, lit) {
    const made = {};
    for (const name of Object.keys(colours)) {
        const value = colours[name];
        const zero = neutral[name];
        if (zero === undefined || lit >= 1) {
            made[name] = value;
            continue;
        }
        const colour = oklch(value);
        made[name] = hexOf({
            l: colour.l * lit + zero * (1 - lit),
            c: colour.c * lit,
            h: colour.h
        });
    }
    return made;
}

// "#rrggbb" in OKLab, `{ l, a, b }`.
function oklab(hex) {
    const colour = oklch(hex);
    return {
        l: colour.l,
        a: colour.c * Math.cos(colour.h),
        b: colour.c * Math.sin(colour.h)
    };
}

// `t` of the way from `from` to `to`, in OKLab, as CSS's `color-mix(in oklab, …)` mixes them.
function labMix(from, to, t) {
    const a = oklab(from);
    const b = oklab(to);
    const lab = {
        l: a.l + (b.l - a.l) * t,
        a: a.a + (b.a - a.a) * t,
        b: a.b + (b.b - a.b) * t
    };
    return hexOf({
        l: lab.l,
        c: Math.sqrt(lab.a * lab.a + lab.b * lab.b),
        h: Math.atan2(lab.b, lab.a)
    });
}

// Half way to white in sRGB's own channels, as `color-mix(in srgb, …, white 50%)` mixes it.
function halfWhite(hex) {
    const byte = i => parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16);
    const channel = i => Math.round((byte(i) + 255) / 2).toString(16).padStart(2, "0");
    return `#${channel(0)}${channel(1)}${channel(2)}`;
}

// A lamp's tube `lamp` of the way lit, in its picture's primary `tone`: unlit its deep unlit glass,
// lit its core; with the signs off, lit, its unlit glass a step brighter; by day `outline` unlit
// and the tone itself lit.
function tube(tone, lamp, day, signsOff, outline) {
    const colour = oklch(tone);
    const off = day ? outline : hexOf({
        l: colour.l * 0.6,
        c: colour.c * 1.2,
        h: colour.h
    });
    const on = day ? tone : signsOff ? hexOf({
        l: colour.l * 0.6 + 0.12,
        c: colour.c * 1.2,
        h: colour.h
    }) : halfWhite(tone);
    return labMix(off, on, lamp);
}

// The light round a lamp `lamp` of the way lit: from the grey of `ink`'s lightness to the lamp's
// `tone`, its chroma rising at the tone's hue, so it never passes through another.
function lightOf(tone, ink, lamp) {
    const colour = oklch(tone);
    const grey = oklch(ink);
    return hexOf({
        l: grey.l + (colour.l - grey.l) * lamp,
        c: colour.c * lamp,
        h: colour.h
    });
}

// How strong a lamp's light is: the dark room's grey at `dark` over the lamp in front of you
// (`front` of the way there) while it is off, the lamp's colour at `lit` once it burns; none
// where nothing glows.
function lightStrength(lamp, front, dark, lit, glow) {
    const least = dark * front;
    return (least + (lit - least) * lamp) * glow;
}
