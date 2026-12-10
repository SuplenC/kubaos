pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// Another program's words in Pango's markup, in a type style: `kubaos-ui`'s `text::markup`.
// `<b>` is in `body_strong`'s weight and the text's own colour, `<i>` slanted, `<a href>` in
// `cold`, underlined, and the entities are their characters; any other tag shows as written.
//
// Its lines break between words where iced's do, as `Text`'s; each run of a line is drawn on its
// own, since Qt's rich text has no weight between regular and bold but by its slower engine.
Item {
    id: root

    property string words
    property QtObject style: Tokens.type.body
    property color color: Tokens.color.on_surface
    // The widest the words may be laid out; past it, they wrap onto the next line.
    property real room: Infinity

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var runs: root.parse(root.words)
    // Whether the words are shaped, as `Text`'s are: anything but plain ASCII.
    readonly property bool shaped: /[^\x00-\x7f]/.test(root.words)
    // Each line's runs, the words of each and its width in logical pixels.
    readonly property var lines: root.layOut(root.runs, root.room, root.style)
    readonly property real naturalWidth: root.lines.reduce((widest, line) => Math.max(widest, root.widthOf(line)), 0)
    readonly property var probe: ({
            role: "text",
            content: root.runs.map(run => run.text).join(""),
            natural: {
                width: root.naturalWidth,
                height: root.implicitHeight
            }
        })

    implicitWidth: K.Look.snapUp(root.naturalWidth, root.dpr)
    implicitHeight: root.lines.length * root.style.line

    // `words` in runs of one look each: `text`, whether it is `strong`, `slanted` or a `link`, and
    // its `ink`, the innermost tag's that colours it (`strong`, `link`, or nothing).
    function parse(words: string): var {
        const entities = {
            "&lt;": "<",
            "&gt;": ">",
            "&quot;": "\"",
            "&apos;": "'",
            "&amp;": "&"
        };
        const found = [];
        const open = [
            {
                strong: false,
                slanted: false,
                link: false,
                ink: ""
            }
        ];
        const add = written => {
            if (written !== "")
                found.push(Object.assign({
                    text: written.replace(/&(?:lt|gt|quot|apos|amp);/g, entity => entities[entity])
                }, open[open.length - 1]));
        };
        const tags = /<(\/?)([bia])(?:\s+href="[^"]*")?>/g;
        let at = 0;
        for (let tag = tags.exec(words); tag; tag = tags.exec(words)) {
            add(words.slice(at, tag.index));
            at = tag.index + tag[0].length;
            if (tag[1] === "/") {
                if (open.length > 1)
                    open.pop();
                continue;
            }
            const within = Object.assign({}, open[open.length - 1]);
            if (tag[2] === "b") {
                within.strong = true;
                within.ink = "strong";
            } else if (tag[2] === "i") {
                within.slanted = true;
            } else {
                within.link = true;
                within.ink = "link";
            }
            open.push(within);
        }
        add(words.slice(at));
        return found;
    }

    function weigh(run: var): QtObject {
        return run.strong ? Tokens.type.body_strong : root.style;
    }

    function measure(run: var, text: string): real {
        return K.Advances.of(root.weigh(run), root.shaped, text, run.slanted);
    }

    function widthOf(line: var): real {
        return line.reduce((sum, part) => sum + part.width, 0);
    }

    // `line` with `text` in `run`'s look after it, joined to the run before when it is the same.
    function joined(line: var, run: var, text: string): var {
        const last = line[line.length - 1];
        const same = last && last.run === run;
        const all = same ? last.text + text : text;
        return [...(same ? line.slice(0, -1) : line),
            {
                run: run,
                text: all,
                width: root.measure(run, all)
            }
        ];
    }

    // `runs` in lines no wider than `room`, broken at spaces and at the words' own line breaks.
    // `style` is what they are measured in, named so a new one lays them out again.
    function layOut(runs: var, room: real, style: QtObject): var {
        const lines = [];
        let line = [];
        // The spaces since the line's last word, then the word they come before.
        let spaces = [];
        let word = [];
        const extended = (to, parts) => parts.reduce((all, part) => root.joined(all, part.run, part.text), to);
        const place = () => {
            if (word.length === 0)
                return;
            const longer = extended(extended(line, spaces), word);
            if (line.length > 0 && root.widthOf(longer) > room) {
                lines.push(line);
                line = extended([], word);
            } else {
                line = longer;
            }
            spaces = [];
            word = [];
        };
        for (const run of runs) {
            for (const text of run.text.match(/\n| +|[^ \n]+/g) ?? []) {
                const part = {
                    run: run,
                    text: text
                };
                if (text === "\n") {
                    place();
                    lines.push(line);
                    line = [];
                    spaces = [];
                } else if (text[0] === " ") {
                    place();
                    spaces.push(part);
                } else {
                    word.push(part);
                }
            }
        }
        place();
        lines.push(line);
        return lines;
    }

    Repeater {
        model: root.lines

        Row {
            id: drawn

            required property var modelData
            required property int index

            y: drawn.index * root.style.line

            Repeater {
                model: drawn.modelData

                Text {
                    id: part

                    required property var modelData
                    readonly property var run: part.modelData.run
                    readonly property QtObject style: root.weigh(part.run)

                    width: part.modelData.width
                    height: root.style.line
                    text: part.modelData.text
                    textFormat: Text.PlainText
                    color: part.run.ink === "link" ? Tokens.color.cold : part.run.ink === "strong" ? Tokens.color.on_surface : root.color
                    font.family: part.style.family
                    font.weight: part.style.weight
                    font.pixelSize: root.style.size
                    font.italic: part.run.slanted
                    font.underline: part.run.link
                    font.kerning: root.shaped
                    font.preferShaping: root.shaped
                    font.hintingPreference: Font.PreferNoHinting
                    renderType: Text.NativeRendering
                    verticalAlignment: Text.AlignVCenter
                }
            }
        }
    }
}
