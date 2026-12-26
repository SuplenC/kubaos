.pragma library

// The wallpaper-depth files the lock reads (docs/CONTRACTS.md, "Wallpaper depth"): the settings,
// `U/desktop/wallpapers/depth.toml`, and a picture's `depth.toml` beside its cut-out. Only the
// keys the lock needs, read from TOML's plain forms; a file that doesn't read gives the defaults,
// so the lock always stands.

const PUSH = 0.025;
const MOST_PUSH = 0.05;

// The line with its comment gone: from a `#` outside any quoted string to its end. A path may
// hold a `#`, a comma or a bracket, so only the quotes say where a string stops.
function uncommented(line) {
    let quote = "";
    for (let i = 0; i < line.length; i++) {
        const c = line[i];
        if (quote === "\"" && c === "\\")
            i++;
        else if (quote !== "" && c === quote)
            quote = "";
        else if (quote === "" && (c === "\"" || c === "'"))
            quote = c;
        else if (quote === "" && c === "#")
            return line.slice(0, i);
    }
    return line;
}

// A line's value with its comment and the spaces round it gone.
function valueOf(line) {
    return uncommented(line).trim();
}

// A TOML basic string's words, or null.
function unquoted(value) {
    const quoted = /^"((?:[^"\\]|\\.)*)"$/.exec(value);
    return quoted ? quoted[1].replace(/\\(["\\])/g, "$1") : null;
}

// The strings in a piece of an array's lines, basic or literal, read as whole strings, and
// whether the piece closes the array: a `]` outside them.
function arrayPiece(piece) {
    const read = {
        strings: [],
        closed: false
    };
    const each = /"((?:[^"\\]|\\.)*)"|'([^']*)'|(\])/g;
    let found;
    while ((found = each.exec(piece)) !== null) {
        if (found[3] !== undefined) {
            read.closed = true;
            break;
        }
        read.strings.push(found[1] !== undefined ? found[1].replace(/\\(["\\])/g, "$1") : found[2]);
    }
    return read;
}

// `{ enabled, push, skip }` from the settings' text, each its default where the text says nothing
// the lock can read: on, `push` 0.025, no picture skipped.
function settings(text) {
    const read = {
        enabled: true,
        push: PUSH,
        skip: []
    };
    if (typeof text !== "string")
        return read;
    let inSkip = false;
    for (const raw of text.split("\n")) {
        const line = valueOf(raw);
        if (inSkip) {
            const piece = arrayPiece(line);
            read.skip.push(...piece.strings);
            inSkip = !piece.closed;
            continue;
        }
        const pair = /^(\w+)\s*=\s*(.*)$/.exec(line);
        if (!pair)
            continue;
        const value = pair[2];
        if (pair[1] === "enabled" && (value === "true" || value === "false"))
            read.enabled = value === "true";
        else if (pair[1] === "push" && /^[0-9.]+$/.test(value) && Number(value) <= MOST_PUSH)
            read.push = Number(value);
        else if (pair[1] === "skip" && value.startsWith("[")) {
            const piece = arrayPiece(value.slice(1));
            read.skip.push(...piece.strings);
            inSkip = !piece.closed;
        }
    }
    return read;
}

// `{ cut, tint }` from a picture's `depth.toml`: whether it kept a cut-out, and the rest digits'
// tint, "#rrggbb", or "" when it gives none. A file of another format gives neither.
function sidecar(text) {
    const read = {
        cut: false,
        tint: ""
    };
    if (typeof text !== "string")
        return read;
    let format = "";
    let method = "";
    for (const raw of text.split("\n")) {
        const pair = /^\s*(\w+)\s*=\s*(.*)$/.exec(raw);
        if (!pair)
            continue;
        const value = valueOf(pair[2]);
        if (pair[1] === "format")
            format = value;
        else if (pair[1] === "method")
            method = unquoted(value) ?? "";
        else if (pair[1] === "tint" && /^#[0-9a-fA-F]{6}$/.test(unquoted(value) ?? ""))
            read.tint = unquoted(value);
    }
    if (format !== "1")
        return {
            cut: false,
            tint: ""
        };
    read.cut = method === "sky" || method === "object";
    return read;
}

// The folder that holds `path`'s depth files: a shipped wallpaper's beside it, `<name>.depth/` for
// `<name>.jpg`, as the sets carry it; one of the user's own in `cache`, the folder the
// wallpaper-depth Suite writes for it (`~/.cache/kubaos/wallpapers/<md5 of the path>`).
function folderOf(path, shipped, cache) {
    if (path === "")
        return "";
    return shipped ? `${path.replace(/\.[^./]+$/, "")}.depth` : cache;
}

// The depth the lock draws for `path`, `{ cutout, plate }` as paths, each "" when it has none: a
// shipped wallpaper's cut-out and plate whatever `settings.enabled` says, one of the user's own
// cut-out (the Suite makes no plate) while depth is on, and none for a picture `settings.skip`
// lists or whose `depth.toml` (`made`, from `sidecar`) kept no cut-out.
function layers(path, shipped, folder, settings, made) {
    const none = {
        cutout: "",
        plate: ""
    };
    if (path === "" || folder === "" || !made.cut || settings.skip.includes(path))
        return none;
    if (!shipped && !settings.enabled)
        return none;
    return {
        cutout: `${folder}/cutout.png`,
        plate: shipped ? `${folder}/plate.png` : ""
    };
}

// What turning depth on or off still waits for, by path (`true` asked on), once the settings
// list `skip`: a path they now say as asked is settled, and so is `done`, whose command has
// ended, whatever they say, so nothing waits on a command that is over.
function stillAsked(asked, skip, done) {
    const left = {};
    for (const path of Object.keys(asked)) {
        if (path !== done && skip.includes(path) === asked[path])
            left[path] = asked[path];
    }
    return left;
}
