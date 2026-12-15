.pragma library

// MultiEffect's blur as CSS's `blur()` draws one. CSS's is a Gaussian whose deviation is the
// length it is given; MultiEffect's blends levels of a picture halved again and again, so no
// setting of it is that Gaussian: it keeps more of the finest detail and spreads the broadest
// shapes further. Measured on stripes 12 to 64 px apart against Chromium's `blur()` at 1x and 2x,
// at `blur` 1 and `blurMultiplier` 1, where it runs on device pixels and so holds at every scale:
// a `blurMax` three times the deviation leaves of them what CSS's leaves most nearly on average,
// but keeps detail a dozen pixels apart (a building's windows) readable where CSS's keeps none;
// four times takes it out, as the eye sees CSS's, and spreads the broadest shapes a little
// further. Its levels end at 64.
const PER_DEVIATION = 4;
const MOST = 64;

// The `blurMax` that blurs as `blur(deviation)` does, `deviation` in logical pixels; whole, as
// MultiEffect takes it.
function maxFor(deviation) {
    return Math.min(MOST, Math.round(PER_DEVIATION * Math.max(0, deviation)));
}
