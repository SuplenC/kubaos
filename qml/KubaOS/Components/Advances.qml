pragma Singleton

import QtQuick

// The width of words in a type style as iced lays them out, for `Text`: plain ASCII from the
// font's own advances, unkerned and unshaped, and anything else shaped, kerning included.
//
// Widths are measured at `precision` times the size: Qt rounds each advance to 1/64 of a pixel,
// which over a line comes to a pixel off iced, and a pixel moves every box after it.
//
// HAZARD: keep one metrics per font here, and the words' widths kept. Made headless, 42 texts
// (fourteen rows of three) took 2.2 ms with a `FontMetrics` in every `Text` and 1.5 ms with these,
// and building the font for each word measured cost 14 µs a word.
QtObject {
    id: advances

    // How much larger than the style the advances are measured, so Qt's rounding of each one to
    // 1/64 of a pixel shrinks to under a thousandth.
    readonly property int precision: 256
    // The largest size a font is measured at: past it Qt's font engine gives no metrics, so a
    // display style (the lock's clock) is measured at fewer times its size.
    readonly property int largest: 16384
    // The most widths kept; past it they are all let go, as a list's words come round again
    // while it is typed in and others don't.
    readonly property int kept: 4096

    // One `FontMetrics` per font, by `key`.
    property var fonts: ({})
    // Widths measured, by the font's key and the words.
    property var widths: new Map()

    property Component metrics: Component {
        FontMetrics {}
    }

    // The width of `words` in `style`, shaped or not, slanted or not, in logical pixels.
    function of(style: QtObject, shaped: bool, words: string, slanted = false): real {
        const font = advances.fontKey(style, shaped, slanted);
        const key = `${font}|${words}`;
        const known = advances.widths.get(key);
        if (known !== undefined)
            return known;
        const metrics = advances.metricsFor(font, style, shaped, slanted);
        const width = advances.runs(words, shaped).reduce((sum, run) => sum + metrics.advanceWidth(run), 0) / advances.precisionOf(style);
        if (advances.widths.size >= advances.kept)
            advances.widths.clear();
        advances.widths.set(key, width);
        return width;
    }

    // How many times its size `style` is measured at: `precision`, or fewer for a size that would
    // pass `largest`.
    function precisionOf(style: QtObject): int {
        return Math.min(advances.precision, Math.floor(advances.largest / style.size));
    }

    // How far `style`'s font rises above its baseline and falls below it, in logical pixels.
    function ascent(style: QtObject): real {
        return advances.metricsFor(advances.fontKey(style, false, false), style, false, false).ascent / advances.precisionOf(style);
    }

    function descent(style: QtObject): real {
        return advances.metricsFor(advances.fontKey(style, false, false), style, false, false).descent / advances.precisionOf(style);
    }

    // `words` in the runs iced shapes one at a time, kerning inside each alone: shaped, a run ends
    // after a slash before a letter, where iced lets a line end.
    function runs(words: string, shaped: bool): var {
        return shaped ? words.replace(/\/(?=[A-Za-z\u00c0-\u024f])/g, "/\0").split("\0") : [words];
    }

    // How far down from where Qt draws a line of `style` its glyphs go to sit as iced's do, in whole
    // device pixels at `dpr`: the font's height centred in the style's line. Or, given a baseline
    // `to`, so far down the line, to stand on that.
    // HAZARD: Qt rounds that height up to a whole pixel before it centres it, so its baseline is up
    // to half a pixel high, and a style 24 tall in its line of 32 draws a pixel up.
    function drop(style: QtObject, dpr: real, to = NaN): real {
        const metrics = advances.metricsFor(advances.fontKey(style, style.tabular, false), style, style.tabular, false);
        const ascent = metrics.ascent / advances.precisionOf(style);
        const height = ascent + metrics.descent / advances.precisionOf(style);
        const baseline = (style.line - height) / 2 + ascent;
        const drawn = baseline - (Math.ceil(height) - height) / 2;
        return (Math.round((isNaN(to) ? baseline : to) * dpr) - Math.round(drawn * dpr)) / dpr;
    }

    // How tall `style`'s capitals stand above the baseline, in logical pixels.
    function capHeight(style: QtObject): real {
        return -advances.metricsFor(advances.fontKey(style, false, false), style, false, false).tightBoundingRect("H").y / advances.precisionOf(style);
    }

    function fontKey(style: QtObject, shaped: bool, slanted: bool): string {
        return `${style.family}|${style.weight}|${style.size}|${shaped}|${style.tabular}|${slanted}`;
    }

    function metricsFor(font: string, style: QtObject, shaped: bool, slanted: bool): FontMetrics {
        const made = advances.fonts[font];
        if (made)
            return made;
        // A style with tabular figures is shaped too, unkerned, since Qt applies font features only
        // to shaped text.
        const metrics = advances.metrics.createObject(advances, {
            font: Qt.font({
                family: style.family,
                weight: style.weight,
                italic: slanted,
                pixelSize: style.size * advances.precisionOf(style),
                kerning: shaped,
                preferShaping: shaped || style.tabular,
                features: style.tabular ? {
                    "tnum": 1
                } : {},
                hintingPreference: Font.PreferNoHinting
            })
        });
        advances.fonts[font] = metrics;
        return metrics;
    }
}
