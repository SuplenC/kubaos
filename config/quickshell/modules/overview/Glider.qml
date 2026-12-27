import QtQuick

// A box that glides to where it is wanted: from where it is drawn when `go` is called, over the
// duration and curve given, toward `want` wherever `want` moves meanwhile. Between glides it is
// `want` itself, so it follows the pointer or the part it rides on frame for frame.
QtObject {
    id: root

    property var want: ({
            x: 0,
            y: 0,
            w: 0,
            h: 0
        })
    property var from: null
    property real flight: 1
    readonly property var now: root.from === null || root.flight >= 1 ? root.want : ({
            x: root.from.x + (root.want.x - root.from.x) * root.flight,
            y: root.from.y + (root.want.y - root.from.y) * root.flight,
            w: root.from.w + (root.want.w - root.from.w) * root.flight,
            h: root.from.h + (root.want.h - root.from.h) * root.flight
        })
    readonly property bool running: run.running

    property NumberAnimation run: NumberAnimation {
        target: root
        property: "flight"
        from: 0
        to: 1
        easing.type: Easing.BezierSpline
    }

    // Glides from where it is drawn now, over `duration` ms on `curve`; none puts it there at once.
    function go(duration: int, curve: var): void {
        if (duration <= 0) {
            run.stop();
            root.from = null;
            root.flight = 1;
            return;
        }
        root.from = root.now;
        root.flight = 0;
        run.duration = duration;
        run.easing.bezierCurve = curve;
        run.restart();
    }
}
