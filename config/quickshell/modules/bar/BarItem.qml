import QtQuick
import KubaOS.Components as K

// An item of the bar: a `Pill` that is there while there is something to show (`wanted`), unless
// the bar has folded it away for want of room (`folded`). Folded it takes no room and is not
// drawn, but is laid out still, so its `implicitWidth` says what it would take back.
K.Pill {
    id: root

    property bool wanted: true
    property bool folded: false
    readonly property bool shows: root.wanted && !root.folded
    // Pressed, or a press target inside it pressed: the bar's edge light under it goes to full for
    // either.
    property bool held: root.down
    // What the pointer is on here, which the bar's edge light lies under, or null.
    property Item pointed: (root.hovered || root.held) && root.shows ? root : null

    visible: root.wanted
    enabled: !root.folded
    interactive: true
    width: root.folded ? 0 : root.implicitWidth
    opacity: root.folded ? 0 : 1
}
