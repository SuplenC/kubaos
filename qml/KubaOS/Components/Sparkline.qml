import QtQuick
import KubaOS.Components as K

// The last minute of a reading as a line, filled under it: `kubaos-ui`'s `meter::sparkline`. The
// system monitor's graphs and the bar pill's sparklines. Points are [t, value] pairs, oldest
// first, each as far across as its time is into the span; the newest sits at the right edge. An
// `inline` one is a line of small text tall and a small control wide, for the bar. It paints when a sample comes, its colour or size
// changes, or it shows again; never per frame.
Canvas {
    id: root

    property var points: []
    // A second series over the first, unfilled: upload over download.
    property var second: []
    // The arrays change in place, so this is what a repaint follows.
    property int revision: 0
    // The top of the scale; 0 fits the highest point.
    property real max: 100
    // The time across, in ms.
    property real span: 60000
    property color color: Tokens.color.primary
    property color secondColor: Tokens.color.tertiary
    property bool filled: true
    property bool inline: false
    // Whether it takes the room a `K.Row` or `K.Stack` gives it.
    property bool fillWidth: !root.inline
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The line: the thin stroke, whole device pixels at every scale.
    readonly property real lineWidth: K.Look.thin(root.dpr)
    readonly property var probe: ({
            role: "component",
            name: "Sparkline",
            variant: root.inline ? "inline" : "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitWidth: root.inline ? Tokens.size.control_sm : 0
    implicitHeight: root.inline ? Tokens.type.small.line : Tokens.size.sparkline

    onPointsChanged: requestPaint()
    onRevisionChanged: requestPaint()
    onColorChanged: requestPaint()
    onSecondColorChanged: requestPaint()
    onLineWidthChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onVisibleChanged: if (visible)
        requestPaint()

    function newest(series: var): real {
        return series.length > 0 ? series[series.length - 1][0] : 0;
    }

    function draw(ctx: var, series: var, stroke: color, fill: bool, end: real, top: real): void {
        if (series.length < 2)
            return;
        const x = t => width - (end - t) / span * width;
        const y = v => height - lineWidth / 2 - Math.min(1, Math.max(0, v / top)) * (height - lineWidth);
        const trace = () => {
            ctx.beginPath();
            for (const [t, v] of series)
                ctx.lineTo(x(t), y(v));
        };
        ctx.strokeStyle = String(stroke);
        ctx.fillStyle = String(stroke);
        if (fill) {
            trace();
            ctx.lineTo(x(series[series.length - 1][0]), height);
            ctx.lineTo(x(series[0][0]), height);
            ctx.closePath();
            ctx.globalAlpha = Tokens.opacity.tint;
            ctx.fill();
        }
        trace();
        ctx.globalAlpha = 1;
        ctx.lineWidth = lineWidth;
        ctx.lineJoin = "round";
        ctx.stroke();
    }

    onPaint: {
        const ctx = getContext("2d");
        ctx.reset();
        if (!visible || points.length + second.length < 2)
            return;
        const end = Math.max(newest(points), newest(second));
        let top = max;
        // Fitted, the highest point sits a little under the top, so the line never runs along the
        // graph's edge.
        if (top <= 0) {
            top = 1;
            for (const p of points)
                top = Math.max(top, p[1]);
            for (const p of second)
                top = Math.max(top, p[1]);
            top *= 1.15;
        }
        draw(ctx, points, color, filled, end, top);
        draw(ctx, second, secondColor, false, end, top);
    }
}
