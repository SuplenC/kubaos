pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "notes.js" as Notes
import "../sections/samples.js" as Samples

// The "Shell only" page's panels: the samples of the Sheet and PanelPage page
// (`design/mockups/src/pages/templates/panel-page.ts`), each a card on a corner of a desktop under
// the item that opened it, with the words and the stand-in bodies of its `panels.ts`.
K.Section {
    id: root

    readonly property var processes: [
        {
            title: "firefox",
            subtitle: "2.1 GB",
            detail: "18%"
        },
        {
            title: "rust-analyzer",
            subtitle: "1.4 GB",
            detail: "11%"
        },
        {
            title: "cargo",
            subtitle: "640 MB",
            detail: "9%"
        },
        {
            title: "qs",
            subtitle: "210 MB",
            detail: "2%"
        },
        {
            title: "Hyprland",
            subtitle: "180 MB",
            detail: "1%"
        },
        {
            title: "ghostty",
            subtitle: "120 MB",
            detail: "1%"
        }
    ]
    readonly property var networks: [
        {
            title: "Hoshi 5G",
            subtitle: "Connected · WPA3",
            icon: "wifi",
            checked: true
        },
        {
            title: "Hoshi",
            subtitle: "Secured",
            icon: "wifi_lock"
        },
        {
            title: "Kissa Guest",
            subtitle: "Open",
            icon: "network_wifi_3_bar"
        },
        {
            title: "FRITZ!Box 7590",
            subtitle: "Secured",
            icon: "network_wifi_2_bar"
        },
        {
            title: "DIRECT-roku-112",
            subtitle: "Secured",
            icon: "network_wifi_1_bar"
        }
    ]
    readonly property var states: ["rest", "empty", "loading", "error"]
    readonly property string longTitle: "Notifications from every app that thinks it matters"
    readonly property string longStatus: "Everything that interrupted you while you were busy, kept here so you can ignore it properly."
    readonly property string longMood: "Nothing's on fire yet, but that browser is eating memory like it's paid by the gigabyte."

    title: "Sheet and PanelPage"
    description: "A shell panel's card under its bar item, and the template inside it: the header band with its line, the tabs, and the body, which alone scrolls. The system monitor, the notifications and the control center at rest, with nothing, loading and broken; short, past their room, scrolled; the notifications' words short, long and translated; and the clock, sized to its content."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: root.states

            delegate: System {
                required property string modelData

                shows: modelData
            }
        }

        Repeater {
            model: root.states

            delegate: NotificationsPanel {
                required property string modelData

                shows: modelData
            }
        }

        Repeater {
            model: root.states

            delegate: Control {
                required property string modelData

                shows: modelData
            }
        }

        System {
            count: 2
        }

        System {
            count: 1
        }

        NotificationsPanel {
            opened: [0]
        }

        NotificationsPanel {
            opened: [0]
            down: 0.5
        }

        NotificationsPanel {
            opened: [0]
            down: 1
        }

        NotificationsPanel {
            down: 0.3
        }

        NotificationsPanel {
            lit: true
        }

        NotificationsPanel {
            lit: true
            signs: 0
        }

        Repeater {
            model: ["Notifications", root.longTitle, Samples.translated(root.longTitle)]

            delegate: NotificationsPanel {
                required property string modelData

                title: modelData
            }
        }

        Repeater {
            model: ["Things that wanted you. Rude.", root.longStatus, Samples.translated(root.longStatus)]

            delegate: NotificationsPanel {
                required property string modelData

                subtitle: modelData
            }
        }

        Repeater {
            model: ["Nothing's on fire. Yet.", root.longMood, Samples.translated(root.longMood)]

            delegate: System {
                required property string modelData

                subtitle: modelData
                bare: true
            }
        }

        // Twins mid-swap: one's content gone before the other's shows, and the way it slides off.
        System {
            presence: 0
        }

        System {
            shift: -1
        }

        Clock {
        }
    }

    component Action: K.IconButton {
        kind: "Text"
        size: "Sm"
        activeFocusOnTab: false
    }

    // A reading's line: its name, its bar, its value.
    component Reading: K.Stack {
        id: reading

        required property string name
        required property real share
        required property string value

        fill: true
        gap: K.Tokens.space.s8

        K.Row {
            fill: true
            gap: K.Tokens.space.s8
            align: "centre"

            K.Text {
                text: reading.name
                style: K.Tokens.type.body_strong
            }

            K.Fill {
            }

            K.Text {
                text: reading.value
                style: K.Tokens.type.label_number
                color: K.Tokens.color.on_surface_variant
            }
        }

        K.Meter {
            parts: [
                {
                    value: reading.share,
                    color: K.Tokens.color.primary
                }
            ]
        }
    }

    component System: Corner {
        id: system

        itemEnd: K.Tokens.space.s64 * 2 + K.Tokens.space.s8
        property string shows: "rest"
        property int count: root.processes.length
        property string subtitle: "Nothing's on fire. Yet."
        property bool bare: false

        contentWidth: systemPage.implicitWidth
        contentHeight: systemPage.implicitHeight

        panel: K.PanelPage {
            id: systemPage

            anchors.fill: parent
            title: "System"
            subtitle: system.subtitle
            tallest: system.tallest
            actions: Action {
                visible: !system.bare
                icon: "terminal"
                label: "Open btop"
            }

            K.Stack {
                width: parent.width
                visible: system.shows === "rest"
                fill: true
                gap: K.Tokens.space.s16

                Reading {
                    name: "Processor"
                    share: 0.34
                    value: "34%"
                }

                Reading {
                    name: "Memory"
                    share: 0.61
                    value: "9.8 of 16 GB"
                }

                Reading {
                    name: "Disk"
                    share: 0.82
                    value: "410 of 500 GB"
                }

                K.List {
                    Repeater {
                        model: root.processes.slice(0, system.count)

                        delegate: K.ListRow {
                            required property var modelData

                            title: modelData.title
                            subtitle: modelData.subtitle
                            detail: modelData.detail
                        }
                    }
                }
            }

            K.EmptyState {
                width: parent.width
                visible: system.shows === "empty"
                icon: "memory"
                title: "Nothing to watch"
                body: "No processes worth showing. Suspicious."
            }

            PanelLoading {
                width: parent.width
                visible: system.shows === "loading"
                standsFor: root.processes
            }

            K.ErrorBlock {
                width: parent.width
                visible: system.shows === "error"
                message: "kubaos-sysmon isn't running: the monitor needs it."
                hint: "Start it again: systemctl --user start kubaos-sysmon."
            }
        }
    }

    component Control: Corner {
        id: control

        itemWidth: K.Tokens.space.s64 + K.Tokens.space.s24 + K.Tokens.space.s4
        property string shows: "rest"

        contentWidth: controlPage.implicitWidth
        contentHeight: controlPage.implicitHeight

        panel: K.PanelPage {
            id: controlPage

            anchors.fill: parent
            title: "Control center"
            subtitle: "Knobs for breaking things."
            tallest: control.tallest
            actions: [
                Action {
                    icon: "wallpaper"
                    label: "Wallpaper"
                },
                Action {
                    icon: "power_settings_new"
                    label: "Power"
                }
            ]
            tabs: K.Tabs {
                labels: ["Wi-Fi", "Bluetooth", "Output", "Keyboard"]
                activeFocusOnTab: false
            }

            K.List {
                width: parent.width
                visible: control.shows === "rest"

                Repeater {
                    model: root.networks

                    delegate: K.ListRow {
                        required property var modelData

                        title: modelData.title
                        subtitle: modelData.subtitle
                        icon: modelData.icon
                        tile: true
                        checkable: modelData.checked !== undefined
                        checked: modelData.checked ?? false
                    }
                }
            }

            K.EmptyState {
                width: parent.width
                visible: control.shows === "empty"
                icon: "wifi_off"
                title: "No networks"
                body: "Nothing in range. Very off-grid of you."
            }

            PanelLoading {
                width: parent.width
                visible: control.shows === "loading"
                tile: true
                standsFor: root.networks
            }

            K.ErrorBlock {
                width: parent.width
                visible: control.shows === "error"
                message: "Wi-Fi is off at the hardware switch."
                hint: "Flip it on, then try again."
            }
        }
    }

    component Clock: Corner {
        id: clock

        implicitWidth: K.Tokens.size.panel * 2
        implicitHeight: K.Tokens.size.app_min_height + K.Tokens.space.s64
        itemEnd: (clock.width - clock.itemWidth) / 2
        contentWidth: clockPage.implicitWidth
        contentHeight: clockPage.implicitHeight

        panel: K.PanelPage {
            id: clockPage

            anchors.fill: parent
            title: "Monday, 2 November"
            subtitle: "Time flies. You don't."
            tallest: clock.tallest
            sized: true
            actions: Action {
                icon: "settings"
                label: "Calendar settings"
            }

            K.Calendar {
                month: Samples.month(2026, 11, 1, {}, "2026-11-02")
            }
        }
    }
}
