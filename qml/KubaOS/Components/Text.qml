import QtQuick
import KubaOS.Components as K

// Text in a type style: `kubaos-ui`'s `text::text`. Its box is as wide as the words' advances,
// rounded up to a device pixel, and as tall as its lines on the style's line height. Given less
// `room`, it breaks between words, at the same places iced does.
//
// Widths are measured as iced lays text out (`Advances`), so a box is as wide here as there.
Item {
    id: root

    property string text
    property QtObject style: Tokens.type.body
    property color color: Tokens.color.on_surface
    // The widest the text may be laid out; past it, words wrap onto the next line.
    property real room: Infinity
    // How the lines sit across the box: `Text.AlignLeft`, or `Text.AlignHCenter`.
    property int horizontalAlignment: Text.AlignLeft
    // The most lines it takes, 0 for as many as the words need: a window's title, a notification's
    // body. Past them it ends in an ellipsis: one line after the last character that fits, as iced's
    // `text::line`; several after the last whole word that fits with it.
    property int maximumLines: 0
    // The same words as Qt's `StyledText` with runs of them in other colours, as Kotodama lights
    // the characters a query matched; empty for none. `text` is laid out and measured, and the
    // markup drawn in its place while the words keep to one line.
    property string markup: ""
    // Other words it may say instead (Show and Hide): its box is as wide as the widest of them and
    // its own, whichever it says, as `kubaos-ui`'s `text::widest` is. Centre the words in it with
    // `horizontalAlignment`.
    property var alternatives: []
    // Words whose ink its one line is centred for, as the eye reads it centred, rather than by the
    // font's height: its own, or a reading's widest figures, so it stands on one baseline whatever
    // it reads. `baselineOffset` says where that is. Null for iced's own place.
    property var centredFor: null

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Whether the text is shaped and kerned: iced shapes anything but plain ASCII.
    readonly property bool shaped: /[^\x00-\x7f]/.test(root.text)
    // The OpenType features the style turns on: `tnum` for tabular figures.
    readonly property var features: root.style.tabular ? {
        "tnum": 1
    } : {}
    // Each line's words and its width in logical pixels.
    // The words in lines as they wrap in `room`, a word wider than it whole on a line of its own.
    readonly property var wrapped: root.layOut(root.text, root.room, root.style, root.shaped, false)
    // The lines all of the words take, whatever `maximumLines` keeps: such a word runs on from line
    // to line.
    readonly property var laid: root.room > 0 && root.wrapped.some(line => line.width > root.room) ? root.layOut(root.text, root.room, root.style, root.shaped, true) : root.wrapped
    // The lines `maximumLines` cuts: a word is cut at an ellipsis then, rather than run on.
    readonly property var offered: root.maximumLines > 0 ? root.wrapped : root.laid
    readonly property var fitted: root.wholeWords(root.offered)
    readonly property var lines: root.clamped(root.fitted)
    // Whether Qt cuts the words: more lines than `maximumLines` keeps, or one wider than the room
    // or than a box its owner made narrower.
    // HAZARD: wrap and elide only then. Qt wraps a line laid out exactly as wide as its own
    // advance onto a second line now and then, and a kept line count of one drops what moved.
    readonly property bool cut: root.maximumLines > 0 && (root.fitted.length > root.maximumLines || root.fitted.some(line => line.width > Math.min(root.room, root.width + 1e-3)))
    // One line's words, wider than `room`, cut after the last character that fits, or empty: Qt's own
    // elide, left to words only a narrower box cuts, cuts up to a character sooner and keeps the
    // space before the ellipsis.
    readonly property bool crowded: root.maximumLines === 1 && (root.fitted.length > 1 ? root.lines[0].width >= root.room : root.fitted[0].width > root.room)
    readonly property string short: root.crowded ? root.fit(root.lines[0].text, root.width > 0 ? Math.min(root.room, root.width) : root.room) : ""
    readonly property bool lit: root.markup !== "" && root.lines.length === 1
    readonly property real naturalWidth: root.alternatives.reduce((widest, words) => Math.max(widest, K.Advances.of(root.style, /[^\x00-\x7f]/.test(words), words)), root.lines.reduce((widest, line) => Math.max(widest, line.width), 0))
    readonly property real naturalHeight: root.lines.length * root.style.line
    readonly property var probe: ({
            role: "text",
            // What shows of it: words cut after a whole one are the ones before the cut.
            content: root.fitted === root.offered ? root.text : root.fitted.map(line => line.text).join(" "),
            natural: {
                width: root.naturalWidth,
                height: root.naturalHeight
            }
        })

    implicitWidth: K.Look.snapUp(root.naturalWidth, root.dpr)
    implicitHeight: root.naturalHeight
    baselineOffset: root.centredFor !== null ? K.Ink.baseline(root.style, root.centredFor, root.dpr) : 0

    function advance(words: string): real {
        return K.Advances.of(root.style, root.shaped, words);
    }

    // The longest start of `words`, which don't fit `room` whole, that does, as `width` measures one.
    function longest(words: string, room: real, width: var): string {
        const characters = Array.from(words);
        let fits = 0;
        let over = characters.length;
        while (over - fits > 1) {
            const middle = Math.floor((fits + over) / 2);
            if (width(characters.slice(0, middle).join("")) <= room + 1e-3)
                fits = middle;
            else
                over = middle;
        }
        return characters.slice(0, fits).join("");
    }

    // The longest start of `words`, which don't fit `room` whole, that fits with an ellipsis after it.
    function fit(words: string, room: real): string {
        const cut = start => `${start.replace(/ +$/, "")}…`;
        return cut(root.longest(words, room, start => K.Advances.of(root.style, true, cut(start))));
    }

    // `words` in `StyledText`, its first `kept` characters and the colours of their runs, and an
    // ellipsis after them.
    function cutMarkup(words: string, kept: int): string {
        let left = kept;
        return words.replace(/<[^>]*>|&[a-z]+;|[^<&]/gu, each => each.startsWith("<") || left-- > 0 ? each : "") + "…";
    }

    // `lines`, or where there are more of them than the several `maximumLines` keeps, as many of
    // their words as fit in that many with an ellipsis after the last, never inside one: a comma,
    // a semicolon or a colon left at the cut goes with it. Lines break the same whatever comes
    // after them, so only the last kept one is laid out again, and the ones before it where not
    // one of its words fits. Where no word fits at all it is `lines`, which Qt cuts.
    function wholeWords(lines: var): var {
        const most = root.maximumLines;
        if (most <= 1 || lines.length <= most)
            return lines;
        for (let last = most - 1; last >= 0; last--) {
            const words = lines[last].text.split(" ").filter(word => word !== "");
            for (let kept = words.length; kept > 0; kept--) {
                const text = `${words.slice(0, kept).join(" ").replace(/[,;:]$/, "")}…`;
                const width = root.advance(text);
                if (width <= root.room)
                    return [...lines.slice(0, last),
                        {
                            text,
                            width
                        }
                    ];
            }
        }
        return lines;
    }

    // `lines` cut to `maximumLines`: the last one kept takes every word after it, and each is
    // ellipsised at `room` when drawn.
    function clamped(lines: var): var {
        const most = root.maximumLines;
        if (most <= 0)
            return lines;
        const kept = lines.slice(0, most);
        if (lines.length > most)
            kept[most - 1] = {
                text: lines.slice(most - 1).reduce((words, line, at, rest) => words + line.text + (line.hyphened || at === rest.length - 1 ? "" : " "), ""),
                width: NaN
            };
        // A last line wider than the room, one long word included, is cut at it.
        return kept.map(line => ({
                    text: line.text,
                    width: Math.min(isNaN(line.width) ? root.advance(line.text) : line.width, root.room)
                }));
    }

    // `paragraph` cut where a line may end, as iced and the browser break one: after a space, and
    // after a hyphen between a word and a letter. Qt's regular expressions have no lookbehind.
    function pieces(paragraph: string): var {
        return paragraph.replace(/ /g, " \0").replace(/([^\s-]-)(?=[A-Za-z\u00c0-\u024f])/g, "$1\0").split("\0");
    }

    // `text` in lines no wider than `room`: each line takes words while they fit, and a word wider
    // than the room starts a line of its own, and where `runsOn` goes on in the next, cut after the
    // last character that fits. A paragraph that fits is one line, measured once: no part of a line
    // is wider than the whole. A line is `hyphened` where it ends after a hyphen or inside a word,
    // so no space follows it.
    function layOut(text: string, room: real, style: QtObject, shaped: bool, runsOn: bool): var {
        const lines = [];
        for (const paragraph of text.split("\n")) {
            const whole = K.Advances.of(style, shaped, paragraph);
            if (whole <= room) {
                lines.push({
                    text: paragraph,
                    width: whole
                });
                continue;
            }
            let line = "";
            for (const word of root.pieces(paragraph)) {
                const longer = line + word;
                if (line !== "" && K.Advances.of(style, shaped, longer.replace(/ $/, "")) > room) {
                    const full = line.replace(/ $/, "");
                    lines.push({
                        text: full,
                        width: K.Advances.of(style, shaped, full),
                        hyphened: full === line
                    });
                    line = word;
                } else {
                    line = longer;
                }
                while (runsOn && line !== "" && K.Advances.of(style, shaped, line.replace(/ $/, "")) > room) {
                    const start = root.longest(line, room, kept => K.Advances.of(style, shaped, kept)) || Array.from(line)[0];
                    if (start === line)
                        break;
                    lines.push({
                        text: start,
                        width: K.Advances.of(style, shaped, start),
                        hyphened: true
                    });
                    line = line.slice(start.length);
                }
            }
            lines.push({
                text: line,
                width: K.Advances.of(style, shaped, line)
            });
        }
        return lines;
    }

    Text {
        readonly property bool elided: root.cut && root.short === ""
        // An ellipsis is shaped, and the words before it with it.
        readonly property bool shaped: root.shaped || root.short !== ""

        y: K.Advances.drop(root.style, root.dpr, root.centredFor !== null ? root.baselineOffset : NaN)
        width: root.width
        height: root.height
        text: root.lit ? (root.short !== "" ? root.cutMarkup(root.markup, Array.from(root.short).length - 1) : root.markup) : root.short !== "" ? root.short : root.lines.map(line => line.text).join("\n")
        textFormat: root.lit ? Text.StyledText : Text.PlainText
        color: root.color
        horizontalAlignment: root.horizontalAlignment
        // The lines laid out above already fit the room, but for the last kept of words cut at a
        // character, which Qt wraps and cuts at the ellipsis where `short` isn't in their place.
        wrapMode: elided ? Text.Wrap : Text.NoWrap
        maximumLineCount: elided ? root.maximumLines : Number.MAX_SAFE_INTEGER
        elide: elided ? Text.ElideRight : Text.ElideNone
        font.family: root.style.family
        font.weight: root.style.weight
        font.pixelSize: root.style.size
        font.kerning: shaped
        // Qt applies font features only to shaped text.
        font.preferShaping: shaped || root.style.tabular
        font.features: root.features
        font.hintingPreference: Font.PreferNoHinting
        // Drawn by the font engine, not as distance fields, which a text that changes every
        // second (the bar's readings) pays for on each change: over 30 s of the bar's sysmon and
        // recording ticks, 0.47 CPU s this way against 0.57 with Qt's own rendering (0.44 for the
        // shell's text before it moved here).
        renderType: Text.NativeRendering
        lineHeightMode: Text.FixedHeight
        lineHeight: root.style.line
        verticalAlignment: Text.AlignVCenter
    }
}
