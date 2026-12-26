.pragma library

// The lock's rest clock's tint (`docs/design/components/lock.md`): a light colour of the picture
// behind its digits, so they read as part of it rather than as words laid on it. Each pixel's
// OKLCH hue counts by its chroma squared, so a sky's glow and a street's signs decide it and grey
// haze and dark walls barely do; the chroma is theirs, weighted the same way. That hue, at that
// chroma times `CHROMA` and at lightness `LIGHTNESS`, fitted into sRGB by lowering its chroma alone,
// is the colour. The mockups' `lib/lock-tint.ts` and `crates/kubaos-depth/src/tint.rs` hold the
// same rule; the numbers are the rule's, not the interface's, so no token holds them.

// The OKLCH lightness the tint is set to: light, as a sky's highlight is.
const LIGHTNESS = 0.84;
// How much the tint raises the picture's chroma, so a hazy sky still gives a colour.
const CHROMA = 1.2;
// Every other of the picture's own pixels is read, so what is read is the same at every scale.
const STEP = 2;
// How many halvings the fit into sRGB searches by: far below an 8 bit channel's step.
const HALVINGS = 40;

const LINEAR = (() => {
    const each = [];
    for (let v = 0; v < 256; v++) {
        const c = v / 255;
        each.push(c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4));
    }
    return each;
})();

// The colour of 8 bit channels in OKLCH: its chroma and its hue in radians.
function chromaHue(red, green, blue) {
    const r = LINEAR[red];
    const g = LINEAR[green];
    const b = LINEAR[blue];
    const long = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    const medium = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    const short = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    const greenRed = 1.9779984951 * long - 2.428592205 * medium + 0.4505937099 * short;
    const blueYellow = 0.0259040371 * long + 0.7827717662 * medium - 0.808675766 * short;
    return [Math.hypot(greenRed, blueYellow), Math.atan2(blueYellow, greenRed)];
}

function linearOf(l, c, h) {
    const greenRed = c * Math.cos(h);
    const blueYellow = c * Math.sin(h);
    const long = Math.pow(l + 0.3963377774 * greenRed + 0.2158037573 * blueYellow, 3);
    const medium = Math.pow(l - 0.1055613458 * greenRed - 0.0638541728 * blueYellow, 3);
    const short = Math.pow(l - 0.0894841775 * greenRed - 1.291485548 * blueYellow, 3);
    return [4.0767416621 * long - 3.3077115913 * medium + 0.2309699292 * short, -1.2684380046 * long + 2.6097574011 * medium - 0.3413193965 * short, -0.0041960863 * long - 0.7034186147 * medium + 1.707614701 * short];
}

function inGamut(l, c, h) {
    return linearOf(l, c, h).every(v => v >= -1e-9 && v <= 1 + 1e-9);
}

// `#rrggbb` of an OKLCH colour, its chroma lowered at the same hue and lightness until it fits.
function hexOf(l, c, h) {
    let fitted = Math.max(0, c);
    if (!inGamut(l, fitted, h)) {
        let inside = 0;
        let outside = fitted;
        for (let i = 0; i < HALVINGS; i++) {
            const middle = (inside + outside) / 2;
            if (inGamut(l, middle, h))
                inside = middle;
            else
                outside = middle;
        }
        fitted = inside;
    }
    const encoded = v => v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055;
    const byte = v => Math.min(255, Math.max(0, Math.floor(encoded(Math.min(1, Math.max(0, v))) * 255 + 0.5)));
    return "#" + linearOf(l, fitted, h).map(v => byte(v).toString(16).padStart(2, "0")).join("");
}

// The tint of `pixels` (RGBA bytes, `width` a row), read in the region from column `x0` to `x1`
// and row `y0` to `y1`, each inclusive.
function tintOf(pixels, width, x0, x1, y0, y1) {
    let a = 0;
    let b = 0;
    let weight = 0;
    let chroma = 0;
    for (let y = y0; y <= y1; y += STEP) {
        for (let x = x0; x <= x1; x += STEP) {
            const at = (y * width + x) * 4;
            const [c, h] = chromaHue(pixels[at], pixels[at + 1], pixels[at + 2]);
            const squared = c * c;
            a += squared * Math.cos(h);
            b += squared * Math.sin(h);
            weight += squared;
            chroma += squared * c;
        }
    }
    if (weight === 0)
        return hexOf(LIGHTNESS, 0, 0);
    return hexOf(LIGHTNESS, chroma / weight * CHROMA, Math.atan2(b, a));
}

// The picture's pixels under a box on the screen (`box`: x, y, width, height), the picture
// `width` by `height` and laid as `cover` says (scale, left, top): the first and last column and
// row, inclusive.
function regionUnder(width, height, box, cover) {
    const toPicture = (v, origin) => Math.round((v - origin) / cover.scale);
    const clampTo = (v, most) => Math.min(most - 1, Math.max(0, v));
    return {
        x0: clampTo(toPicture(box.x, cover.left), width),
        x1: clampTo(toPicture(box.x + box.width, cover.left), width),
        y0: clampTo(toPicture(box.y, cover.top), height),
        y1: clampTo(toPicture(box.y + box.height, cover.top), height)
    };
}

// Tints worked out, by the picture and the region read: a picture's tint is worked out once, and
// every lock of it at the same place reads it again from here.
const known = new Map();

// The tint of the picture `image` (a Canvas's image data: width, height and its RGBA bytes) known
// by `source`, under `box` on a screen that lays it as `cover` says.
function tint(source, image, box, cover) {
    const region = regionUnder(image.width, image.height, box, cover);
    const key = [source, region.x0, region.x1, region.y0, region.y1].join("|");
    const kept = known.get(key);
    if (kept !== undefined)
        return kept;
    const made = tintOf(image.data, image.width, region.x0, region.x1, region.y0, region.y1);
    known.set(key, made);
    return made;
}
