pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Stacks and rows" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/stacks.rs` draws with `kubaos-ui`, box for box. The
// Stack, Row, Fill and Gap mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string longSetting: "Wi-Fi, and the networks it has joined before"
    // Each setting's line: its words, and how its parts line up.
    readonly property var settings: [["Wi-Fi", "centre"], ["Wi-Fi", "start"], [section.longSetting, "centre"], [section.longSetting, "start"], [Samples.translated(section.longSetting), "centre"], [Samples.translated(section.longSetting), "start"]]
    readonly property var languages: ["English", "Polish", "Japanese", "German"]

    title: "Stacks and rows"
    description: "Children one above the other at their start and centred; side by side along their top, their middle and their bottom; room that pushes to the far end; one larger step; a hairline between two parts; words that fill a row, long and translated; and rows of none, one, three and four."

    component Panel: Room {
        across: K.Tokens.size.panel
    }

    component Small: K.Button {
        size: "Sm"
    }

    component Updates: Panel {
        id: updates

        property bool centred: false

        K.Stack {
            gap: K.Tokens.space.s8
            centred: updates.centred

            K.Text {
                text: "Updates"
                style: K.Tokens.type.heading
            }

            K.Text {
                text: "KubaOS 0.4 is ready."
                color: K.Tokens.color.on_surface_variant
            }

            Small {
                text: "Install"
            }
        }
    }

    K.Flow {
        gap: K.Tokens.space.s32

        Updates {
        }

        Updates {
            centred: true
        }

        Repeater {
            model: ["start", "centre", "end"]

            Panel {
                id: aligned

                required property string modelData

                K.Row {
                    gap: K.Tokens.space.s8
                    align: aligned.modelData

                    K.Chip {
                        text: "Beta"
                    }

                    Small {
                        text: "Later"
                        kind: "Text"
                    }

                    K.Button {
                        text: "Update"
                    }
                }
            }
        }

        Panel {
            K.Row {
                gap: K.Tokens.space.s8
                align: "centre"

                K.Text {
                    text: "3 updates"
                }

                K.Fill {
                }

                Small {
                    text: "Later"
                    kind: "Text"
                }

                Small {
                    text: "Update all"
                    kind: "Tonal"
                }
            }
        }

        Panel {
            K.Stack {
                K.Text {
                    text: "Battery"
                    style: K.Tokens.type.heading
                }

                K.Gap {
                    space: K.Tokens.space.s16
                }

                K.Text {
                    text: "82%, about 4 hours left. It charges to 80% to last longer."
                    color: K.Tokens.color.on_surface_variant
                }
            }
        }

        Panel {
            K.Stack {
                gap: K.Tokens.space.s12

                K.Row {
                    gap: K.Tokens.space.s8
                    align: "centre"

                    K.Text {
                        text: "Downloads"
                        style: K.Tokens.type.body_strong
                    }

                    K.Fill {
                    }

                    Small {
                        text: "Clear"
                        kind: "Text"
                    }
                }

                K.Divider {
                }

                K.Stack {
                    gap: K.Tokens.space.s4

                    K.Text {
                        text: "kubaos-0.4.iso"
                        maximumLines: 1
                    }

                    K.Text {
                        text: "2.1 GB · done"
                        style: K.Tokens.type.small
                        color: K.Tokens.color.on_surface_variant
                    }
                }
            }
        }

        Repeater {
            model: section.settings

            Panel {
                id: setting

                required property var modelData

                K.Row {
                    gap: K.Tokens.space.s12
                    align: setting.modelData[1]

                    K.Icon {
                        name: "wifi"
                        size: K.Tokens.type.body_strong.icon
                        color: K.Tokens.color.on_surface
                    }

                    K.Stack {
                        fill: true

                        K.Text {
                            text: setting.modelData[0]
                            style: K.Tokens.type.body_strong
                        }
                    }

                    K.Switch {
                        checked: true
                    }
                }
            }
        }

        Repeater {
            model: [0, 1, 3, 4]

            Panel {
                id: chips

                required property int modelData

                K.Row {
                    gap: K.Tokens.space.s8
                    align: "centre"

                    Repeater {
                        model: section.languages.slice(0, chips.modelData)

                        K.Chip {
                            required property string modelData

                            text: modelData
                        }
                    }
                }
            }
        }
    }
}
