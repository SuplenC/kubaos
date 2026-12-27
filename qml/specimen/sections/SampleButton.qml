import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// A label button of `kind` and `size` with its words and symbol from the Button page, in the
// `shownState`th of `Samples.buttonStates`.
K.Button {
    property int shownState: 0
    readonly property var shows: Samples.words(kind)

    text: shows.short
    icon: shows.icon
    trailing: shows.trailing
    preview: shownState === 1 ? "hovered" : shownState === 2 ? "pressed" : ""
    focused: shownState === 3 || shownState === 4
    signs: shownState === 4 ? 0 : K.Look.signs
    enabled: shownState !== 5
}
