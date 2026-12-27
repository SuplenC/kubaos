import QtQuick
import KubaOS.Components as K

// What comes and goes in a `Pill`'s row: arriving, it fades in as its room opens, and leaving, it
// fades out as its room closes, over `medium` on `standard_decel`. The room is as wide as its
// content times how open it is, rounded up to a device pixel, and the gap beside it closes with it,
// so the pill's width eases and nothing draws over its neighbours. With reduce motion it comes and
// goes at once.
Item {
    id: root

    default property alias content: row.data
    // Whether what it holds is in the row.
    property bool shown: true
    // How far its room is open, 0 to 1.
    property real open: root.shown ? 1 : 0
    // A sample's: held as its change begins, open as it was, so the pill's row reads as changing.
    property bool caught: false
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // How much of the gap beside it has closed: the gap before it, or the one after the row's
    // first.
    readonly property real closed: (root.parent?.gap ?? 0) * (1 - root.open)

    visible: root.open > 0
    implicitWidth: cut.width - root.closed
    implicitHeight: row.implicitHeight

    Behavior on open {
        enabled: !K.Motion.reduced

        NumberAnimation {
            duration: K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_decel
        }
    }

    Item {
        id: cut

        x: root.x > 0 ? -root.closed : 0
        width: K.Look.snapUp(row.implicitWidth * root.open, root.dpr)
        height: root.height
        clip: root.open < 1
        opacity: root.open

        K.Row {
            id: row

            gap: K.Tokens.space.s4
            align: "centre"
            probe: null
        }
    }
}
