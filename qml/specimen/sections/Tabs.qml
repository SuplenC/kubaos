pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Tabs" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/tabs.rs` draws with `kubaos-ui`, box for box. The
// Tabs page's samples (`design/mockups/src/pages/molecules/tabs.ts`), with their words.
K.Section {
    id: section

    readonly property var sections: ["Wi-Fi", "Bluetooth", "Audio", "Keyboard"]
    readonly property var sides: ["Output", "Input", "Options"]
    readonly property var motion: ["Always", "On AC", "Never"]

    // `sample` under its `name`.
    component Labelled: K.Stack {
        property alias name: label.text

        gap: K.Tokens.space.s8

        K.Text {
            id: label

            style: K.Tokens.type.label
            color: K.Tokens.color.on_surface_variant
        }
    }

    // What it holds in a room `roomWidth` wide, `inset` in at the sides.
    component Room: Item {
        id: room

        default property alias content: stack.data
        property int roomWidth: K.Tokens.size.panel
        property int inset: K.Tokens.space.s16

        function relayout(): void {
            stack.relayout();
        }

        implicitWidth: room.roomWidth
        implicitHeight: stack.implicitHeight

        K.Stack {
            id: stack

            x: room.inset
            width: room.roomWidth - 2 * room.inset
            height: implicitHeight
            fill: true
            gap: K.Tokens.space.s16
        }
    }

    title: "Tabs"
    description: "One of a few views or values, picked along a rail of neon in one well: views, with symbols, a setting's segmented control, a choice disabled and the pick disabled, each resting, focused, focused with the signs off, pressed and disabled; filling a panel; what a choice means; words long and translated."

    K.Stack {
        gap: K.Tokens.space.s32

        K.Stack {
            gap: K.Tokens.space.s16

            Repeater {
                model: [
                    {
                        name: "Views",
                        labels: section.sections,
                        picked: 2,
                        next: 3
                    },
                    {
                        name: "With symbols",
                        labels: ["Calls", "Music"],
                        icons: ["call", "music_note"],
                        picked: 1,
                        next: 0
                    },
                    {
                        name: "Segmented control",
                        labels: section.motion,
                        picked: 1,
                        next: 2
                    },
                    {
                        name: "A choice disabled",
                        labels: section.sides,
                        off: [1],
                        picked: 0,
                        next: 2
                    },
                    {
                        name: "The pick disabled",
                        labels: section.sides,
                        off: [1],
                        picked: 1,
                        next: 2
                    }
                ]

                Labelled {
                    id: line

                    required property var modelData

                    name: line.modelData.name

                    K.Flow {
                        gap: K.Tokens.space.s16

                        Repeater {
                            model: 5

                            K.Tabs {
                                id: row

                                required property int index

                                hugs: true
                                labels: line.modelData.labels
                                icons: line.modelData.icons ?? []
                                off: line.modelData.off ?? []
                                currentIndex: line.modelData.picked
                                focused: row.index === 1 || row.index === 2
                                signs: row.index === 2 ? 0 : K.Look.signs
                                held: row.index === 3 ? line.modelData.next : -1
                                enabled: row.index !== 4
                            }
                        }
                    }
                }
            }
        }

        Labelled {
            name: "How many"

            K.Flow {
                gap: K.Tokens.space.s16

                K.Tabs {
                    hugs: true
                    labels: ["Timer", "Alarm"]
                    icons: ["timer", "alarm"]
                }

                K.Tabs {
                    hugs: true
                    labels: ["Calls", "Music"]
                    icons: ["call", "music_note"]
                }

                K.Tabs {
                    hugs: true
                    labels: section.sides
                    off: [1]
                    currentIndex: 2
                }

                K.Tabs {
                    hugs: true
                    labels: section.sections.concat(["Display", "Power"])
                }
            }
        }

        Labelled {
            name: "A choice's words"

            K.Flow {
                gap: K.Tokens.space.s16

                Repeater {
                    model: ["On AC", "Only while plugged in", Samples.translated("Only while plugged in")]

                    K.Tabs {
                        required property string modelData

                        hugs: true
                        labels: [modelData, "Never"]
                    }
                }
            }
        }

        Labelled {
            name: "Filling a panel"

            K.Row {
                gap: K.Tokens.space.s16

                Room {
                    K.Tabs {
                        labels: section.sections
                        currentIndex: 2
                    }

                    K.Tabs {
                        labels: section.motion
                        currentIndex: 1
                    }

                    K.Tabs {
                        labels: section.motion
                        currentIndex: 1
                        lit: true
                    }
                }

                Room {
                    K.Tabs {
                        labels: ["Calls", "Music"]
                        icons: ["call", "music_note"]
                    }

                    K.Tabs {
                        labels: section.sides
                        currentIndex: 1
                    }

                    K.Tabs {
                        labels: ["Calls", "Music"]
                        icons: ["call", "music_note"]
                        currentIndex: -1
                        enabled: false
                    }
                }
            }
        }

        Labelled {
            name: "What a choice means"

            // Under room for the cards that float over them.
            K.Stack {
                gap: K.Tokens.space.s16

                K.Gap {
                    space: K.Tokens.space.s64
                }

                K.Row {
                    gap: K.Tokens.space.s16

                    Repeater {
                        model: 2

                        Room {
                            id: tipped

                            required property int index

                            K.Tabs {
                                labels: ["Calls", "Music"]
                                icons: ["call", "music_note"]
                                tips: ["Your mic works; music sounds flatter.", "The best sound; the mic is off."]
                                tipShown: tipped.index
                            }
                        }
                    }
                }
            }
        }

        Labelled {
            name: "A choice's key"

            K.Stack {
                gap: K.Tokens.space.s16

                K.Gap {
                    space: K.Tokens.space.s64
                }

                Room {
                    K.Tabs {
                        labels: ["Picture", "Desktop", "Lock"]
                        keys: ["1", "2", "3"]
                        currentIndex: 1
                        tipShown: 1
                    }
                }
            }
        }

        Labelled {
            name: "Filling a column"

            Room {
                roomWidth: K.Tokens.size.column
                inset: 0

                K.Tabs {
                    labels: section.motion
                    currentIndex: 1
                }
            }
        }
    }
}
