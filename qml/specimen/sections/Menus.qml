import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Selects and menus" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/menus.rs` draws with `kubaos-ui`, box for box.
K.Section {
    id: root

    readonly property string action: "Open the folder this download was saved in"
    readonly property string note: "Saved to Downloads, next to the three other copies of the same file you saved this morning."
    readonly property var copyPath: ({
            text: "Copy path",
            icon: "content_paste",
            shortcut: ["Ctrl", "C"]
        })
    readonly property var quit: ({
            text: "Quit",
            icon: "logout",
            danger: true
        })
    readonly property var hold: ({
            text: "Hold to remove",
            icon: "delete",
            held: true
        })
    readonly property var poland: ({
            text: "Poland",
            checkable: true,
            checked: true
        })

    function open(words: string): var {
        return {
            text: words,
            icon: "folder_open",
            shortcut: ["Enter"]
        };
    }

    function choice(name: string, checked: bool): var {
        return {
            text: name,
            checkable: true,
            checked: checked
        };
    }

    title: "Selects and menus"
    description: "A select, shut; a popover, the shell's glass at the control radius, holding words 12 inside or a menu 4 inside; menus of actions, choices and headed groups; and an item alone, resting, under the keyboard, pressed and disabled."

    K.Grid {
        columns: 3
        gap: K.Tokens.space.s24

        K.Stack {
            fill: true
            gap: K.Tokens.space.s16

            K.Select {
                options: ["Every 5 minutes"]
                currentIndex: 0
            }

            K.Select {
                options: ["Every 5 minutes"]
                currentIndex: 0
                focused: true
            }

            K.Select {
                options: ["Unavailable"]
                currentIndex: 0
                enabled: false
            }
        }

        // The Popover page's: a tray menu, then words.
        MenuCard {
            entries: [root.open("Open"), root.copyPath,
                {
                    separator: true
                }, root.quit]
        }

        Repeater {
            model: ["Saved.", root.note, Samples.translated(root.note)]

            K.Popover {
                required property string modelData

                fixedWidth: K.Tokens.size.menu

                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s4

                    K.Text {
                        text: "Downloads"
                        style: K.Tokens.type.body_strong
                    }

                    K.Text {
                        text: modelData
                        style: K.Tokens.type.small
                        color: K.Tokens.color.on_surface_variant
                    }
                }
            }
        }

        MenuCard {
            current: 0
            entries: [root.open("Open"), root.copyPath,
                {
                    separator: true
                },
                {
                    text: "Pin to the top",
                    icon: "push_pin"
                },
                {
                    text: "Forget",
                    icon: "close",
                    enabled: false
                },
                {
                    separator: true
                }, root.quit]
        }

        MenuCard {
            current: 3
            entries: ["None", "Germany", "Italy", "Poland"].map(name => root.choice(name, name === "Poland"))
        }

        MenuCard {
            current: 1
            entries: [
                {
                    heading: "Audio"
                }, root.choice("English", true), root.choice("Polish", false),
                {
                    separator: true
                },
                {
                    heading: "Subtitles"
                }, root.choice("Off", false), root.choice("English", true)]
        }

        MenuCard {
            current: 0
            entries: [
                {
                    text: "Rename",
                    icon: "draw"
                },
                {
                    text: "Reset now",
                    icon: "restart_alt"
                },
                {
                    text: "Auto reset",
                    icon: "repeat",
                    submenu: true
                },
                {
                    text: "History",
                    icon: "history"
                },
                {
                    separator: true
                }, root.hold]
        }

        MenuCard {
            entries: [root.quit]
        }

        MenuCard {
            entries: [root.open("Open")]
        }

        MenuCard {
            current: 9
            maxHeight: K.Tokens.size.control_sm * 8
            entries: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"].map(name => root.choice(name, name === "October"))
        }

        MenuCard {
            entries: [
                {
                    text: "Open",
                    icon: "folder_open"
                },
                {
                    text: "Copy path",
                    icon: "content_paste"
                }
            ]
        }

        // A value of its own at the words' end: a counter's Auto reset.
        MenuCard {
            current: 1
            entries: [root.choice("Never", false), Object.assign({
                    value: "10"
                }, root.choice("When it reaches", true))]
        }

        Repeater {
            model: ["Open", root.action, Samples.translated(root.action)]

            MenuCard {
                required property string modelData

                current: 0
                entries: [root.open(modelData), root.copyPath]
            }
        }

        // An item alone, in the room a menu gives it.
        Repeater {
            model: [
                {
                    entry: root.copyPath
                },
                {
                    entry: root.copyPath,
                    enabled: false
                },
                {
                    entry: root.poland
                },
                {
                    entry: root.poland,
                    enabled: false
                },
                {
                    entry: root.choice("Italy", false)
                },
                {
                    entry: root.quit
                },
                {
                    entry: root.quit,
                    enabled: false
                },
                {
                    entry: root.hold
                },
                {
                    entry: root.hold,
                    reach: 0.4,
                    lit: true
                },
                {
                    entry: Object.assign({
                        picture: Samples.picture(K.Tokens.color.primary, K.Tokens.color.cold)
                    }, root.choice("Spotify", true))
                },
                {
                    entry: Object.assign({
                        initial: true
                    }, root.choice("mpv", false))
                },
                {
                    entry: {
                        text: "VPN Connections",
                        submenu: true
                    }
                },
                {
                    entry: root.copyPath,
                    lit: true
                },
                {
                    entry: root.copyPath,
                    lit: true,
                    preview: "pressed"
                },
                {
                    entry: root.poland,
                    lit: true
                },
                {
                    entry: root.poland,
                    lit: true,
                    preview: "pressed"
                },
                {
                    entry: root.quit,
                    lit: true
                },
                {
                    entry: root.quit,
                    lit: true,
                    preview: "pressed"
                }
            ]

            Item {
                id: alone

                required property var modelData
                readonly property var entry: modelData.entry

                implicitWidth: item.width
                implicitHeight: item.implicitHeight

                K.MenuItem {
                    id: item

                    width: K.Tokens.size.menu - 2 * K.Tokens.space.s4
                    height: implicitHeight
                    text: alone.entry.text
                    icon: alone.entry.icon ?? ""
                    picture: alone.entry.picture ?? ""
                    initial: alone.entry.initial ?? false
                    submenu: alone.entry.submenu ?? false
                    shortcut: alone.entry.shortcut ?? []
                    checkable: alone.entry.checkable ?? false
                    checked: alone.entry.checked ?? false
                    danger: alone.entry.danger ?? false
                    held: alone.entry.held ?? false
                    hold: alone.modelData.reach ?? 0
                    enabled: alone.modelData.enabled ?? true
                    highlighted: alone.modelData.lit ?? false
                    preview: alone.modelData.preview ?? ""

                    Component.onCompleted: relayout()
                }
            }
        }
    }
}
