import QtQuick
import KubaOS.Components as K

// A part that goes first where its `Backdrop` can't hold everything in its middle, in the middle of
// the width, with the gap after it: Kōbō's sign over its words. `kubaos-ui`'s `layout::gives_way`.
// It stands in a stack with no gap of its own, so the room it frees is its height.
K.Stack {
    id: root

    default property alias part: held.data
    // The space between it and what follows, a spacing token.
    property int after: 0
    // Whether its backdrop has dropped it.
    property bool gone: false
    // Tells it from any other part for the backdrop looking for it.
    readonly property bool givesWay: true

    centred: true
    probe: null
    visible: !root.gone

    K.Stack {
        id: held

        centred: true
        probe: null
    }

    K.Gap {
        space: root.after
    }
}
