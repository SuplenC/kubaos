import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Chips" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/chips.rs` draws with `kubaos-ui`, box for box. The
// Chip page's samples (`design/mockups/src/pages/atoms/chip.ts`), with its words.
K.Section {
    id: section

    // The states a pressable chip is shown in, left to right.
    readonly property var states: ["Resting", "Focused", "Signs off", "Pressed", "Disabled"]
    // Each kind's words, short and long, and its symbol: `chip_words`.
    readonly property var words: ({
            Neutral: ["US", "English (US, international)", "keyboard"],
            Selected: ["Mac accents", "Mac accents on the Option key", "keyboard_option_key"],
            Accent: ["Default", "Recommended for this computer", "star"],
            Cold: ["Demo", "Preview of the next release", "info"],
            Warning: ["Not saved", "2 apps aren't done: Zed, kitty", "warning"],
            Filled: ["Reboot", "Reboot to finish the update", "restart_alt"]
        })
    readonly property var kinds: ["Neutral", "Selected", "Accent", "Cold", "Warning", "Filled"]

    title: "Chips"
    description: "Neutral, Selected, Accent, Cold, Warning and Filled, plain and pressable, each resting, focused, focused with the signs off, pressed and disabled, and the close button in each; with an icon, removable, both, its icon alone and with a tooltip; their words long and translated; a toggling one, off, and a picker's row, one on."

    component Label: K.Text {
        style: K.Tokens.type.label
        color: K.Tokens.color.on_surface_variant
    }

    component Title: K.Text {
        style: K.Tokens.type.subheading
    }

    K.Stack {
        gap: K.Tokens.space.s32

        K.Stack {
            gap: K.Tokens.space.s16

            Title {
                text: "Variants"
            }

            K.Stack {
                gap: K.Tokens.space.s24

                K.Row {
                    gap: K.Tokens.space.s24

                    Repeater {
                        model: section.kinds

                        K.Stack {
                            id: plain

                            required property string modelData

                            gap: K.Tokens.space.s8

                            Label {
                                text: plain.modelData
                            }

                            K.Chip {
                                text: section.words[plain.modelData][0]
                                kind: plain.modelData
                            }
                        }
                    }
                }

                K.Row {
                    gap: K.Tokens.space.s24

                    K.Stack {
                        gap: K.Tokens.space.s8

                        Label {
                            text: "With an icon"
                        }

                        K.Chip {
                            text: "US"
                            icon: "keyboard"
                        }
                    }

                    K.Stack {
                        gap: K.Tokens.space.s8

                        Label {
                            text: "Removable"
                        }

                        K.Chip {
                            text: "US"
                            removable: true
                        }
                    }

                    K.Stack {
                        gap: K.Tokens.space.s8

                        Label {
                            text: "With an icon, removable"
                        }

                        K.Chip {
                            text: "US"
                            icon: "keyboard"
                            removable: true
                        }
                    }

                    K.Stack {
                        gap: K.Tokens.space.s8

                        Label {
                            text: "Its icon alone"
                        }

                        K.Chip {
                            text: "US"
                            icon: "keyboard"
                            iconOnly: true
                        }
                    }

                    K.Stack {
                        gap: K.Tokens.space.s8

                        Label {
                            text: "Pressable, with a tooltip"
                        }

                        K.Chip {
                            text: "5 min"
                            kind: "Selected"
                            pressable: true
                            tooltip: "Five minutes"
                        }
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s16

            Title {
                text: "States"
            }

            K.Split {
                weights: [1, 1, 1, 1, 1, 1]
                gap: K.Tokens.space.s16
                centred: true

                Repeater {
                    model: [""].concat(section.states)

                    Label {
                        required property string modelData

                        text: modelData
                    }
                }

                Repeater {
                    // Every kind pressable, then the close button of a Neutral and a Filled chip.
                    model: section.kinds.map(kind => ({
                                name: kind,
                                kind,
                                close: false
                            })).concat(["Neutral", "Filled"].map(kind => ({
                                name: `${kind}, its close`,
                                kind,
                                close: true
                            }))).reduce((cells, row) => cells.concat([-1, 0, 1, 2, 3, 4].map(state => ({
                                        row,
                                        state
                                    }))), [])

                    Loader {
                        required property var modelData

                        readonly property var row: modelData.row
                        readonly property int shownState: modelData.state

                        sourceComponent: shownState < 0 ? rowName : sample

                        Component {
                            id: rowName

                            Label {
                                text: row.name
                            }
                        }

                        Component {
                            id: sample

                            K.Chip {
                                text: section.words[row.kind][0]
                                kind: row.kind
                                pressable: true
                                removable: row.close
                                focused: !row.close && (shownState === 1 || shownState === 2)
                                preview: !row.close && shownState === 3 ? "pressed" : ""
                                closeFocused: row.close && (shownState === 1 || shownState === 2)
                                closePreview: row.close && shownState === 3 ? "pressed" : ""
                                signs: shownState === 2 ? 0 : K.Look.signs
                                enabled: shownState !== 4
                            }
                        }
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s16

            Title {
                text: "Words"
            }

            K.Stack {
                gap: K.Tokens.space.s16

                Repeater {
                    model: section.kinds

                    K.Stack {
                        id: kindWords

                        required property string modelData
                        readonly property var shows: section.words[modelData]

                        gap: K.Tokens.space.s8

                        Label {
                            text: kindWords.modelData
                        }

                        K.Row {
                            gap: K.Tokens.space.s16

                            Repeater {
                                model: [kindWords.shows[0], kindWords.shows[1], Samples.translated(kindWords.shows[1])]

                                K.Chip {
                                    required property string modelData

                                    text: modelData
                                    kind: kindWords.modelData
                                    icon: kindWords.shows[2]
                                }
                            }
                        }
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s16

            Title {
                text: "Counts and toggling"
            }

            K.Stack {
                gap: K.Tokens.space.s16

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "One"
                    }

                    K.Chip {
                        text: "Default"
                        kind: "Accent"
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "Many"
                    }

                    K.Row {
                        gap: K.Tokens.space.s8

                        Repeater {
                            model: ["US", "Polish", "German (no dead keys)"]

                            K.Chip {
                                required property string modelData

                                text: modelData
                                removable: true
                            }
                        }
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "Toggling, off"
                    }

                    K.Chip {
                        text: "Mac accents"
                        kind: "Selected"
                        pressable: true
                        toggles: true
                        checked: false
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "A picker, one on"
                    }

                    K.Row {
                        gap: K.Tokens.space.s8

                        Repeater {
                            model: ["Live", "Rest", "Hovered", "Pressed", "Focused", "Focused · signs off", "Disabled"]

                            K.Chip {
                                required property int index
                                required property string modelData

                                text: modelData
                                kind: "Selected"
                                pressable: true
                                toggles: true
                                checked: index === 0
                            }
                        }
                    }
                }
            }
        }
    }
}
