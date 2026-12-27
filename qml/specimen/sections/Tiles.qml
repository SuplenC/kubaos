import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Tiles" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/tiles.rs` draws with `kubaos-ui`, box for box. The
// Tile mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string longTitle: "Wallpaper motion"
    readonly property string longStatus: "Home network 5 GHz, through the living room"
    // Off and on, then each with a detail arrow: icon, title, status, on, arrow.
    readonly property var kinds: [["bluetooth", "Bluetooth", "Off", false, false], ["wifi", "Wi-Fi", "Home 5G", true, false], ["key", "Proxy", "Off", false, true], ["keyboard", "Keyboard", "PL · 1 of 2", true, true]]

    title: "Tiles"
    description: "Quick toggles as tall as a two-line row, off and on, with a detail arrow and without: resting, focused, focused with the signs off, pressed and disabled. Then a title alone, the arrow lit and pressed, and their words long and translated."

    // A tile's room: half the control center's body, less half the gap between two.
    readonly property real half: (K.Tokens.size.panel - 2 * K.Tokens.containerPadding(K.Tokens.size.panel) - K.Tokens.space.s8) / 2

    // One of `kinds`, in its room.
    component Kind: Room {
        id: kind

        required property var modelData
        property alias focused: tile.focused
        property alias signs: tile.signs
        property alias preview: tile.preview

        across: section.half

        K.Tile {
            id: tile

            icon: kind.modelData[0]
            title: kind.modelData[1]
            subtitle: kind.modelData[2]
            checked: kind.modelData[3]
            expandable: kind.modelData[4]
        }
    }

    component Sample: Room {
        id: sample

        property alias icon: tile.icon
        property alias title: tile.title
        property alias subtitle: tile.subtitle
        property alias checked: tile.checked
        property alias expandable: tile.expandable
        property alias detailFocused: tile.detailFocused
        property alias detailPreview: tile.detailPreview

        across: section.half

        K.Tile {
            id: tile
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: section.kinds

            Kind {}
        }

        Repeater {
            model: section.kinds

            Kind {
                focused: true
            }
        }

        Repeater {
            model: section.kinds

            Kind {
                focused: true
                signs: 0
            }
        }

        Repeater {
            model: section.kinds

            Kind {
                preview: "pressed"
            }
        }

        Repeater {
            model: section.kinds

            Kind {
                enabled: false
            }
        }

        Sample {
            icon: "dark_mode"
            title: "Dark mode"
            checked: true
        }

        Sample {
            icon: "keyboard"
            title: "Keyboard"
            subtitle: "PL · 1 of 2"
            checked: true
            expandable: true
            detailFocused: true
        }

        Sample {
            icon: "key"
            title: "Proxy"
            subtitle: "Off"
            expandable: true
            detailPreview: "pressed"
        }

        Sample {
            icon: "notifications"
            title: "Do not disturb"
            subtitle: "Off"
        }

        Sample {
            icon: "bluetooth"
            title: "Wi-Fi"
            subtitle: "Off"
        }

        Sample {
            icon: "bluetooth"
            title: section.longTitle
            subtitle: "Off"
        }

        Sample {
            icon: "bluetooth"
            title: Samples.translated(section.longTitle)
            subtitle: "Off"
        }

        Sample {
            icon: "motion_photos_auto"
            title: section.longTitle
            subtitle: "On AC"
            checked: true
        }

        Repeater {
            model: ["Off", section.longStatus, Samples.translated(section.longStatus)]

            Sample {
                id: status

                required property string modelData

                icon: "wifi"
                title: "Wi-Fi"
                subtitle: status.modelData
                checked: true
            }
        }
    }
}
