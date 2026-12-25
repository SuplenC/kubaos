.pragma library

// The wallpaper-depth files the lock reads (docs/CONTRACTS.md, "Wallpaper depth"): the settings,
// `U/desktop/wallpapers/depth.toml`, and a picture's `depth.toml` beside its cut-out. Only the
// keys the lock needs, read from TOML's plain forms; a file that doesn't read gives the defaults,
// so the lock always stands.

const PUSH = 0.025;
const MOST_PUSH = 0.05;

// A line's value with its comment and the spaces round it gone.
function valueOf(line) {
    return line.replace(/\s+#.*$/, "").trim();
}

// A TOML basic string's words, or null.
function unquoted(value) {
    const quoted = /^"((?:[^"\\]|\\.)*)"$/.exec(value);
    return quoted ? quoted[1].replace(/\\(["\\])/g, "$1") : null;
}

// The strings in a piece of an array's lines, its brackets left out.
function strings(piece) {
    return piece.replace(/[\[\]]/g, "").split(",").map(each => unquoted(each.trim())).filter(each => each !== null);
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
        const line = valueOf(raw.replace(/^\s*#.*$/, ""));
        if (inSkip) {
            read.skip.push(...strings(line));
            inSkip = !line.includes("]");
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
            read.skip.push(...strings(value));
            inSkip = !value.includes("]");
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
