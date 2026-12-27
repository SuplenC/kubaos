import QtQuick
import KubaOS.Components as K

// Words that name keys as they go: `kubaos-ui`'s `keycap::sentence`. Each `[Key]` in them is a
// keycap where it stands in the line (`Hold [Super] and drag`), and the lines wrap between words.
// One that names keys sets its lines a keycap and 4 apart, so they are as tall whether they hold a
// key or not and two keys one over the other never touch; one that doesn't is plain wrapped text.
// `plain` takes words as they are, a `[…]` in them words and never a key: words from outside, such
// as a feed's.
K.Layout {
    id: root

    property string text
    property QtObject style: Tokens.type.body
    property color color: Tokens.color.on_surface
    // Its lines are a keycap and 4 apart even where it names no key.
    property bool evenLines: false
    // Its words as they are: a `[…]` in them is words, never a key.
    property bool plain: false

    readonly property var cut: root.plain ? [root.text] : root.text.split(/\[([^\]]+)\]/)
    readonly property bool keyed: root.evenLines || root.cut.length > 1
    // Its words, each with the space after it, and its keys.
    readonly property var runs: root.keyed ? root.cut.reduce((all, part, at) => all.concat(at % 2 === 1 ? [
            {
                key: part
            }
        ] : (part.match(/\S+\s*|\s+/g) ?? []).map(word => ({
                    word: word
                }))), []) : []
    readonly property real line: Tokens.size.keycap + Tokens.space.s4

    fill: root.keyed
    probe: root.keyed ? {
        role: "component",
        name: "Sentence",
        variant: "",
        fixed: {
            width: false,
            height: false,
            holds: true
        }
    } : null

    function arrange(kids: list<Item>): void {
        if (!root.keyed) {
            for (const kid of kids) {
                root.fit(kid, root.room, NaN);
                kid.height = kid.implicitHeight;
                root.implicitWidth = kid.width;
                root.implicitHeight = kid.height;
            }
            return;
        }
        let x = 0;
        let y = 0;
        for (const kid of kids) {
            root.fit(kid, Infinity, NaN);
            kid.height = kid.implicitHeight;
            // Every width is whole device pixels, so a hair over is float error, not a pixel.
            if (x > 0 && x + kid.width > root.width + 1e-3) {
                x = 0;
                y += root.line;
            }
            kid.x = x;
            kid.y = y + K.Look.snap((root.line - kid.height) / 2, root.dpr);
            x += kid.width;
        }
        root.implicitWidth = x;
        root.implicitHeight = y + root.line;
    }

    K.Text {
        visible: !root.keyed
        text: root.keyed ? "" : root.text
        style: root.style
        color: root.color
    }

    Repeater {
        model: root.runs

        Item {
            id: run

            required property var modelData
            readonly property Item shown: run.modelData.key ? cap : word

            implicitWidth: run.shown.implicitWidth
            implicitHeight: run.shown.implicitHeight

            K.Keycap {
                id: cap

                visible: run.shown === cap
                key: run.modelData.key ?? ""
            }

            K.Text {
                id: word

                visible: run.shown === word
                text: run.modelData.word ?? ""
                style: root.style
                color: root.color
            }
        }
    }
}
