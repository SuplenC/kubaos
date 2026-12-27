import QtQuick
import KubaOS.Components as K

// A popup's time left: a thin line in the accent along its foot, from full to nothing over
// `duration` ms while `running`, stopped where it is while `held` or out of view and going on from
// there after.
//
// HAZARD: `remaining` is the line's own, and nothing else may bind to it. It changes every frame a
// popup shows, and what binds to it is worked out again as often: on the card it would be the card.
// The line takes whole device pixels, so it is drawn again only as it loses one.
Rectangle {
    id: root

    // How long the line is while all the time is left.
    property real whole: 0
    property bool running: false
    property bool held: false
    property int duration: 0
    // The share of the time left, 1 to 0; a sample pins it.
    property real remaining: 1

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    signal finished

    // From the whole time again, as for a newer notification taking the card.
    function restart(): void {
        root.remaining = 1;
        if (root.running)
            runDown.restart();
    }

    // design-allow(size): a rounding slack, far under a device pixel, for a whole pixel that comes out a hair short.
    width: Math.floor(root.whole * root.remaining * root.dpr + 1e-3) / root.dpr
    height: K.Look.thin(root.dpr)
    radius: K.Tokens.radius.full
    color: K.Tokens.color.primary

    onRunningChanged: if (!root.running)
        root.remaining = 1

    NumberAnimation {
        id: runDown

        target: root
        property: "remaining"
        from: 1
        to: 0
        duration: root.duration
        running: root.running
        paused: runDown.running && (root.held || !root.visible)
        onFinished: root.finished()
    }
}
