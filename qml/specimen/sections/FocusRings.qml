import QtQuick
import KubaOS.Components as K

// The components page's "Focus" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/focus_rings.rs` draws with `kubaos-ui`, box for
// box: the Focus page's samples (`#/foundations/focus`).
K.Section {
    id: section

    // The kinds in the order the Focus page lights them: unfilled first, then filled with a tone.
    readonly property var lit: ["Tonal", "Text", "Filled", "Danger"]
    // The words each kind shows lit, and in the quiet table.
    readonly property var words: ({
            Filled: "Continue",
            Tonal: "Save log",
            Text: "Back",
            Danger: "Erase disk"
        })
    readonly property var quietWords: ({
            Filled: "Save",
            Tonal: "Cancel",
            Text: "Learn more",
            Danger: "Erase disk"
        })
    readonly property var quietKinds: ["Tonal", "Filled", "Text", "Danger"]
    readonly property var four: ["Rest", "Hovered", "Pressed", "Focused"]
    readonly property var tones: ["accent", "cold", "error", "success", "warning", "sharing"]

    title: "Focus"
    description: "Keyboard focus lights a control, a neon line inside its edge and a glow outside; the pointer only fills it a step on."

    K.Stack {
        gap: K.Tokens.space.s32

        Part {
            name: "Hover is quiet, focus is neon"

            K.Split {
                weights: [1, 1, 1, 1, 1]
                gap: K.Tokens.space.s16
                centred: true

                Repeater {
                    model: ["Control"].concat(section.four)

                    K.Text {
                        required property string modelData

                        text: modelData
                        style: K.Tokens.type.label
                        color: K.Tokens.color.on_surface_variant
                    }
                }

                Repeater {
                    model: section.quietKinds.length * (section.four.length + 1)

                    Loader {
                        required property int index

                        readonly property string kind: section.quietKinds[Math.floor(index / (section.four.length + 1))]
                        readonly property int shownState: index % (section.four.length + 1) - 1

                        sourceComponent: shownState < 0 ? kindName : quietButton

                        Component {
                            id: kindName

                            K.Text {
                                text: `${kind} button`
                                style: K.Tokens.type.label
                                color: K.Tokens.color.on_surface_variant
                            }
                        }

                        Component {
                            id: quietButton

                            K.Button {
                                kind: parent.kind
                                text: section.quietWords[parent.kind]
                                preview: parent.shownState === 1 ? "hovered" : parent.shownState === 2 ? "pressed" : ""
                                focused: parent.shownState === 3
                            }
                        }
                    }
                }
            }
        }

        Part {
            name: "One line, inside the edge"

            LitButtons {
            }
        }

        Part {
            name: "Signs off"

            LitButtons {
                signs: 0
            }
        }

        Part {
            name: "The neon takes the tone"

            K.Split {
                weights: [1, 2, 2]
                gap: K.Tokens.space.s16
                centred: true

                Repeater {
                    model: ["Tone", "Signs on", "Signs off"]

                    K.Text {
                        required property string modelData

                        text: modelData
                        style: K.Tokens.type.label
                        color: K.Tokens.color.on_surface_variant
                    }
                }

                Repeater {
                    model: section.tones.length * 3

                    Loader {
                        required property int index

                        readonly property string tone: section.tones[Math.floor(index / 3)]
                        readonly property int column: index % 3

                        sourceComponent: column === 0 ? toneName : tilePair

                        Component {
                            id: toneName

                            K.Text {
                                text: tone
                                style: K.Tokens.type.body_strong
                                color: K.Tokens.color.on_surface
                            }
                        }

                        Component {
                            id: tilePair

                            K.Row {
                                gap: K.Tokens.space.s16

                                Tile {
                                    tone: parent.parent.tone
                                    signs: parent.parent.column === 1 ? K.Look.signs : 0
                                }

                                Tile {
                                    tone: parent.parent.tone
                                    on: true
                                    signs: parent.parent.column === 1 ? K.Look.signs : 0
                                }
                            }
                        }
                    }
                }
            }
        }

        Part {
            name: "Content lights as a tube"

            TextButtons {
            }
        }

        Part {
            name: "Content, signs off"

            TextButtons {
                signs: 0
            }
        }
    }

    // A sample under its name.
    component Part: K.Stack {
        property string name

        gap: K.Tokens.space.s12

        K.Text {
            text: parent.name
            style: K.Tokens.type.subheading
            color: K.Tokens.color.on_surface
        }
    }

    // Each kind of button, lit, with the signs as `signs` has them.
    component LitButtons: K.Row {
        id: litRow

        property real signs: K.Look.signs

        gap: K.Tokens.space.s16
        align: "centre"

        Repeater {
            model: section.lit

            K.Button {
                required property string modelData

                kind: modelData
                text: section.words[modelData]
                focused: true
                signs: litRow.signs
            }
        }
    }

    // A Text button at every size, lit, its label and symbol burning as the tube.
    component TextButtons: K.Row {
        id: textRow

        property real signs: K.Look.signs

        gap: K.Tokens.space.s16
        align: "centre"

        Repeater {
            model: ["Sm", "Md", "Lg"]

            K.Stack {
                required property string modelData

                gap: K.Tokens.space.s8

                K.Text {
                    text: modelData.toLowerCase()
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                }

                K.Button {
                    kind: "Text"
                    size: modelData
                    text: "Back"
                    icon: "arrow_back"
                    focused: true
                    signs: textRow.signs
                }
            }
        }
    }

    // A tile's shape, a symbol lit in `tone`: off is outlined, on is filled with the tone.
    component Tile: Rectangle {
        id: tile

        property string tone: "accent"
        property bool on: false
        property real signs: K.Look.signs

        readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
        readonly property string role: tile.tone === "accent" ? "primary" : tile.tone
        readonly property color ink: !tile.on ? K.Tokens.color.on_surface_variant : tile.tone === "accent" ? K.Tokens.color.on_primary : tile.tone === "cold" ? K.Tokens.color.on_cold : tile.tone === "error" ? K.Tokens.color.on_error : K.Tokens.color.surface

        implicitWidth: K.Tokens.size.control_lg
        implicitHeight: K.Tokens.size.control_lg
        radius: K.Tokens.radius.control
        color: tile.on ? K.Tokens.color[tile.role] : K.Tokens.color.surface_container_highest
        border.width: tile.on ? 0 : K.Look.hairline(tile.dpr)
        border.color: K.Look.alpha(K.Tokens.color.outline_variant, K.Tokens.opacity.outline_soft)

        K.Icon {
            id: glyph

            x: K.Look.snap((tile.width - glyph.size) / 2, glyph.dpr)
            y: K.Look.snap((tile.height - glyph.size) / 2, glyph.dpr)
            name: "wifi"
            size: K.Tokens.type.heading.icon
            color: tile.ink
        }

        K.FocusRing {
            shown: true
            tone: tile.tone
            filled: tile.on
            signs: tile.signs
            controlRadius: K.Tokens.radius.control
        }
    }
}
