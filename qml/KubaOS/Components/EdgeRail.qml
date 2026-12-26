import QtQuick
import KubaOS.Components as K

// The bar's answer to the pointer: one edge light for the whole bar, under the item the pointer is
// on. It lies dim there (`primary` at `opacity.track_lit`, no glow), and while an item that opens a
// card or a menu (`opens`) is pressed it goes to full over `micro`. From nothing it fades in where
// the item is over `short`; from another item, or one it is still leaving, it travels there over
// `short`. An item whose card is open has its `Sheet`'s light, so the bar names no item here for
// it.
//
// Its items say `down` and `opens`, as a `Pill` does; one whose press targets lie inside it says
// `held` too, pressed itself or through one of them.
K.EdgeLight {
    id: root

    // The item the pointer is on, or null.
    property Item under: null
    // What its place is measured along, and the glass's lower edge there.
    required property Item host
    property real foot: root.host.height

    // The item it lies under, kept as it fades out.
    property Item last: null
    // How far it has come from where it last lay, 1 once there.
    property real moved: 1
    property real fromStart: 0
    property real fromEnd: 0

    readonly property real startNow: root.fromStart + (place.start - root.fromStart) * root.moved
    readonly property real endNow: root.fromEnd + (place.end - root.fromEnd) * root.moved

    lit: root.under?.opens === true && (root.under.held ?? root.under.down) ? 1 : 0
    x: K.Look.snap(root.startNow - place.gap, root.dpr)
    y: root.foot - root.height
    width: Math.max(0, K.Look.snap(root.endNow + place.gap, root.dpr) - x)
    opacity: root.under ? 1 : 0
    visible: root.opacity > 0

    // HAZARD: read where it is before `last` changes: its place follows `last` at once.
    onUnderChanged: {
        if (!root.under || root.under === root.last && root.moved === 1)
            return;
        travelling.stop();
        const shown = root.last !== null && root.opacity > 0;
        root.fromStart = root.startNow;
        root.fromEnd = root.endNow;
        root.moved = shown ? 0 : 1;
        root.last = root.under;
        if (shown)
            travelling.start();
    }
    Component.onCompleted: root.last = root.under

    K.EdgeStretch {
        id: place

        item: root.last
        host: root.host
    }

    NumberAnimation {
        id: travelling

        target: root
        property: "moved"
        to: 1
        duration: K.Motion.reduced ? 0 : K.Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard
    }

    Behavior on opacity {
        NumberAnimation {
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    Behavior on lit {
        NumberAnimation {
            duration: K.Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }
}
