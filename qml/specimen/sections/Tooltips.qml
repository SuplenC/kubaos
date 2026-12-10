import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Tooltips" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/tooltips.rs` draws with `kubaos-ui`, box for box.
K.Section {
    id: root

    readonly property string name: "Mac accents"
    readonly property string nameLong: "Mac accents on Left Alt, for every layout"
    readonly property string body: "Type accents as a Mac does."
    readonly property string bodyLong: "Type accents as a Mac does: hold Left Alt with the accent's key, then type the letter. Right Alt keeps typing the layout's own third level."
    readonly property string apply: "Apply and keep this wallpaper"
    readonly property string undo: "No undo once the sign shows."
    readonly property string undoLong: "No undo once the sign shows: every app closes, and what isn't saved is lost."

    title: "Tooltips"
    description: "What a control does, on a card of the shell's glass 8 above it while the pointer or the keyboard is on it; drawn here in place: over the chip it explains, a name alone, a name and its key, and their words short, long and translated."

    // Cards one under the other, `[name, body, key]` each.
    component Cards: K.Stack {
        property var cards: []

        gap: K.Tokens.space.s16

        Repeater {
            model: parent.cards

            K.Tooltip {
                required property var modelData

                floating: false
                title: modelData[0]
                body: modelData[1] ?? ""
                combination: modelData[2] ?? ""
            }
        }
    }

    K.Grid {
        columns: 2
        gap: K.Tokens.space.s24

        K.Stack {
            gap: K.Tokens.space.s8

            K.Tooltip {
                floating: false
                title: root.name
                body: root.body

                K.Stack {
                    gap: K.Tokens.space.s8

                    K.KeyHints {
                        hints: [["Left Alt+E", "then"], ["E", "types é"]]
                    }

                    K.KeyHints {
                        hints: [["Left Alt+U", "then"], ["O", "types ö"]]
                    }
                }
            }

            K.Chip {
                text: "Mac accents"
                kind: "Selected"
                icon: "keyboard_option_key"
                pressable: true
            }
        }

        Cards {
            cards: [[root.name], ["Saved"], ["Desktop", "", "2"], ["Full screen", "", "F"], ["Apply", "", "↵"], [root.apply, "", "↵"], [Samples.translated(root.apply), "", "↵"]]
        }

        K.Stack {
            gap: K.Tokens.space.s16

            K.Tooltip {
                floating: false
                title: root.name
                body: root.body
            }

            K.Tooltip {
                floating: false
                title: root.name
                body: root.body

                K.KeyHints {
                    hints: [["Left Alt+E", "then"], ["E", "types é"]]
                }
            }

            Repeater {
                model: [[root.name, root.bodyLong], [root.name, Samples.translated(root.bodyLong)], ["Flatpak", "An app with all it needs, sandboxed from the system."]]

                K.Tooltip {
                    required property var modelData

                    floating: false
                    title: modelData[0]
                    body: modelData[1]
                }
            }
        }

        Cards {
            cards: [[root.nameLong, root.body], [Samples.translated(root.nameLong), root.body], ["Restart, held", root.undo, "R"], ["Restart, held", root.undoLong, "R"], ["Restart, held", Samples.translated(root.undoLong), "R"]]
        }
    }
}
