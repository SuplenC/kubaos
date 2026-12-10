import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Buttons" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/buttons.rs` draws with `kubaos-ui`, box for box. The
// Button page's samples (`design/mockups/src/pages/atoms/button.ts`), with its words.
K.Section {
    id: section

    // A kind's row at `size` with its short words, as the table names it.
    function kindRow(kind: string, size: string): var {
        const shows = Samples.words(kind);
        return {
            name: `${kind} ${size.toLowerCase()}`,
            kind,
            size,
            colour: "Accent",
            text: shows.short,
            icon: shows.icon,
            trailing: shows.trailing
        };
    }

    // A row in a colour other than the accent, as the table names it.
    function colouredRow(row: var): var {
        return {
            name: `${row.kind} ${row.size.toLowerCase()}, ${row.colour === "Sharing" ? "sharing" : "error"}`,
            kind: row.kind,
            size: row.size,
            colour: row.colour,
            text: row.short,
            icon: row.icon,
            trailing: false
        };
    }

    title: "Buttons"
    description: "Filled, Tonal, Text, Danger, Success and Warning, in small, regular and large, each resting, hovered, pressed, focused, focused with the signs off, and disabled; Tonal and Text in the sharing colour and Text in the error's; their words long and translated; a button holding its alternatives' width, held ones, disclosing ones, and short labels at their least width."

    K.Stack {
        gap: K.Tokens.space.s32

        Repeater {
            model: Samples.sizes

            ButtonTable {
                required property string modelData

                title: Samples.sizeName(modelData, K.ButtonMetrics)
                rows: Samples.kinds.map(kind => section.kindRow(kind, modelData))
            }
        }

        ButtonTable {
            title: "In colour"
            rows: Samples.coloured.map(row => section.colouredRow(row))
        }

        // Each sample's words short, long and translated, one length a line.
        K.Stack {
            gap: K.Tokens.space.s16

            K.Text {
                text: "Words"
                style: K.Tokens.type.subheading
            }

            Repeater {
                // The page words the error's Text at md only.
                model: Samples.kinds.map(kind => {
                    const shows = Samples.words(kind);
                    return {
                        name: kind,
                        kind,
                        size: "Md",
                        colour: "Accent",
                        short: shows.short,
                        long: shows.long,
                        icon: shows.icon,
                        trailing: shows.trailing
                    };
                }).concat(Samples.coloured.filter(row => row.colour !== "Error" || row.size !== "Sm").map(row => ({
                            name: `${row.kind}, ${row.colour === "Sharing" ? "sharing" : "error"}`,
                            kind: row.kind,
                            size: row.size,
                            colour: row.colour,
                            short: row.short,
                            long: row.long,
                            icon: row.icon,
                            trailing: false
                        })))

                K.Stack {
                    id: lengths

                    required property var modelData

                    gap: K.Tokens.space.s8

                    K.Text {
                        text: lengths.modelData.name
                        style: K.Tokens.type.label
                        color: K.Tokens.color.on_surface_variant
                    }

                    K.Row {
                        gap: K.Tokens.space.s16
                        align: "centre"

                        Repeater {
                            model: [lengths.modelData.short, lengths.modelData.long]

                            K.Button {
                                required property string modelData

                                text: modelData
                                kind: lengths.modelData.kind
                                size: lengths.modelData.size
                                colour: lengths.modelData.colour
                                icon: lengths.modelData.icon
                                trailing: lengths.modelData.trailing
                            }
                        }
                    }

                    K.Button {
                        text: Samples.translated(lengths.modelData.long)
                        kind: lengths.modelData.kind
                        size: lengths.modelData.size
                        colour: lengths.modelData.colour
                        icon: lengths.modelData.icon
                        trailing: lengths.modelData.trailing
                    }
                }
            }
        }

        // The variants: alternatives, held, disclosing, a destroying antagonist beside a quiet one,
        // and short labels at their least width.
        K.Stack {
            gap: K.Tokens.space.s16

            K.Text {
                text: "Variants"
                style: K.Tokens.type.subheading
            }

            K.Stack {
                gap: K.Tokens.space.s8

                K.Text {
                    text: "Holding its alternatives' width"
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                }

                K.Row {
                    gap: K.Tokens.space.s16
                    align: "centre"

                    Repeater {
                        model: ["Show", "Hide"]

                        K.Button {
                            required property string modelData
                            required property int index

                            text: modelData
                            kind: "Text"
                            size: "Sm"
                            alternatives: ["Show", "Hide"]
                            disclosure: true
                            open: index === 1
                        }
                    }
                }
            }

            Repeater {
                // Live, then drawn halfway through their hold.
                model: [-1, 0.5]

                K.Stack {
                    id: heldLine

                    required property real modelData

                    gap: K.Tokens.space.s8

                    K.Text {
                        text: heldLine.modelData < 0 ? "Held" : "Held, halfway"
                        style: K.Tokens.type.label
                        color: K.Tokens.color.on_surface_variant
                    }

                    K.Row {
                        gap: K.Tokens.space.s16
                        align: "centre"

                        Repeater {
                            // A quiet reset, a Tonal step, a Danger one.
                            model: [
                                {
                                    kind: "Text",
                                    text: "Reset",
                                    icon: "restart_alt"
                                },
                                {
                                    kind: "Tonal",
                                    text: "Forget",
                                    icon: "delete"
                                },
                                {
                                    kind: "Danger",
                                    text: "Erase",
                                    icon: "delete"
                                }
                            ]

                            K.Button {
                                required property var modelData

                                text: modelData.text
                                kind: modelData.kind
                                size: "Sm"
                                icon: modelData.icon
                                held: true
                                hold: Math.max(heldLine.modelData, 0)
                            }
                        }
                    }
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                K.Text {
                    text: "Disclosing"
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                }

                K.Row {
                    gap: K.Tokens.space.s16
                    align: "centre"

                    Repeater {
                        model: [false, true]

                        K.Button {
                            required property bool modelData

                            text: "More"
                            kind: "Tonal"
                            size: "Sm"
                            disclosure: true
                            open: modelData
                        }
                    }
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                K.Text {
                    text: "Error beside a quiet one"
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                }

                K.Row {
                    gap: K.Tokens.space.s16
                    align: "centre"

                    K.Button {
                        text: "Close"
                        kind: "Text"
                    }

                    K.Button {
                        text: "Delete"
                        kind: "Text"
                        colour: "Error"
                        icon: "delete"
                    }
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                K.Text {
                    text: "A short label at its least width"
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                }

                K.Row {
                    gap: K.Tokens.space.s16
                    align: "centre"

                    Repeater {
                        model: Samples.sizes.reduce((all, size) => all.concat(["Filled", "Text"].map(kind => ({
                                            kind,
                                            size
                                        }))), [])

                        K.Button {
                            required property var modelData

                            text: "OK"
                            kind: modelData.kind
                            size: modelData.size
                        }
                    }
                }
            }

            K.Stack {
                gap: K.Tokens.space.s8

                K.Text {
                    text: "No icon"
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                }

                K.Button {
                    text: "Authenticate"
                }
            }
        }
    }
}
