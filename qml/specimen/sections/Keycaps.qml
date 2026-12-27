import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Keycaps and key hints" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/keycaps.rs` draws with `kubaos-ui`, box for box.
K.Section {
    id: root

    // The Command menu's footer.
    readonly property var menu: [["↵", "Open"], ["Tab", "Enter app"], ["Ctrl+K", "Actions"]]
    // What a hint does, at its longest.
    readonly property string long: "Open it in a new window beside this one"

    title: "Keycaps and key hints"
    description: "Keys drawn as keys, as tall as a line of body text so they sit inline with it, then what each does."

    K.Stack {
        gap: K.Tokens.space.s16

        K.Row {
            gap: K.Tokens.space.s8
            align: "centre"

            Repeater {
                model: ["Esc", "Tab", "Enter", "↵", "K", "Ctrl", "Backspace", "?", "Print Screen", Samples.translated("Print Screen")]

                K.Keycap {
                    required property string modelData

                    key: modelData
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s4
            align: "centre"

            K.Text {
                text: "Press"
                style: K.Tokens.type.body
            }

            K.Keycap {
                key: "Space"
            }

            K.Text {
                text: "to pick a layout, or"
                style: K.Tokens.type.body
            }

            K.Keycap {
                key: "Del"
            }

            K.Text {
                text: "to drop it."
                style: K.Tokens.type.body
            }
        }

        K.KeyHints {
            text: "↵ Open · Tab Enter app · Ctrl+K Actions"
        }

        K.KeyHints {
            hints: [["Enter", "continue"], ["Ctrl+K", "actions"], ["Esc", "back"]]
        }

        K.KeyHints {
            hints: [["← →", ""], ["+", ""]]
        }

        K.KeyHints {
            hints: []
        }

        K.KeyHints {
            hints: [["Esc", ""]]
        }

        K.KeyHints {
            hints: [["Ctrl+Shift+K", "Actions"]]
        }

        K.KeyHints {
            hints: [["Ctrl+K", "Actions"], ["Esc", "back"]]
        }

        K.KeyHints {
            hints: [["Ctrl+↵", "back"]]
        }

        K.KeyHints {
            hints: [["Ctrl+↵", root.long]]
        }

        K.KeyHints {
            hints: [["Ctrl+↵", Samples.translated(root.long)]]
        }

        K.KeyHints {
            hints: root.menu.concat([["Esc", "Close"]])
        }

        K.KeyHints {
            hints: root.menu.concat([["Ctrl+N", "Next"], ["Ctrl+P", "Previous"], ["Esc", "Close"], ["Ctrl+Shift+K", "Settings"]])
        }

        // In an item of its own, since the page's stack offers every child its whole width as
        // room: the Keycap page's sample room, as the mockup draws it.
        Item {
            implicitWidth: roomed.implicitWidth
            implicitHeight: roomed.implicitHeight

            K.KeyHints {
                id: roomed

                hints: root.menu
                room: 180
            }
        }

        K.Row {
            gap: K.Tokens.space.s32
            align: "centre"

            K.KeyPrompt {
                combination: "Super+Space"
            }

            K.KeyPrompt {
                combination: "Esc"
            }
        }

        K.KeyPrompt {
            combination: "Super+Space"
            pressed: true
        }
    }
}
