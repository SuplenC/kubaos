import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Empty states" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/empty_states.rs` draws with `kubaos-ui`, box for box.
// The `EmptyState` mockup page's samples, with its words.
K.Section {
    id: section

    // A panel's body: its width less its padding.
    readonly property real across: K.Tokens.size.panel - 2 * K.Tokens.space.s16
    readonly property string shortTitle: "Nothing here yet"
    readonly property string longTitle: "Nothing here yet: this folder holds no pictures or videos to pick from"
    readonly property string body: "Drop some images or videos in ~/Pictures/Wallpapers."
    readonly property string shortBody: "Drop some images in."
    readonly property string longBody: "Drop some images or videos in ~/Pictures/Wallpapers, or pick another folder above."
    readonly property var folders: [[section.shortTitle, section.body], [section.longTitle, section.body], [Samples.translated(section.longTitle), section.body], [section.shortTitle, section.shortBody], [section.shortTitle, section.longBody], [section.shortTitle, Samples.translated(section.longBody)], [section.shortTitle, section.shortBody, pick], [section.longTitle, section.longBody, pick]]

    title: "Empty states"
    description: "A place with nothing in it, in a column: a symbol, what is missing, what to do, and an action when something fixes it at once; words long and translated, wrapping centred; and a list's own line."

    Component {
        id: turnOn

        K.Button {
            text: "Turn on"
            kind: "Tonal"
        }
    }

    Component {
        id: pick

        K.Button {
            text: "Pick another folder"
            kind: "Tonal"
        }
    }

    component Results: K.EmptyState {
        icon: "search_off"
        title: "No results"
        body: "Nothing matches that. Fewer letters, or check the spelling."
    }

    K.Flow {
        gap: K.Tokens.space.s48

        Room {
            across: K.Tokens.size.column

            K.EmptyState {
                icon: "bluetooth_disabled"
                title: "Bluetooth is off"
                body: "Turn it on to find devices."
                action: turnOn
            }
        }

        Room {
            across: K.Tokens.size.column

            Results {
            }
        }

        Repeater {
            model: section.folders

            Room {
                id: folder

                required property var modelData

                across: K.Tokens.size.column

                K.EmptyState {
                    icon: "wallpaper"
                    title: folder.modelData[0]
                    body: folder.modelData[1]
                    action: folder.modelData[2] ?? null
                }
            }
        }

        Room {
            across: section.across

            Results {
            }
        }

        Room {
            across: section.across

            K.EmptyList {
                text: "No devices found"
            }
        }
    }
}
