.pragma library

// The keys of a combination, one keycap each, as `kubaos-ui`'s `keycap::keys` splits them: only
// `+` parts the keys, so `Left Alt` is one key, and each modifier or arrow glyph written together
// is a key of its own (`⌃K`, `↑↓`); a `+` alone is the plus key.
function split(combination) {
    if (combination === "+")
        return ["+"];
    const glyphs = "⌃⇧⌥⌘↑↓←→↵⌫⌦";
    const found = [];
    const push = text => {
        const trimmed = text.trim();
        if (trimmed !== "")
            found.push(trimmed);
    };
    for (const part of combination.split("+")) {
        let word = "";
        for (const c of part) {
            if (glyphs.includes(c)) {
                push(word);
                push(c);
                word = "";
            } else {
                word += c;
            }
        }
        push(word);
    }
    return found;
}
