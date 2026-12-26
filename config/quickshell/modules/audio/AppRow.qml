import QtQuick
import KubaOS.Components as K

// One app in the Audio panel's Apps card: its tile, its name over its device (an inline Select,
// "Default" while it follows its side's), centred on the tile, then its level across, its icon
// muting it. `app` is `{ key, name, source, picker, level, muted }`.
K.Stack {
    id: root

    property var app: ({})
    property bool input: false
    // A sample's: the picker lit or drawn open ("lit", "open").
    property string pickerState: ""
    // A sample's: its slider drawn under the pointer.
    property bool pointed: false
    // What its picker's menu's glass blurs, as `Select.behind`.
    property Item behind: null

    signal picked(int index)
    signal moved(real level)
    signal muteToggled

    fill: true
    gap: K.Tokens.space.s8

    K.Row {
        fill: true
        gap: K.Tokens.space.s12
        align: "centre"

        K.IconTile {
            icon: ""
            name: root.app.name ?? ""
            source: root.app.source ?? ""
        }

        K.Stack {
            fill: true

            K.Text {
                text: root.app.name ?? ""
                style: K.Tokens.type.body_strong
                maximumLines: 1
            }

            // The picker, and a sample's menu drawn open over it, upward as near the panel's foot,
            // its options in line with the picker's words.
            Item {
                id: pickerBox

                // The room its row offers, the picker's: a long device's name ends short of it.
                property real room: Infinity

                implicitWidth: picker.implicitWidth
                implicitHeight: picker.implicitHeight

                K.Select {
                    id: picker

                    width: parent.width
                    height: parent.height
                    room: pickerBox.room
                    inline: true
                    options: root.app.picker?.options ?? []
                    icons: root.app.picker?.icons ?? []
                    currentIndex: root.app.picker?.picked ?? 0
                    focused: root.pickerState === "lit" || activeFocus
                    drawn: root.pickerState === "open" ? 1 : -1
                    drawnAt: currentIndex
                    drawnUp: true
                    behind: root.behind
                    onPicked: index => root.picked(index)
                }

                Loader {
                    active: picker.sample
                    sourceComponent: K.Popover {
                        menu: true
                        fixedWidth: K.Tokens.size.menu
                        x: -(K.Tokens.space.s4 + K.Tokens.space.s8 + (picker.hasIcons ? K.Tokens.icon.s16 + K.Tokens.space.s8 : 0))
                        y: -K.Tokens.space.s4 - implicitHeight

                        K.Menu {
                            bare: true
                            picked: picker.currentIndex
                            currentIndex: picker.drawnAt
                            entries: picker.entries
                        }
                    }
                }
            }
        }
    }

    K.Slider {
        size: "Compact"
        icon: root.input ? "mic" : root.app.level <= 0 ? "volume_off" : root.app.level < 0.34 ? "volume_mute" : root.app.level < 0.67 ? "volume_down" : "volume_up"
        value: root.app.level ?? 0
        toggled: root.app.muted ?? false
        toggledIcon: root.input ? "mic_off" : "volume_off"
        toggledWords: qsTr("Muted")
        toggleLabel: qsTr("Mute %1").arg(root.app.name ?? "")
        toggledLabel: qsTr("Unmute %1").arg(root.app.name ?? "")
        preview: root.pointed ? "hovered" : ""
        Accessible.name: root.app.name ?? ""
        onMoved: v => root.moved(v)
        onIconActivated: root.muteToggled()
    }
}
