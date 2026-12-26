pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Headers and sections" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/headers.rs` draws with `kubaos-ui`, box for box. The
// Header and Section mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string longTitle: "Appearance, wallpapers and the colours they bring"
    readonly property string longSubtitle: "Make it yours. It was already pretty, but go on, nobody's judging. Well, the wallpaper is, a little."
    readonly property string longHeading: "Where the colours on every screen come from"
    readonly property string longLine: "Where the colours come from: the wallpaper you have on, a theme of ours, or a colour you pick yourself."
    readonly property string quiet: "Nothing new. Suspiciously quiet."
    readonly property var titles: ["Appearance", section.longTitle, Samples.translated(section.longTitle)]
    // Each part's heading and the line under it.
    readonly property var parts: [["Theme", "Where the colours come from."], [section.longHeading, "Where the colours come from."], [Samples.translated(section.longHeading), "Where the colours come from."], ["Theme", section.longLine], ["Theme", Samples.translated(section.longLine)]]
    readonly property var chips: ["From the wallpaper", "Neon sign", "Rose", "Lagoon", "A colour of your own"]

    title: "Headers and sections"
    description: "A page's header with its subtitle, without one, with the subtitle's line kept empty and with buttons beside it; a titled part of a page with its line and without; their words long and translated; then a page's opening, its header over two parts."

    component Wide: Room {
        across: K.Tokens.size.column
    }

    component Settings: K.IconButton {
        icon: "settings"
        label: "Settings"
        kind: "Text"
        size: "Sm"
    }

    component Clear: K.Button {
        text: "Clear all"
        kind: "Tonal"
        size: "Sm"
    }

    component Beside: K.Header {
        accent: "通知"
        subtitle: "Nothing new. Suspiciously quiet."
        actions: [
            Settings {
            },
            Clear {
            }
        ]
    }

    // A part of a page: chips to pick its colours from, the first picked.
    component Theme: K.Section {
        id: theme

        property var chips: []

        K.Flow {
            gap: K.Tokens.space.s8

            Repeater {
                model: theme.chips

                K.Chip {
                    required property string modelData
                    required property int index

                    text: modelData
                    kind: index === 0 ? "Selected" : "Neutral"
                }
            }
        }
    }

    component Fonts: K.Section {
        title: "Fonts"

        K.List {
            K.ListRow {
                title: "Interface"
                subtitle: "Inter, 14"
                opens: true
            }

            K.ListRow {
                title: "Monospace"
                subtitle: "JetBrains Mono, 13"
                opens: true
            }
        }
    }

    K.Stack {
        fill: true
        gap: K.Tokens.space.s48

        K.Flow {
            gap: K.Tokens.space.s32

            Wide {
                K.Header {
                    accent: "外観"
                    title: "Appearance"
                }
            }

            Wide {
                K.Header {
                    accent: "通知"
                    title: "Notifications"
                    subtitle: ""
                }
            }

            Wide {
                K.Header {
                    accent: "外観"
                    title: "Appearance"
                    subtitle: section.longSubtitle
                }
            }

            Wide {
                K.Header {
                    accent: "外観"
                    title: "Appearance"
                    subtitle: Samples.translated(section.longSubtitle)
                }
            }

            Wide {
                K.Header {
                    accent: "外観"
                    title: "Notifications"
                    subtitle: section.quiet
                }
            }

            Wide {
                Beside {
                    title: "Notifications"
                }
            }

            Wide {
                K.Header {
                    accent: "通知"
                    title: "Notifications"
                    subtitle: ""
                    actions: [
                        Clear {
                        }
                    ]
                }
            }

            Repeater {
                model: section.titles

                Wide {
                    id: titled

                    required property string modelData

                    K.Header {
                        accent: "外観"
                        title: titled.modelData
                        subtitle: "Make it yours."
                    }
                }
            }

            Repeater {
                model: section.titles

                Wide {
                    id: accompanied

                    required property string modelData

                    Beside {
                        title: accompanied.modelData
                    }
                }
            }

            Repeater {
                model: section.parts

                Wide {
                    id: part

                    required property var modelData

                    Theme {
                        title: part.modelData[0]
                        description: part.modelData[1]
                        chips: section.chips.slice(0, 3)
                    }
                }
            }

            Wide {
                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s32

                    K.Header {
                        accent: "外観"
                        title: "Appearance"
                        subtitle: "Make it yours."
                    }

                    Theme {
                        title: "Theme"
                        description: "Where the colours come from."
                        chips: section.chips
                    }

                    Fonts {
                    }
                }
            }
        }

        Room {
            across: 2 * K.Tokens.size.column + K.Tokens.space.s32

            K.Stack {
                fill: true
                gap: K.Tokens.space.s32

                K.Header {
                    accent: "外観"
                    title: "Appearance"
                    subtitle: "Make it yours."
                    actions: [
                        Settings {
                        },
                        Clear {
                        }
                    ]
                }

                Theme {
                    title: "Theme"
                    description: "Where the colours come from."
                    chips: section.chips
                }

                Fonts {
                }
            }
        }
    }
}
