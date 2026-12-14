import QtQuick
import KubaOS.Components as K

// The selection of a list whose rows don't draw their own: one lit fill behind them, at the rows'
// corner, sliding from the row it was on to the current one. A `ListView`'s `highlight`, with the
// view's `highlightFollowsCurrentItem` false; the rows take only its colours. The rows are in their
// places at once: it alone moves.
Rectangle {
    id: root

    required property ListView view
    // Whether a move of the selection slides; off, it is on the new row at once.
    property bool slides: true

    y: root.view.currentItem?.y ?? 0
    width: root.view.width
    height: root.view.currentItem?.height ?? 0
    radius: K.Look.nested(K.Tokens.radius.content, K.Tokens.space.s8)
    color: K.Tokens.color.secondary_container
    visible: root.view.count > 0

    Behavior on y {
        enabled: root.slides

        NumberAnimation {
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }
}
