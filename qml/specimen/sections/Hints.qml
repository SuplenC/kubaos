import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Hints" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/hints.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Hints"
    description: "A control's name in a small bubble 8 under it while the pointer or the keyboard is on it: centred, held to its start, or held inside the window at its end; and the bubble alone, its name short, long and translated."

    // Rows 40 apart, so a focused button's hint has room under it.
    K.Stack {
        gap: K.Tokens.space.s40

        K.Row {
            gap: K.Tokens.space.s48

            Repeater {
                model: [["settings", "Settings"], ["volume_up", "Volume"], ["wifi", "Wi-Fi"]]

                K.IconButton {
                    required property var modelData

                    icon: modelData[0]
                    label: modelData[1]
                    kind: "Text"
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s64

            Repeater {
                model: [["Centred", "centre"], ["Held to its start", "start"], ["Held inside the window", "end"]]

                K.Stack {
                    id: placed

                    required property var modelData

                    gap: K.Tokens.space.s8

                    SampleName {
                        text: placed.modelData[0]
                    }

                    K.IconButton {
                        icon: "close"
                        label: Samples.hintName.short
                        kind: "Text"
                        focused: true
                        hintHeld: placed.modelData[1]
                    }
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                SampleName {
                    text: "Two side by side"
                }

                K.Row {
                    gap: K.Tokens.space.s16

                    Repeater {
                        model: ["Settings", Samples.hintName.short]

                        K.IconButton {
                            required property string modelData

                            icon: "close"
                            label: modelData
                            kind: "Text"
                            focused: true
                        }
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s8

            SampleName {
                text: "The bubble alone"
            }

            K.Row {
                gap: K.Tokens.space.s16

                Repeater {
                    model: [Samples.hintName.short, Samples.hintName.long, Samples.translated(Samples.hintName.long)]

                    K.HintBubble {
                        required property string modelData

                        text: modelData
                    }
                }
            }
        }
    }
}
