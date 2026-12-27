pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Grids, splits and flows" section, drawn with `KubaOS.Components`: the
// section `crates/kubaos-specimen/src/pages/components/layouts.rs` draws with `kubaos-ui`, box for
// box. The Grid, Split and Flow mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string longValue: "tuxedo-infinitybook-pro-14-gen9, on the desk by the window"
    readonly property string longChip: "Portuguese (Brazil), with the ABNT2 layout"
    readonly property var languages: ["English (US)", "Italian", "German", "Japanese", "Polish", "French", "Spanish", "Portuguese (Brazil)"]
    readonly property var cards: [["Disk", "Samsung 990 Pro, 2 TB"], ["Encryption", "Encrypted, with your passphrase and your YubiKey"], ["Account", "Kuba"], ["Version", "KubaOS 0.4"]]

    title: "Grids, splits and flows"
    description: "Equal columns of pictures, a short last row and all; cards that end together in their row, then every row as tall; facts by their share of the width, a label a quarter wide centred on its value, long and translated; a list beside its card, filling the height; and chips flowing onto a new line where the next doesn't fit."

    component Wide: Room {
        across: K.Tokens.size.column
    }

    component Pictures: K.Grid {
        id: pictures

        property int count: 0

        columns: 3
        gap: K.Tokens.space.s16

        Repeater {
            model: pictures.count

            K.Media {
                source: Samples.picture(K.Tokens.color.primary, K.Tokens.color.cold)
            }
        }
    }

    component Facts: K.Split {
        id: facts

        property string value: "tuxedo"

        weights: [1, 3]
        gap: K.Tokens.space.s8
        centred: true

        Repeater {
            model: ["Hostname", facts.value, "Kernel", "6.17.0-42", "Uptime", "3 days"]

            K.Text {
                required property string modelData
                required property int index
                readonly property bool labels: index % 2 === 0

                text: modelData
                style: labels ? K.Tokens.type.small : K.Tokens.type.body_strong
                color: labels ? K.Tokens.color.on_surface_variant : K.Tokens.color.on_surface
            }
        }
    }

    component Languages: K.Flow {
        id: flowing

        property var labels: section.languages

        gap: K.Tokens.space.s8

        Repeater {
            model: flowing.labels

            K.Chip {
                required property string modelData
                required property int index

                text: modelData
                kind: index === 0 ? "Selected" : "Neutral"
            }
        }
    }

    K.Stack {
        fill: true
        gap: K.Tokens.space.s48

        K.Flow {
            gap: K.Tokens.space.s32

            Repeater {
                model: [6, 3, 1, 4]

                Wide {
                    id: pictured

                    required property int modelData

                    Pictures {
                        count: pictured.modelData
                    }
                }
            }

            Repeater {
                model: [false, true]

                Wide {
                    id: carded

                    required property bool modelData

                    K.Grid {
                        columns: 2
                        gap: K.Tokens.space.s16
                        uniformRows: carded.modelData

                        Repeater {
                            model: section.cards

                            K.Card {
                                id: card

                                required property var modelData
                                readonly property bool fillHeight: true

                                K.Stack {
                                    fill: true
                                    gap: K.Tokens.space.s16

                                    K.CardHeader {
                                        title: card.modelData[0]
                                    }

                                    K.Text {
                                        text: card.modelData[1]
                                        color: K.Tokens.color.on_surface_variant
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Repeater {
                model: ["tuxedo", section.longValue, Samples.translated(section.longValue)]

                Wide {
                    id: told

                    required property string modelData

                    Facts {
                        value: told.modelData
                    }
                }
            }

            // Half an app's least height, which the split fills.
            Item {
                function relayout(): void {
                    timezone.relayout();
                }

                implicitWidth: K.Tokens.size.column
                implicitHeight: K.Tokens.size.app_min_height / 2

                K.Split {
                    id: timezone

                    anchors.fill: parent
                    weights: [2, 1]
                    gap: K.Tokens.space.s20
                    fillHeight: true

                    K.List {
                        K.ListRow {
                            title: "Warsaw"
                            subtitle: "Europe"
                            checkable: true
                            checked: true
                        }

                        K.ListRow {
                            title: "Tokyo"
                            subtitle: "Asia"
                        }

                        K.ListRow {
                            title: "Lisbon"
                            subtitle: "Europe"
                        }
                    }

                    K.Card {
                        readonly property bool fillHeight: true

                        K.Stack {
                            fill: true
                            gap: K.Tokens.space.s16

                            K.CardHeader {
                                icon: "public"
                                title: "Warsaw"
                                subtitle: "Europe"
                            }
                        }
                    }
                }
            }

            Wide {
                Languages {
                }
            }

            Repeater {
                model: ["English (US)", section.longChip, Samples.translated(section.longChip)]

                Wide {
                    id: first

                    required property string modelData

                    Languages {
                        labels: [first.modelData, ...section.languages.slice(1, 5)]
                    }
                }
            }

            Room {
                across: K.Tokens.size.panel

                Languages {
                }
            }
        }

        Room {
            across: 2 * K.Tokens.size.column + K.Tokens.space.s32

            K.Stack {
                fill: true
                gap: K.Tokens.space.s32

                Pictures {
                    count: 3
                }

                Facts {
                }

                Languages {
                }
            }
        }
    }
}
