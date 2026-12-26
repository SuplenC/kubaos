import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Icon buttons" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/icon_buttons.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Icon buttons"
    description: "Circles as tall as the label buttons of each size, in every kind: resting, hovered, pressed, focused, focused with the signs off, and disabled. The label is required: it shows in a hint on hover and while focused. A symbol that morphs, held ones, and each label short, long and translated."

    K.Stack {
        gap: K.Tokens.space.s32

        Repeater {
            model: Samples.sizes

            K.Stack {
                id: iconSize

                required property string modelData

                gap: K.Tokens.space.s12

                K.Text {
                    text: Samples.sizeName(iconSize.modelData, K.ButtonMetrics)
                    style: K.Tokens.type.subheading
                }

                // Rows 40 apart, so a focused button's hint has room under it.
                K.Stack {
                    gap: K.Tokens.space.s40

                    K.Split {
                        weights: Samples.columns
                        gap: K.Tokens.space.s16
                        centred: true

                        StateHeads {
                        }
                    }

                    Repeater {
                        model: Samples.kinds

                        IconButtonRow {
                            required property string modelData

                            kind: modelData
                            size: iconSize.modelData
                        }
                    }
                }
            }
        }

        // Blocks 40 apart, so a focused button's hint has room under it.
        K.Stack {
            gap: K.Tokens.space.s40

            K.Text {
                text: "Variants"
                style: K.Tokens.type.subheading
            }

            K.Stack {
                gap: K.Tokens.space.s8

                SampleName {
                    text: "Every kind"
                }

                K.Row {
                    gap: K.Tokens.space.s48

                    Repeater {
                        model: Samples.kinds

                        K.IconButton {
                            required property string modelData

                            icon: Samples.iconWords(modelData).icon
                            label: Samples.iconWords(modelData).short
                            kind: modelData
                            focused: true
                        }
                    }
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                SampleName {
                    text: "A morphing symbol"
                }

                K.Row {
                    gap: K.Tokens.space.s16

                    K.IconButton {
                        icon: "play_arrow"
                        label: "Play"
                        morph: "play_pause"
                    }

                    K.IconButton {
                        icon: "play_arrow"
                        label: "Pause"
                        morph: "play_pause"
                        on: true
                    }
                }
            }

            // The live one at rest; the one stopped halfway lit, so its hint shows.
            K.Stack {
                gap: K.Tokens.space.s8

                SampleName {
                    text: "Held"
                }

                K.IconButton {
                    icon: "restart_alt"
                    label: "Hold to reset to 10 min"
                    kind: "Text"
                    size: "Sm"
                    held: true
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                SampleName {
                    text: "Held, halfway"
                }

                K.IconButton {
                    icon: "restart_alt"
                    label: "Hold to reset to 10 min"
                    kind: "Text"
                    size: "Sm"
                    held: true
                    hold: 0.5
                    focused: true
                }
            }
        }

        // Each kind's label short, long and translated, in its hint.
        K.Stack {
            gap: K.Tokens.space.s40

            K.Text {
                text: "Words"
                style: K.Tokens.type.subheading
            }

            Repeater {
                model: Samples.kinds

                K.Stack {
                    id: lengths

                    required property string modelData
                    readonly property var shows: Samples.iconWords(modelData)

                    gap: K.Tokens.space.s8

                    SampleName {
                        text: lengths.modelData
                    }

                    K.Stack {
                        gap: K.Tokens.space.s40

                        Repeater {
                            model: [lengths.shows.short, lengths.shows.long, Samples.translated(lengths.shows.long)]

                            K.IconButton {
                                required property string modelData

                                icon: lengths.shows.icon
                                label: modelData
                                kind: lengths.modelData
                                focused: true
                            }
                        }
                    }
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                SampleName {
                    text: "No picture to miss"
                }

                K.IconButton {
                    icon: "more_time"
                    label: "Add five minutes"
                    kind: "Tonal"
                    focused: true
                }
            }
        }
    }
}
