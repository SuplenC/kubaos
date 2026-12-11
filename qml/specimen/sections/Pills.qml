pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Pills" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/pills.rs` draws with `kubaos-ui`, box for box. The
// Pill page's samples (`design/mockups/src/pages/molecules/pill.ts`), with its words.
K.Section {
    id: root

    // A keyboard layout's name, whole.
    readonly property string layout: "Polish (programmer's)"

    title: "Pills"
    description: "The bar's items, flat on its glass: the bar's groups, each resting and pressed; hovered, each with its name in a hint; a lone symbol and one thing in its capsule; every tone in a capsule; then words long and translated, a count, words caught as they change, and a hint under its pill."

    component Label: K.Text {
        style: K.Tokens.type.label
        color: K.Tokens.color.on_surface_variant
    }

    // A symbol and words, as the bar sets them.
    component Glyph: K.Icon {
        size: K.Tokens.icon.s16
    }

    component Words: K.Text {
        style: K.Tokens.type.button_small
    }

    component Recording: K.Pill {
        id: recording

        tone: "recording"

        K.Row {
            gap: K.Tokens.space.s4
            align: "centre"

            Glyph {
                name: "screen_record"
                color: recording.ink
            }

            Words {
                text: "0:42"
                color: recording.ink
            }
        }
    }

    component Status: K.Pill {
        Glyph {
            name: "wifi"
        }

        Glyph {
            name: "volume_up"
        }

        K.Row {
            gap: K.Tokens.space.s4
            align: "centre"

            Glyph {
                name: "battery_full"
            }

            Words {
                text: "87%"
            }
        }
    }

    component Keyboard: K.Pill {
        K.PillWords {
            text: "PL"
        }
    }

    component Bell: K.Pill {
        lone: true

        K.BadgedIcon {
            name: "notifications"
            color: K.Tokens.color.on_surface
            badged: true
            accent: true
        }
    }

    component Groups: K.Row {
        id: groups

        property string preview: ""

        gap: K.Tokens.space.s24
        align: "centre"

        Recording {
            interactive: true
            preview: groups.preview
        }

        Keyboard {
            interactive: true
            preview: groups.preview
        }

        Status {
            interactive: true
            preview: groups.preview
        }

        Bell {
            interactive: true
            preview: groups.preview
        }

        K.Pill {
            lone: true
            interactive: true
            preview: groups.preview

            Glyph {
                name: "notifications"
            }
        }

        // A timer ringing in its own capsule, the stopwatch and an alarm flat beside it.
        K.Pill {
            id: ringing

            interactive: true
            preview: groups.preview

            K.PillCapsule {
                id: timer

                pill: ringing

                Glyph {
                    name: "timer"
                    color: timer.ink
                }

                Words {
                    text: "+0:12"
                    color: timer.ink
                }
            }

            Glyph {
                name: "stopwatch"
            }

            Glyph {
                name: "alarm"
            }
        }
    }

    K.Stack {
        gap: K.Tokens.space.s24

        K.Stack {
            gap: K.Tokens.space.s8

            Label {
                text: "Resting"
            }

            Groups {}
        }

        K.Stack {
            gap: K.Tokens.space.s8

            Label {
                text: "Pressed"
            }

            Groups {
                preview: "pressed"
            }
        }

        K.Stack {
            gap: K.Tokens.space.s40

            Label {
                text: "Hovered"
            }

            // Far enough apart for their hints.
            K.Grid {
                weights: [1, 1, 1, 1]
                gap: K.Tokens.space.s16

                Recording {
                    interactive: true
                    tooltip: "Stop recording"
                    hintAbove: true
                    preview: "hovered"
                }

                Keyboard {
                    interactive: true
                    tooltip: "Keyboard layout"
                    hintAbove: true
                    preview: "hovered"
                }

                Status {
                    interactive: true
                    tooltip: "Wi-Fi Home 5G · Volume 60% · Battery 87%"
                    hintAbove: true
                    preview: "hovered"
                }

                Bell {
                    interactive: true
                    tooltip: "Notifications"
                    hintAbove: true
                    preview: "hovered"
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s8

            Label {
                text: "Tones"
            }

            K.Row {
                gap: K.Tokens.space.s24
                align: "centre"

                K.Pill {
                    id: preview

                    tone: "preview"

                    Words {
                        text: "Preview"
                        color: preview.ink
                    }
                }

                Repeater {
                    model: ["recording", "sharing", "camera"]

                    Recording {
                        required property string modelData

                        tone: modelData
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s8

            Label {
                text: "Words"
            }

            K.Row {
                gap: K.Tokens.space.s24
                align: "centre"

                Repeater {
                    model: [root.layout, Samples.translated(root.layout)]

                    K.Pill {
                        id: named

                        required property string modelData

                        Words {
                            text: named.modelData
                        }
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s8

            Label {
                text: "A count"
            }

            K.Row {
                gap: K.Tokens.space.s24
                align: "centre"

                K.Pill {
                    lone: true

                    K.BadgedIcon {
                        name: "system_update_alt"
                        color: K.Tokens.color.on_surface
                        badged: true
                        count: 3
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s8

            Label {
                text: "Changing"
            }

            K.Row {
                gap: K.Tokens.space.s24
                align: "centre"

                K.Pill {
                    K.PillWords {
                        text: root.layout
                        from: "PL"
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s8

            Label {
                text: "Its hint under it"
            }

            K.Row {
                gap: K.Tokens.space.s24
                align: "centre"

                Bell {
                    interactive: true
                    tooltip: "Notifications"
                    preview: "hovered"
                }
            }
        }
    }
}
