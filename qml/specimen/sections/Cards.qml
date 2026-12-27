import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Cards" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/cards.rs` draws with `kubaos-ui`, box for box. The
// Card mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    // A card's room on a page, a column of text; in a grid of two on one, half the column less
    // half the gap between two; and a pressable sample's.
    readonly property real column: K.Tokens.size.column
    readonly property real half: (section.column - K.Tokens.space.s16) / 2
    readonly property real thumbnail: K.Tokens.size.thumbnail_width
    readonly property string longTitle: "Samsung 990 Pro, the disk KubaOS installs on"
    readonly property string longBody: "Everything on it goes: three partitions, Windows and its recovery partition included, and the files in them."
    // A card to press in every state: focused, how brightly the signs burn (or the scene's),
    // pressed, enabled.
    readonly property var states: [[false, -1, "", true], [true, -1, "", true], [true, 0, "", true], [false, -1, "pressed", true], [false, -1, "", false]]

    title: "Cards"
    description: "A card with a button bar, one to press and one holding a picture; a header and a body at each width; a card to press resting, focused, focused with the signs off, pressed and disabled, with its line and without; its words long and translated; two side by side."

    // What a card holds, 16 apart.
    component Held: K.Stack {
        fill: true
        gap: K.Tokens.space.s16
    }

    component DiskCard: K.Card {
        Held {
            K.CardHeader {
                icon: "hard_drive"
                title: "Samsung 990 Pro"
                subtitle: "2 TB · NVMe · 3 partitions"
            }

            K.Text {
                text: "Everything on it goes: three partitions, Windows included."
            }
        }
    }

    component LogCard: K.Card {
        id: log

        property bool lined: true

        pressable: true

        Held {
            K.CardHeader {
                icon: log.lined ? "terminal" : ""
                title: "Install log"
                subtitle: log.lined ? "312 lines · 2 warnings" : ""
            }
        }
    }

    // The log's card in one of `states`.
    component LogState: Room {
        id: state

        required property var modelData
        property bool lined: true

        across: section.thumbnail

        LogCard {
            lined: state.lined
            focused: state.modelData[0]
            signs: state.modelData[1] < 0 ? K.Look.signs : state.modelData[1]
            preview: state.modelData[2]
            enabled: state.modelData[3]
        }
    }

    K.Stack {
        fill: true
        gap: K.Tokens.space.s48

        K.Flow {
            gap: K.Tokens.space.s24

            Room {
                across: section.column

                K.Card {
                    Held {
                        K.CardHeader {
                            icon: "hard_drive"
                            title: "Disk"
                            subtitle: "2 TB · NVMe · 3 partitions"
                        }

                        K.Text {
                            text: "Everything on it goes."
                        }

                        K.CardActions {
                            protagonists: [
                                K.Button {
                                    text: "Pick another disk"
                                }
                            ]
                        }
                    }
                }
            }

            Room {
                across: section.column

                LogCard {
                }
            }

            Room {
                across: section.half

                K.Card {
                    Held {
                        K.CardHeader {
                            title: "Wallpaper"
                            subtitle: "Shinjuku, night · 3840 × 2400"
                        }

                        K.Media {
                            source: Samples.picture(K.Tokens.color.primary, K.Tokens.color.cold)
                            radius: K.Tokens.radius.row
                        }
                    }
                }
            }

            Room {
                across: section.column

                DiskCard {
                }
            }

            Room {
                across: section.half

                DiskCard {
                }
            }

            Room {
                across: section.thumbnail

                DiskCard {
                }
            }

            Room {
                across: section.half

                LogCard {
                    lined: false
                }
            }

            Room {
                across: section.column

                K.Grid {
                    columns: 2
                    gap: K.Tokens.space.s16
                    level: true

                    DiskCard {
                    }

                    LogCard {
                    }
                }
            }

            Repeater {
                model: section.states

                LogState {
                }
            }

            Repeater {
                model: section.states

                LogState {
                    lined: false
                }
            }

            Repeater {
                model: ["Disk", section.longTitle, Samples.translated(section.longTitle)]

                Room {
                    id: titled

                    required property string modelData

                    across: section.half

                    K.Card {
                        Held {
                            K.CardHeader {
                                icon: "hard_drive"
                                title: titled.modelData
                                subtitle: "2 TB · NVMe"
                            }
                        }
                    }
                }
            }

            Repeater {
                model: ["Everything on it goes.", section.longBody, Samples.translated(section.longBody)]

                Room {
                    id: worded

                    required property string modelData

                    across: section.half

                    K.Card {
                        Held {
                            K.CardHeader {
                                title: "Disk"
                            }

                            K.Text {
                                text: worded.modelData
                            }
                        }
                    }
                }
            }
        }
    }
}
