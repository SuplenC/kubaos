pragma Singleton

import QtQuick
import "glyphs.js" as Glyphs

// Where text draws its ink: the middle of what its glyphs fill, top to bottom, as `kubaos-ui`'s
// `text::ink` measures it, so a lone glyph on a square (an app's initial on its `IconTile`) sits
// where iced puts it; and, for a number's figures, the centre of their mass.
//
// The glyphs are measured at `weighedAt` pixels with vertical hinting, whose outlines snap to
// whole rows as the hinted rasters iced measures do.
QtObject {
    id: ink

    // The size the ink is measured at, in pixels: a row of it is under a pixel of the largest
    // style it places.
    // design-allow(size): a size glyphs are measured at, never drawn: iced's and the mockup's.
    readonly property int weighedAt: 64
    // The most middles kept; past it they are all let go, as `Advances` lets its widths go.
    readonly property int kept: 4096

    // One `FontMetrics` per font, by its family and weight.
    property var fonts: ({})
    // Middles measured, by the font and the words.
    property var middles: new Map()

    // The mass of a number's figures, all weighed together, by family, weight and words, in ems
    // above the baseline: `kubaos-ui`'s `text::ink` weighs them, since Qt gives no raster to weigh,
    // and a test there holds these to it. `glyphs.js` weighs other words by their letters.
    readonly property var masses: ({
            "Geist|300|00°": 0.396,
            "Geist|300|0123456789": 0.3694,
            "Geist|400|0123456789": 0.3679,
            "Geist|500|0123456789": 0.3671,
            "Geist|600|0123456789": 0.3636,
            "Geist Mono|400|0123456789": 0.3598,
            "Geist Mono|500|0123456789": 0.3604,
            "M PLUS 1 Accents|500|一二三四五六七八九十": 0.3787
        })

    property Component metrics: Component {
        FontMetrics {}
    }

    // The middle of `words`' ink in `style`, top to bottom, in ems above the baseline, below it
    // counted: a capital's is half its cap height, whatever its strokes weigh, so B, L and K sit
    // alike; an ideograph's takes in what it draws below the baseline. Words that draw nothing
    // give 0.
    function middle(style: QtObject, words: string): real {
        const font = `${style.family}|${style.weight}`;
        const key = `${font}|${words}`;
        const known = ink.middles.get(key);
        if (known !== undefined)
            return known;
        const box = ink.metricsFor(font, style).tightBoundingRect(words);
        const measured = box.height > 0 ? -(box.y + box.height / 2) / ink.weighedAt : 0;
        if (ink.middles.size >= ink.kept)
            ink.middles.clear();
        ink.middles.set(key, measured);
        return measured;
    }

    // Where the mass of `words`' ink sits in `style`, in ems above the baseline: where the eye
    // reads a line as centred. Words it can't weigh take their ink's middle, which a colon's or a
    // minus's mass is.
    function mass(style: QtObject, words: string): real {
        const known = ink.masses[`${style.family}|${style.weight}|${words}`];
        if (known !== undefined)
            return known;
        const weighed = style.family === Tokens.type.body.family ? Glyphs.mass(style.weight, words) : NaN;
        return isNaN(weighed) ? ink.middle(style, words) : weighed;
    }

    // How far down a line of `style` the baseline is that centres it for the eye on `words`, on a
    // whole device pixel at `dpr`.
    function baseline(style: QtObject, words: string, dpr: real): real {
        return Math.floor((style.line / 2 + ink.mass(style, words) * style.size) * dpr + 0.5) / dpr;
    }

    // How far `words`' ink starts after their box's left edge in `style`, in ems: a large figure's
    // side bearing, which an edge measured to the ink takes off.
    function left(style: QtObject, words: string): real {
        return ink.metricsFor(`${style.family}|${style.weight}`, style).tightBoundingRect(words).x / ink.weighedAt;
    }

    function metricsFor(font: string, style: QtObject): FontMetrics {
        const made = ink.fonts[font];
        if (made)
            return made;
        const metrics = ink.metrics.createObject(ink, {
            font: Qt.font({
                family: style.family,
                weight: style.weight,
                pixelSize: ink.weighedAt,
                hintingPreference: Font.PreferVerticalHinting
            })
        });
        ink.fonts[font] = metrics;
        return metrics;
    }
}
