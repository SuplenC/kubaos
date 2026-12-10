import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// Label buttons in every state under `title`, a row each, in two half tables: `rows` are
// `{ name, kind, size, colour, text, icon, trailing }`.
K.Stack {
    id: table

    property string title
    property var rows: []

    gap: K.Tokens.space.s12

    K.Text {
        text: table.title
        style: K.Tokens.type.subheading
    }

    Repeater {
        model: Samples.halves

        K.Split {
            id: half

            required property var modelData

            weights: Samples.buttonColumns
            gap: K.Tokens.space.s16
            centred: true

            Repeater {
                model: [""].concat(half.modelData.map(state => Samples.buttonStates[state]))

                K.Text {
                    required property string modelData

                    text: modelData
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                }
            }

            Repeater {
                model: table.rows.length * (half.modelData.length + 1)

                Loader {
                    required property int index

                    readonly property var row: table.rows[Math.floor(index / (half.modelData.length + 1))]
                    readonly property int column: index % (half.modelData.length + 1) - 1
                    readonly property int shownState: column < 0 ? -1 : half.modelData[column]

                    sourceComponent: column < 0 ? rowName : sample

                    Component {
                        id: rowName

                        K.Text {
                            text: row.name
                            style: K.Tokens.type.label
                            color: K.Tokens.color.on_surface_variant
                        }
                    }

                    Component {
                        id: sample

                        K.Button {
                            text: row.text
                            kind: row.kind
                            size: row.size
                            colour: row.colour
                            icon: row.icon
                            trailing: row.trailing
                            preview: shownState === 1 ? "hovered" : shownState === 2 ? "pressed" : ""
                            focused: shownState === 3 || shownState === 4
                            signs: shownState === 4 ? 0 : K.Look.signs
                            enabled: shownState !== 5
                        }
                    }
                }
            }
        }
    }
}
