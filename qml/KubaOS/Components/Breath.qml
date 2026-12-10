pragma Singleton

import QtQuick
import KubaOS.Components as K

// How warm every skeleton's glass is, 0 at rest to 1 at its breath's peak: one clock for them all,
// so they breathe together whenever each came, and one animation however many show. It rises over
// `hum` on `standard` and falls back the way it came; it runs only while a bone shows.
QtObject {
    id: root

    // How many bones show and breathe; a `Skeleton` counts itself.
    property int bones: 0
    property real warm: 0
    // Held at rest whatever shows, by a host that waits for the window to be still to take its
    // picture.
    property bool held: false

    // `standard` the way back.
    readonly property var falling: {
        const [x1, y1, x2, y2] = K.Tokens.easing.standard;
        return [1 - x2, 1 - y2, 1 - x1, 1 - y1, 1, 1];
    }

    readonly property SequentialAnimation breathing: SequentialAnimation {
        running: root.bones > 0 && !root.held && !K.Motion.reduced
        loops: Animation.Infinite
        onRunningChanged: {
            if (!running)
                root.warm = 0;
        }

        NumberAnimation {
            target: root
            property: "warm"
            from: 0
            to: 1
            duration: K.Tokens.duration.hum
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        NumberAnimation {
            target: root
            property: "warm"
            from: 1
            to: 0
            duration: K.Tokens.duration.hum
            easing.type: Easing.BezierSpline
            easing.bezierCurve: root.falling
        }
    }
}
