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

            delegate: Notifications {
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

        Notifications {
            count: 8
        }

        Notifications {
            count: 8
            down: 0.5
        }

        Notifications {
            count: 8
            down: 1
        }

        Notifications {
            down: 0.3
        }

        Notifications {
            lit: true
        }

        Notifications {
            lit: true
            signs: 0
        }

        Repeater {
            model: ["Notifications", root.longTitle, Samples.translated(root.longTitle)]

            delegate: Notifications {
                required property string modelData

                title: modelData
            }
        }

        Repeater {
            model: ["Things that wanted you. Rude.", root.longStatus, Samples.translated(root.longStatus)]

            delegate: Notifications {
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

    // A corner of a desktop, the panel's card open on it under its item, at rest.
    component Corner: K.Desk {
        id: corner

        readonly property real dpr: corner.Window.window ? corner.Window.window.devicePixelRatio : 1

        // How far the item that opened the card ends from the desktop's end, and its width: each
        // panel's where its pill stands among the bar's in the mockup.
        property real itemEnd: K.Tokens.size.gap
        property real itemWidth: K.Tokens.size.control_lg
        property alias panel: sheet.content
        // The content mid-swap: how much of it shows, and how far it is slid, a share of the way.
        property alias presence: sheet.presence
        property real shift: 0
        property alias contentWidth: sheet.contentWidth
        property alias contentHeight: sheet.contentHeight
        readonly property alias tallest: sheet.room

        implicitWidth: K.Tokens.size.panel + K.Tokens.space.s64 + K.Tokens.space.s8
        implicitHeight: K.Tokens.size.app_min_height

        Rectangle {
            parent: corner.glass
            z: -1
            anchors.fill: parent
            color: K.Tokens.color.surface_container_highest
        }

        bar: K.Glass {
            width: corner.width
            height: K.Tokens.size.bar
            radius: 0
            flush: true

            Item {
                id: item

                x: corner.width - corner.itemEnd - width
                y: K.Look.centre(parent.height - height, corner.dpr)
                width: corner.itemWidth
                height: K.Tokens.size.bar_row
            }
        }

        K.Sheet {
            id: sheet

            desk: corner
            under: item
            // Shown open, without the motion that opens it.
            shown: true
            progress: 1
            takesFocus: false
            animateSize: false
            shift: corner.shift * sheet.travel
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

    // A body still loading its rows, as skeletons.
    component Loading: K.List {
        id: waiting

        // What a row holds, for the parts its skeleton stands in for.
        required property var standsFor
        property bool tile: false

        Repeater {
            model: 4

            delegate: K.ListRow {
                required property int index
                readonly property var like: waiting.standsFor[index]

                loading: true
                share: 0.5 + 0.1 * index
                title: like.title
                subtitle: like.subtitle ?? ""
                detail: like.detail ?? ""
                icon: like.icon ?? ""
                tile: waiting.tile
            }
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

            Loading {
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

    component Notifications: Corner {
        id: notifications

        itemEnd: K.Tokens.space.s64 + K.Tokens.space.s32 + K.Tokens.space.s8
        itemWidth: K.Tokens.space.s24
        property string shows: "rest"
        property int count: 4
        property string title: "Notifications"
        property string subtitle: "5 new"
        // How far down it is scrolled, as a share of the way.
        property real down: 0
        // Whether the keyboard is on Do not disturb, and how brightly its light burns.
        property bool lit: false
        property real signs: K.Look.signs

        contentWidth: notificationsPage.implicitWidth
        contentHeight: notificationsPage.implicitHeight

        panel: [
            K.PanelPage {
                id: notificationsPage

                anchors.fill: parent
                title: notifications.title
                subtitle: notifications.subtitle
                tallest: notifications.tallest
                least: notifications.tallest
                contentY: K.Look.snap(notifications.down * notificationsPage.travel, notifications.dpr)
                actions: [
                    Item {
                        implicitWidth: dnd.implicitWidth
                        implicitHeight: dnd.implicitHeight

                        Action {
                            id: dnd

                            icon: "dark_mode"
                            label: "Do not disturb"
                            explained: true
                            focused: notifications.lit
                            signs: notifications.signs
                        }

                        K.Tooltip {
                            title: "Do not disturb"
                            body: "Turns on by itself while you share your screen or a window is fullscreen"
                            held: "end"
                            within: notificationsPage
                            shown: notifications.lit
                        }
                    },
                    Action {
                        icon: "clear_all"
                        label: "Clear all"
                    }
                ]

                // The panel's own list, which says nothing of itself, as the shell's is.
                Column {
                    id: sections

                    width: parent.width
                    visible: notifications.shows === "rest"
                    spacing: K.Tokens.space.s8

                    Repeater {
                        model: [
                            {
                                label: "New"
                            },
                            {
                                items: Notes.slack,
                                open: notifications.count > 4
                            },
                            {
                                items: [Notes.build]
                            },
                            {
                                label: "Earlier"
                            },
                            {
                                items: Notes.signal
                            },
                            {
                                items: Notes.kubaos
                            }
                        ]

                        delegate: Loader {
                            id: entry

                            required property var modelData
                            required property int index

                            width: sections.width
                            sourceComponent: entry.modelData.label ? label : group

                            Component {
                                id: label

                                Item {
                                    implicitHeight: words.implicitHeight + (entry.index > 0 ? K.Tokens.space.s8 : 0)

                                    K.Text {
                                        id: words

                                        y: parent.implicitHeight - height
                                        text: entry.modelData.label
                                        style: K.Tokens.type.label
                                        color: K.Tokens.color.on_surface_variant
                                    }
                                }
                            }

                            Component {
                                id: group

                                Group {
                                    items: entry.modelData.items
                                    open: entry.modelData.open ?? false
                                }
                            }
                        }
                    }
                }

                // Nothing at all: one quiet line in the middle of the body's room.
                Item {
                    width: parent.width
                    height: notifications.tallest - K.Tokens.size.control_sm * 4
                    visible: notifications.shows === "empty"

                    K.Text {
                        x: K.Look.centre(parent.width - width, notifications.dpr)
                        y: K.Look.centre(parent.height - height, notifications.dpr)
                        text: "Nothing new."
                        style: K.Tokens.type.body
                        color: K.Tokens.color.on_surface_variant
                    }
                }

                Loading {
                    width: parent.width
                    visible: notifications.shows === "loading"
                    tile: true
                    standsFor: [
                        {
                            title: "Screenshot saved",
                            subtitle: "Pictures · now",
                            icon: "screenshot_region"
                        },
                        {
                            title: "kubaos-0.4.iso downloaded",
                            subtitle: "Firefox · 2 min",
                            icon: "download"
                        },
                        {
                            title: "Battery at 20%",
                            subtitle: "Plug in soon · 5 min",
                            icon: "battery_1_bar"
                        },
                        {
                            title: "Updates installed",
                            subtitle: "Restart to finish · 12 min",
                            icon: "system_update_alt"
                        }
                    ]
                }

                K.ErrorBlock {
                    width: parent.width
                    visible: notifications.shows === "error"
                    message: "The notification daemon stopped answering."
                    hint: "Restart the shell with Super+Shift+R."
                }
            },
            K.IconButton {
                parent: notificationsPage
                z: 2
                x: notificationsPage.width - K.Tokens.space.s16 - width
                y: notificationsPage.height - K.Tokens.space.s16 - height
                icon: "keyboard"
                label: "Keys"
                kind: "Tonal"
                size: "Sm"
                explained: true
                activeFocusOnTab: false
            }
        ]
    }

    component Group: K.NotificationGroup {
        id: group

        delegate: K.NotificationCard {
            required property int index
            readonly property var note: group.items[index] ?? ({})

            appName: note.app ?? ""
            photo: note.photo ?? ""
            when: note.when ?? ""
            count: (group.standing[index] ?? []).length
            unread: note.unread ?? false
            summary: note.summary ?? ""
            body: note.body ?? ""
            mainAction: note.main ?? ""
            otherActions: note.others ?? []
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

            Loading {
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
