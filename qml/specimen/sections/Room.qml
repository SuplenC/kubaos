import QtQuick
import KubaOS.Components as K

// A room `across` wide for one sample, as a mockup page draws it.
Item {
    id: root

    required property real across
    default property alias content: slot.data

    function relayout(): void {
        slot.relayout();
    }

    implicitWidth: root.across
    implicitHeight: slot.implicitHeight

    K.Slot {
        id: slot

        width: root.across
        fill: true
    }
}
