import QtQuick
import KubaOS.Components as K
import qs.services

// The counters in the bar: the tally marks alone, while there is a counter. A click
// opens the counters' sheet, which grows down from the bar's corner, or closes it.
QuietItem {
    symbol: "tallymarks"
    label: "Counters"
    called: "the counters"
    wanted: Counters.list.length > 0
    lone: true
    opens: true
    tooltip: "Counters"
    onClicked: Panels.toggle("counters")

    K.Icon {
        name: "tallymarks"
        size: K.Tokens.icon.s16
        color: K.Tokens.color.on_surface_variant
    }
}
