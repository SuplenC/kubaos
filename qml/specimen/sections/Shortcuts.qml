import QtQuick
import KubaOS.Components as K

// The components page's "Shortcuts" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/shortcuts.rs` draws with `kubaos-ui`, box for box.
K.Section {
    id: root

    // The wallpaper picker's keys, as its popover lists them.
    readonly property var picker: [
        {
            name: "Browse",
            keys: [["← →", "The picture before or after"], ["↑ ↓", "The floor above or below"]]
        },
        {
            name: "Views",
            keys: [["1", "Picture"], ["2", "Desktop"], ["3", "Lock"], ["F", "Full screen and back"], ["W", "Wake the lock, or let it rest"]]
        },
        {
            name: "Depth",
            keys: [["D", "Depth on or off"]]
        },
        {
            name: "Apply and leave",
            keys: [["↵", "Apply"], ["Esc", "Cancel: the old wallpaper back"], ["?", "These shortcuts"]]
        }
    ]

    title: "Shortcuts"
    description: "Every key a surface takes, grouped by what they do, in a popover over its info button."

    K.Stack {
        gap: K.Tokens.space.s16

        K.Row {
            gap: K.Tokens.space.s16
            align: "centre"

            K.ShortcutsButton {
                groups: root.picker
            }

            K.Tooltip {
                floating: false
                title: "Shortcuts"
                combination: "?"
            }
        }

        K.Shortcuts {
            groups: root.picker
        }

        K.Shortcuts {
            groups: [
                {
                    name: "Browse",
                    keys: [["← →", "The picture before or after"]]
                }
            ]
        }

        K.Shortcuts {
            groups: [
                {
                    name: "Apply and leave",
                    keys: [["Ctrl+Shift+Enter", "Apply to every screen, and keep the old one for the lock"], ["Esc", "Cancel"]]
                }
            ]
        }
    }
}
