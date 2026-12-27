import QtQuick
import KubaOS.Components as K

// `columns` equal columns, `gap` apart both ways, filled row by row: `kubaos-ui`'s `layout::grid`.
// The width is split in device pixels, so every edge lands on one and the columns differ by one
// device pixel at most. A grid takes all the room it is given. `Split` is a grid whose columns
// take their share of `weights`.
//
// A row is as tall as its tallest child, and a child that has `fillHeight` is stretched to it, so
// cards side by side end together. Its padding is inside its box, around the columns.
K.Layout {
    id: root

    property int columns: 1
    // Each column's share of the width: a `Split`'s. Equal columns when empty.
    property list<int> weights: []
    property int gap: 0
    // Each row's cells centred down it, on whole device pixels.
    property bool centred: false
    // Every cell as tall as its row, so cards side by side end together.
    property bool level: false
    // Every row as tall as the tallest row, so cards in two rows end up one size.
    property bool uniformRows: false
    // The rows share the height the grid is given, rather than each taking its own: columns of
    // lists that run to the page's foot.
    property bool fillHeight: false

    readonly property list<int> shares: root.weights.length > 0 ? root.weights : Array(Math.max(root.columns, 1)).fill(1)

    fill: true
    probe: ({
            role: "grid",
            columns: root.shares.length,
            gap: root.gap,
            align: root.centred ? "centre" : "start"
        })

    // The columns' left edges and widths in logical pixels: the width split in whole device pixels,
    // the leftover pixels going one each to the first columns.
    function spans(width: real): var {
        const dpr = root.dpr;
        const weights = root.shares.map(w => Math.max(w, 1));
        const total = Math.max(Math.floor(width * dpr + 1e-3), 0);
        const gap = Math.round(root.gap * dpr);
        const room = Math.max(total - gap * (weights.length - 1), 0);
        const sum = weights.reduce((a, b) => a + b, 0);
        const widths = weights.map(w => Math.floor(room * w / sum));
        let leftover = room - widths.reduce((a, b) => a + b, 0);
        for (let i = 0; i < widths.length && leftover > 0; i += 1, leftover -= 1)
            widths[i] += 1;
        let x = 0;
        return widths.map(w => {
            const span = {
                x: x / dpr,
                width: w / dpr
            };
            x += w + gap;
            return span;
        });
    }

    function arrange(kids: list<Item>): void {
        const dpr = root.dpr;
        const snapUp = v => K.Look.snapUp(v, dpr);
        const spans = root.spans(root.width - root.leftPadding - root.rightPadding);
        const rows = [];
        for (let first = 0; first < kids.length; first += spans.length)
            rows.push(kids.slice(first, first + spans.length));
        const needed = rows.map(cells => snapUp(cells.reduce((tallest, kid, column) => {
            const span = spans[column];
            root.fit(kid, span.width, span.width);
            kid.height = snapUp(kid.implicitHeight);
            kid.x = root.leftPadding + span.x;
            return Math.max(tallest, kid.height);
        }, 0)));
        const gaps = root.gap * Math.max(rows.length - 1, 0);
        const tallest = Math.max(0, ...needed);
        const own = root.uniformRows ? needed.map(() => tallest) : needed;
        const share = K.Look.snap(Math.max(root.height - root.topPadding - root.bottomPadding - gaps, 0) / Math.max(rows.length, 1), dpr);
        const heights = root.fillHeight ? own.map(() => share) : own;
        let y = root.topPadding;
        rows.forEach((cells, row) => {
            const height = heights[row];
            for (const kid of cells) {
                if (root.level || kid.fillHeight === true)
                    kid.height = height;
                kid.y = y + (root.centred ? K.Look.snap((height - kid.height) / 2, dpr) : 0);
            }
            y += height + root.gap;
        });
        root.implicitWidth = 0;
        // What its rows need, whatever height it is given: sharing that out must not ask for it.
        root.implicitHeight = root.topPadding + own.reduce((sum, height) => sum + height, 0) + gaps + root.bottomPadding;
    }

    onHeightChanged: {
        if (root.fillHeight)
            root.schedule();
    }
    onUniformRowsChanged: root.schedule()
    onFillHeightChanged: root.schedule()
}
