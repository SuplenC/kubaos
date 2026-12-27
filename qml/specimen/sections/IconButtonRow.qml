import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// One kind of icon button of `size`, in every state, with its symbol and short label from the
// IconButton page.
K.Split {
    id: line

    property string kind
    property string size
    readonly property var shows: Samples.iconWords(line.kind)

    weights: Samples.columns
    gap: K.Tokens.space.s16
    centred: true

    K.Text {
        text: `${line.kind} ${line.size.toLowerCase()}`
        style: K.Tokens.type.label
        color: K.Tokens.color.on_surface_variant
    }

    Repeater {
        model: Samples.buttonStates.length

        K.IconButton {
            required property int index

            icon: line.shows.icon
            label: line.shows.short
            kind: line.kind
            size: line.size
            preview: index === 1 ? "hovered" : index === 2 ? "pressed" : ""
            focused: index === 3 || index === 4
            signs: index === 4 ? 0 : K.Look.signs
            enabled: index !== 5
        }
    }
}
