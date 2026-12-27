import QtQuick
import KubaOS.Components as K

// The system monitor's panel as the mockups draw it (`design/mockups/src/pages/shell/sysmon-parts.ts`),
// with the shots' stand-in readings: the header with its mood line and btop, a card per reading,
// the busiest processes with a process's details, and the info button in the bottom right
// corner. The shell's own (`config/quickshell/modules/sysmon/SysmonPanel.qml`) is laid out the
// same way.
Corner {
    id: monitor

    // The engine's samples: detailed, or the light ones it opens on, their lines placeholders.
    property bool light: false
    // The CPU's temperature step and the backup disk's.
    property int heat: 0
    property int disk: 1
    // A machine with no GPU and no battery.
    property bool bare: false
    // Btrfs quotas off: the snapshots' size unknown, its info button there.
    property bool quotasOff: false
    // How far down it is scrolled, as a share of the way.
    property real down: 0
    // The process shown, by its row, and the stop it asks about.
    property int picked: -1
    property string confirming: ""
    property string order: "cpu"
    // The cards shown, as under the pointer: "btop", "about" and "quotas".
    property var tips: []
    // kubaos-sysmon not running.
    property bool unavailable: false
    // The picked process's command, in place of its own.
    property string command: ""
    property bool noProcesses: false
    // A short screen: the whole body scrolls.
    property bool short: false

    readonly property var processes: [
        {
            name: "firefox",
            cpu: "38.4%",
            memory: "2.1 GB",
            command: "/usr/lib/firefox/firefox -contentproc -childID 12 -isForBrowser -prefsLen 31000 -prefMapSize 244787",
            facts: "pid 4211 · kuba · Sleeping · 87 threads · since Tue 05:46"
        },
        {
            name: "Hyprland",
            cpu: "12.1%",
            memory: "384 MB",
            command: "Hyprland",
            facts: "pid 1022 · kuba · Running · 14 threads · since Tue 05:41"
        },
        {
            name: "rust-analyzer",
            cpu: "9.7%",
            memory: "1.8 GB",
            command: "/home/kuba/.nix-profile/bin/rust-analyzer",
            facts: "pid 6630 · kuba · Sleeping · 22 threads · since Tue 09:12"
        },
        {
            name: "quickshell",
            cpu: "4.2%",
            memory: "256 MB",
            command: "qs -c kubaos",
            facts: "pid 1130 · kuba · Sleeping · 31 threads · since Tue 05:41"
        },
        {
            name: "ghostty",
            cpu: "1.3%",
            memory: "150 MB",
            command: "ghostty",
            facts: "pid 1388 · kuba · Sleeping · 9 threads · since Tue 05:42"
        }
    ]
    // The rows, busiest first by the order picked.
    readonly property var shown: {
        const all = monitor.processes;
        return monitor.order === "cpu" ? all : [all[0], all[2], all[1], all[3], all[4]];
    }
    readonly property var process: {
        const found = monitor.shown[monitor.picked];
        if (!found)
            return null;
        return monitor.command === "" ? found : Object.assign({}, found, {
            command: monitor.command
        });
    }
    // The CPU's sixteen cores, busy by their share.
    readonly property var cores: [0.42, 0.18, 0.66, 0.08, 0.31, 0.44, 0.12, 0.58, 0.27, 0.09, 0.36, 0.71, 0.22, 0.4, 0.15, 0.52]
    readonly property int worst: Math.max(monitor.heat, monitor.disk)
    // How much of a card's head a placeholder for its reading takes, as the shell's `panel.js` says.
    readonly property real headline: 0.4
    readonly property var columns: [
        {
            title: "Name",
            weight: 2
        },
        {
            title: "CPU",
            weight: 1,
            numeric: true
        },
        {
            title: "Memory",
            weight: 1,
            numeric: true
        }
    ]

    function tint(level: int, fine: color): color {
        return level === 2 ? K.Tokens.color.error : level === 1 ? K.Tokens.color.warning : fine;
    }

    // How much of its column a placeholder's bar takes, as the shell's `panel.js` says.
    function share(index: int, numeric: bool): real {
        const shares = [0.7, 0.45, 0.6, 0.35, 0.55];
        return numeric ? shares[(index + 2) % shares.length] + 0.3 : shares[index % shares.length];
    }

    itemEnd: K.Tokens.space.s64 * 2 + K.Tokens.space.s8
    implicitHeight: monitor.short ? K.Tokens.size.app_min_height + K.Tokens.space.s64 * 2 : K.Tokens.size.app_min_height * 2 + K.Tokens.space.s40
    contentWidth: page.implicitWidth
    contentHeight: monitor.tallest

    panel: [
        K.PanelPage {
            id: page

            anchors.fill: parent
            title: "System"
            subtitle: monitor.worst >= 2 ? "This is fine" : monitor.worst === 1 ? "Breaking a sweat" : "Cool as a cucumber"
            subtitleColor: monitor.tint(monitor.worst, K.Tokens.color.on_surface_variant)
            tallest: monitor.tallest
            least: monitor.tallest
            contentY: K.Look.snap(monitor.down * page.travel, monitor.dpr)
            actions: Item {
                implicitWidth: btop.implicitWidth
                implicitHeight: btop.implicitHeight

                K.IconButton {
                    id: btop

                    icon: "terminal"
                    label: "Open btop"
                    kind: "Text"
                    size: "Sm"
                    explained: true
                    focused: monitor.tips.includes("btop")
                }

                K.Tooltip {
                    title: "Open btop"
                    body: "Every process and sensor, in a terminal."
                    held: "end"
                    within: page
                    shown: monitor.tips.includes("btop")
                }
            }

            K.Stack {
                id: body

                width: parent.width
                fill: true
                gap: K.Tokens.space.s16
                bottomPadding: K.Tokens.size.control_sm + K.Tokens.space.s16

                K.Text {
                    visible: monitor.unavailable
                    text: "kubaos-sysmon isn't running: the monitor needs it"
                    style: K.Tokens.type.small
                    color: K.Tokens.color.error
                }

                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s8

                    Section {
                        icon: "memory"
                        title: "CPU"
                        value: monitor.heat === 2 ? "94%" : "37%"
                        valueColor: monitor.tint(monitor.heat, K.Tokens.color.on_surface)

                        K.Sparkline {
                            points: Array.from({
                                length: 61
                            }, (_, i) => [(3540 + i) * 1000, (monitor.heat === 2 ? 88 : 36) + 8 * Math.sin((3540 + i) / 6)])
                            color: monitor.tint(monitor.heat, K.Tokens.color.primary)
                        }

                        K.Grid {
                            id: cores

                            columns: monitor.cores.length
                            gap: K.Tokens.space.s4

                            Repeater {
                                model: monitor.cores

                                Rectangle {
                                    required property real modelData
                                    readonly property bool fillWidth: true
                                    readonly property real busy: monitor.light ? 0 : monitor.heat === 2 ? Math.min(1, modelData + 0.5) : modelData

                                    implicitHeight: K.Tokens.space.s24
                                    radius: K.Tokens.radius.small
                                    color: K.Look.alpha(K.Tokens.color.surface_container_highest, K.Tokens.opacity.track)

                                    Rectangle {
                                        anchors.bottom: parent.bottom
                                        width: parent.width
                                        height: K.Look.snapUp(parent.height * parent.busy, cores.dpr)
                                        radius: parent.radius
                                        color: K.Tokens.color.primary
                                    }
                                }
                            }
                        }

                        Line {
                            fillWidth: true
                            waiting: monitor.light
                            text: `16 cores · 3.4 GHz · ${monitor.heat === 2 ? 97 : monitor.heat === 1 ? 61 : 48} °C`
                            color: monitor.tint(monitor.heat, K.Tokens.color.on_surface_variant)
                        }
                    }

                    Section {
                        icon: "memory_alt"
                        title: "Memory"
                        value: "71%"

                        K.Meter {
                            parts: [
                                {
                                    value: 0.55,
                                    color: K.Tokens.color.primary
                                },
                                {
                                    value: 0.15,
                                    color: K.Tokens.color.tertiary
                                }
                            ]
                        }

                        Line {
                            text: "17 GB used · 4.6 GB cache of 31 GB"
                        }

                        Line {
                            text: "Swap 1.2 GB of 8.0 GB"
                        }
                    }

                    Section {
                        visible: !monitor.bare
                        icon: "developer_board"
                        title: "GPU"
                        value: "23%"

                        K.Stack {
                            fill: true
                            gap: K.Tokens.space.s4

                            Named {
                                name: "AMD Radeon 780M"
                                reading: ""
                            }

                            K.Meter {
                                parts: [
                                    {
                                        value: 0.23,
                                        color: K.Tokens.color.primary
                                    }
                                ]
                            }

                            Line {
                                text: "VRAM 870 MB of 2.0 GB · 54 °C · 1800 MHz"
                            }
                        }
                    }

                    Section {
                        icon: "swap_vert"
                        title: "Network"
                        value: "↓ 1.2 MB/s  ↑ 82 KB/s"

                        Line {
                            fillWidth: true
                            waiting: monitor.light
                            place: 1
                            text: "wlp1s0 · 192.168.1.42"
                        }
                    }

                    Section {
                        icon: "hard_drive"
                        title: "Disks"
                        value: "R 3.2 MB/s  W 793 KB/s"
                        waiting: monitor.light

                        K.Stack {
                            fill: true
                            gap: K.Tokens.space.s4

                            Named {
                                name: "/"
                                reading: "200 GB free of 932 GB"
                                fine: K.Tokens.color.on_surface_variant
                            }

                            K.Meter {
                                parts: [
                                    {
                                        value: 0.79,
                                        color: K.Tokens.color.primary
                                    }
                                ]
                            }
                        }

                        K.Stack {
                            fill: true
                            gap: K.Tokens.space.s4

                            Named {
                                name: "Backup"
                                reading: monitor.disk === 2 ? "4 GB free of 477 GB" : "48 GB free of 477 GB"
                                fine: K.Tokens.color.on_surface_variant
                                level: monitor.disk
                            }

                            K.Meter {
                                parts: [
                                    {
                                        value: monitor.disk === 2 ? 0.99 : monitor.disk === 1 ? 0.9 : 0.6,
                                        color: monitor.tint(monitor.disk, K.Tokens.color.primary)
                                    }
                                ]
                            }
                        }

                        K.Row {
                            fill: true
                            fixedHeight: monitor.quotasOff ? K.Tokens.size.control_sm : 0
                            gap: K.Tokens.space.s4
                            align: "centre"

                            Line {
                                waiting: monitor.light
                                place: 2
                                text: monitor.quotasOff ? "14 snapshots · size unknown" : "14 snapshots · 6.0 GB"
                            }

                            Item {
                                implicitWidth: quotas.implicitWidth
                                implicitHeight: quotas.implicitHeight
                                visible: monitor.quotasOff && !monitor.light

                                K.IconButton {
                                    id: quotas

                                    icon: "info"
                                    label: "Why the size is unknown"
                                    kind: "Text"
                                    size: "Sm"
                                    explained: true
                                    focused: monitor.tips.includes("quotas")
                                }

                                K.Tooltip {
                                    title: "Snapshot size unknown"
                                    body: "Btrfs counts the space snapshots hold only with its quotas on, and they are off. Turning them on (sudo btrfs quota enable /) makes deleting snapshots slower."
                                    held: "end"
                                    within: page
                                    shown: monitor.tips.includes("quotas")
                                }
                            }
                        }
                    }

                    Section {
                        icon: "bolt"
                        title: "Power"
                        value: monitor.bare ? "" : "64%"

                        K.Meter {
                            visible: !monitor.bare
                            parts: [
                                {
                                    value: 0.64,
                                    color: K.Tokens.color.primary
                                }
                            ]
                        }

                        Line {
                            visible: !monitor.bare
                            text: "Discharging · 11.4 W · 4 h 17 min to empty"
                        }

                        Line {
                            visible: !monitor.bare
                            text: "Health 93% of its design capacity"
                        }

                        Line {
                            visible: monitor.bare
                            text: "No battery: on mains power"
                        }

                        K.Slider {
                            size: "Compact"
                            icon: "balance"
                            icons: ["bedtime", "eco", "balance", "bolt", "rocket_launch"]
                            stops: 5
                            index: 2
                            names: ["Super Saver", "Power Saver", "Balanced", "Performance", "Max Performance"]
                        }
                    }

                    Section {
                        visible: !monitor.bare
                        icon: "mode_fan"
                        title: "Fans"

                        Line {
                            fillWidth: true
                            waiting: monitor.light
                            text: "cpu_fan  2380 rpm"
                        }
                    }
                }

                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s8

                    K.Row {
                        fill: true
                        gap: K.Tokens.space.s8
                        align: "centre"

                        K.Icon {
                            name: "list_alt"
                            size: K.Tokens.type.body_strong.icon
                            color: K.Tokens.color.primary
                        }

                        K.Text {
                            text: "Processes"
                            style: K.Tokens.type.body_strong
                        }

                        K.Fill {
                        }

                        K.Tabs {
                            hugs: true
                            labels: ["CPU", "Memory"]
                            currentIndex: monitor.order === "cpu" ? 0 : 1
                            activeFocusOnTab: false
                        }
                    }

                    Item {
                        id: rows

                        readonly property bool fillWidth: true

                        function relayout(): void {
                            table.width = rows.width;
                            table.relayout();
                            for (let index = 0; index < bars.count; index++)
                                bars.itemAt(index)?.relayout();
                        }

                        implicitHeight: monitor.noProcesses ? table.height + none.height : Math.max(table.height, table.headHeight + bars.count * K.Tokens.size.row_compact)

                        K.Table {
                            id: table

                            readonly property real headHeight: K.Tokens.type.label.line + K.Tokens.space.s4 * 2

                            columns: monitor.columns
                            rows: monitor.light || monitor.noProcesses ? [] : monitor.shown.map((process, index) => ({
                                        cells: [process.name, process.cpu, process.memory],
                                        selected: index === monitor.picked
                                    }))
                            details: detailsView
                            detailsAt: monitor.light || monitor.noProcesses ? -1 : monitor.picked
                            activeFocusOnTab: false
                        }

                        Repeater {
                            id: bars

                            model: monitor.light ? monitor.shown.length : 0

                            Item {
                                id: placeholder

                                required property int index

                                function relayout(): void {
                                    bar.relayout();
                                }

                                y: table.headHeight + placeholder.index * K.Tokens.size.row_compact
                                width: rows.width
                                height: bar.height

                                K.Split {
                                    id: bar

                                    width: placeholder.width
                                    leftPadding: K.Tokens.space.s12
                                    rightPadding: K.Tokens.space.s12
                                    topPadding: K.Tokens.space.s4
                                    bottomPadding: K.Tokens.space.s4
                                    weights: monitor.columns.map(column => column.weight)
                                    gap: K.Tokens.space.s12

                                    Repeater {
                                        model: monitor.columns.length

                                        Item {
                                            id: cell

                                            required property int index
                                            readonly property bool numeric: monitor.columns[cell.index].numeric ?? false
                                            readonly property bool fillWidth: true

                                            implicitHeight: K.Tokens.type.body.line

                                            K.Skeleton {
                                                x: cell.numeric ? cell.width - width : 0
                                                width: K.Look.snap(cell.width * monitor.share(placeholder.index + cell.index, cell.numeric), bar.dpr)
                                                style: cell.numeric ? K.Tokens.type.mono_large : K.Tokens.type.body
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        K.Text {
                            id: none

                            y: table.height
                            visible: monitor.noProcesses
                            text: "No processes to show"
                            style: K.Tokens.type.small
                            color: K.Tokens.color.on_surface_variant
                        }
                    }
                }
            }
        },
        Item {
            parent: page
            z: 2
            x: page.width - K.Tokens.space.s16 - width
            y: page.height - K.Tokens.space.s16 - height
            width: about.implicitWidth
            height: about.implicitHeight

            K.IconButton {
                id: about

                icon: "info"
                label: "Uptime and kernel"
                kind: "Tonal"
                size: "Sm"
                explained: true
                focused: monitor.tips.includes("about")
                activeFocusOnTab: false
            }

            K.Tooltip {
                title: "Up 3 d 4 h"
                body: "Linux 6.17.0-5-generic"
                held: "end"
                within: page
                shown: monitor.tips.includes("about")

                Line {
                    text: "Load 1.02  0.88  0.75"
                }
            }
        }
    ]

    Component {
        id: detailsView

        K.Stack {
            fill: true
            gap: K.Tokens.space.s4

            K.Text {
                readonly property bool fillWidth: true

                text: monitor.process?.command ?? ""
                style: K.Tokens.type.mono
                color: K.Tokens.color.on_surface_variant
                maximumLines: 2
            }

            K.Text {
                text: monitor.process?.facts ?? ""
                style: K.Tokens.type.small
                color: K.Tokens.color.on_surface_variant
            }

            K.Row {
                fill: true
                gap: K.Tokens.space.s8
                align: "centre"

                K.Button {
                    text: "End"
                    kind: monitor.confirming === "term" ? "Filled" : "Tonal"
                    size: "Sm"
                    enabled: monitor.confirming !== "kill"
                    activeFocusOnTab: false
                }

                K.Button {
                    text: "Kill"
                    kind: monitor.confirming === "kill" ? "Danger" : "Text"
                    size: "Sm"
                    enabled: monitor.confirming !== "term"
                    activeFocusOnTab: false
                }

                K.Text {
                    readonly property bool fillWidth: true

                    visible: monitor.confirming !== ""
                    text: `${monitor.confirming === "kill" ? "Kill" : "End"} ${monitor.process?.name ?? ""}?`
                    style: K.Tokens.type.body_strong
                    color: monitor.confirming === "kill" ? K.Tokens.color.error : K.Tokens.color.on_surface
                    maximumLines: 1
                }

                K.Button {
                    visible: monitor.confirming !== ""
                    text: "Cancel"
                    kind: "Text"
                    size: "Sm"
                    activeFocusOnTab: false
                }
            }
        }
    }

    // One reading in a card: an icon and a title, the headline reading at the end, what it holds
    // below, as the shell's `Section` lays it out.
    component Section: K.Card {
        id: section

        property string icon
        property string title
        property string value
        property color valueColor: K.Tokens.color.on_surface
        property bool waiting: false
        default property alias body: content.data

        K.Stack {
            fill: true
            gap: K.Tokens.space.s16

            K.Stack {
                fill: true
                gap: K.Tokens.space.s8

                K.Row {
                    id: head

                    fill: true
                    gap: K.Tokens.space.s8
                    align: "centre"

                    K.Icon {
                        name: section.icon
                        size: K.Tokens.type.body_strong.icon
                        color: K.Tokens.color.primary
                    }

                    K.Text {
                        text: section.title
                        style: K.Tokens.type.body_strong
                    }

                    K.Fill {
                    }

                    Item {
                        id: reading

                        readonly property real placeholderWidth: K.Look.snap(head.width * monitor.headline, head.dpr)

                        visible: section.waiting || section.value !== ""
                        implicitWidth: section.waiting ? reading.placeholderWidth : value.implicitWidth
                        implicitHeight: K.Tokens.type.mono_large.line

                        K.Skeleton {
                            x: reading.width - width
                            width: reading.placeholderWidth
                            style: K.Tokens.type.mono_large
                            visible: section.waiting
                        }

                        K.Text {
                            id: value

                            x: reading.width - width
                            text: section.value
                            style: K.Tokens.type.mono_large
                            color: section.valueColor
                            visible: !section.waiting
                        }
                    }
                }

                K.Stack {
                    id: content

                    fill: true
                    gap: K.Tokens.space.s4
                }
            }
        }
    }

    // A line of readings in mono, or its placeholder while it is on its way, as the shell's `Line`.
    component Line: Item {
        id: line

        property string text
        property color color: K.Tokens.color.on_surface_variant
        property bool waiting: false
        property int place: 0
        property real room: Infinity
        property bool fillWidth: false

        readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
        readonly property real placeholderWidth: Number.isFinite(line.room) ? K.Look.snap(line.room * monitor.share(line.place, false), line.dpr) : 0

        implicitWidth: line.waiting ? line.placeholderWidth : label.implicitWidth
        implicitHeight: K.Tokens.type.mono.line

        K.Skeleton {
            width: line.placeholderWidth
            style: K.Tokens.type.mono
            visible: line.waiting
        }

        K.Text {
            id: label

            text: line.text
            style: K.Tokens.type.mono
            color: line.color
            room: line.room
            maximumLines: 1
            visible: !line.waiting
        }
    }

    // A thing's name with its reading at the end of the row, the reading in its step.
    component Named: K.Row {
        id: named

        property string name
        property string reading
        property color fine: K.Tokens.color.on_surface
        property int level: 0

        fill: true
        gap: K.Tokens.space.s12
        align: "centre"

        K.Text {
            text: named.name
            style: K.Tokens.type.label
            maximumLines: 1
        }

        K.Fill {
        }

        K.Text {
            text: named.reading
            style: K.Tokens.type.mono
            color: monitor.tint(named.level, named.fine)
        }
    }
}
