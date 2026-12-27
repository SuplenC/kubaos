pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "controlcenter.js" as CC
import "../sections" as S
import "../sections/samples.js" as Samples
import "../../../config/quickshell/modules/controlcenter" as Module

// The "Shell only" page's control center: the samples of its mockup pages
// (`design/mockups/src/pages/shell/control-center*.ts`), with their words and their stand-in data.
// The panel on a corner of a desktop under the bar, its tiles, its capture card and its sliders
// in the panel's room, and each tab's well as tall as six device rows. The radio tabs' wells are
// the shell's own `RadioTab` and `ConnectForm`; the rest is drawn here as the shell lays it out.
K.Section {
    id: root

    // The panel's room inside its container's padding, and a tile's: half of it, less half the gap.
    readonly property real inside: K.Tokens.size.panel - 2 * K.Tokens.containerPadding(K.Tokens.size.panel)
    readonly property real half: (root.inside - K.Tokens.space.s8) / 2
    // A tab's well alone: six two-line rows and their gaps, as the mockup draws it.
    readonly property real well: 6 * K.Tokens.size.row_two_line + 9 * K.Tokens.space.s4
    readonly property string longDate: "Tuesday, 27 October · 64% 3h 12m left, charging slowly on a weak adapter"
    readonly property string longStatus: "On, screen shared with a meeting that never ends"
    readonly property string longTitle: "Wallpaper motion on battery"
    readonly property string longNetwork: "Kabukicho Free Wi-Fi 5GHz Extender, Second Floor"
    readonly property string longDevice: "Kuba's Sony WH-1000XM4 Wireless Noise Cancelling Headphones"
    readonly property string longLayout: "English (international, with AltGr dead keys)"
    readonly property string longOutput: "Built-in Audio Analog Stereo, Headphones on the front jack"

    title: "Control center"
    description: "The control center on a desktop's corner: each tab, a tab just picked, Power lit, a scan, the radio off and a form's error, on a tall screen and a short one. Its tiles, capture card and sliders in their states; each tab's well with its forms, drawers and empty states; the words short, long and translated."

    K.Flow {
        gap: K.Tokens.space.s24

        // The panel.

        Panel {
        }

        Panel {
            tab: 1
        }

        Panel {
            tab: 2
        }

        Panel {
            tab: 3
        }

        Panel {
            powerLit: true
        }

        Panel {
            allLit: true
        }

        Panel {
            tall: false
        }

        Panel {
            tab: 1
            picking: true
        }

        Panel {
            wifi: "scanning"
        }

        Panel {
            wifi: "off"
        }

        Panel {
            wifiForm: CC.wifi({
                value: "hunter22",
                status: "Wrong password",
                failed: true,
                ready: true
            })
        }

        Repeater {
            model: [root.longDate, Samples.translated(root.longDate)]

            Panel {
                required property string modelData

                date: modelData
            }
        }

        Panel {
            proxy: false
        }

        Panel {
            detail: true
        }

        Panel {
            brightness: false
        }

        // The tiles.

        Repeater {
            model: [
                {
                    preview: ""
                },
                {
                    preview: "lit"
                },
                {
                    preview: "pressed"
                },
                {
                    preview: "signs-off"
                }
            ]

            S.Room {
                id: dnd

                required property var modelData

                across: root.half

                Toggle {
                    icon: "notifications"
                    title: "Do not disturb"
                    subtitle: "Off"
                    pinned: dnd.modelData.preview
                }
            }
        }

        Repeater {
            model: ["On", root.longStatus, Samples.translated(root.longStatus)]

            S.Room {
                id: status

                required property string modelData
                required property int index

                across: root.half

                K.Tile {
                    icon: "notifications"
                    title: "Do not disturb"
                    subtitle: status.modelData
                    checked: status.index === 0
                }
            }
        }

        Repeater {
            model: ["Proxy", root.longTitle, Samples.translated(root.longTitle)]

            S.Room {
                id: titled

                required property string modelData

                across: root.half

                K.Tile {
                    icon: "motion_photos_auto"
                    title: titled.modelData
                    subtitle: "On AC, paused"
                    checked: true
                }
            }
        }

        // On, with the panel's glyph and with the states row's.
        Repeater {
            model: ["vpn_lock", "key"]

            S.Room {
                id: proxyOn

                required property string modelData

                across: root.half

                K.Tile {
                    icon: proxyOn.modelData
                    title: "Proxy"
                    subtitle: "vpn.example.org:51820"
                    checked: true
                    expandable: true
                }
            }
        }

        Repeater {
            model: ["", "lit", "pressed", "signs-off"]

            S.Room {
                id: proxyTile

                required property string modelData

                across: root.half

                Toggle {
                    icon: "key"
                    title: "Proxy"
                    subtitle: "Off"
                    expandable: true
                    pinned: proxyTile.modelData
                }
            }
        }

        S.Room {
            across: root.inside

            Toggles {
            }
        }

        S.Room {
            across: root.inside

            Toggles {
                proxy: false
            }
        }

        Repeater {
            model: [
                {},
                {
                    openvpn: true
                },
                {
                    steady: true
                },
                {
                    local: false
                }
            ]

            S.Room {
                id: detailRoom

                required property var modelData

                across: root.inside

                ProxyCard {
                    openvpn: detailRoom.modelData.openvpn ?? false
                    steady: detailRoom.modelData.steady ?? false
                    local: detailRoom.modelData.local ?? true
                }
            }
        }

        // Capture and the sliders.

        Repeater {
            model: [
                {},
                {
                    first: "lit"
                },
                {
                    first: "pressed"
                },
                {
                    first: "signs-off"
                },
                {
                    shows: "recording"
                },
                {
                    shows: "recording",
                    elapsed: "1:12:42"
                },
                {
                    shows: "recording",
                    elapsed: Samples.translated("1:12:42")
                },
                {
                    shows: "replay"
                },
                {
                    all: true
                }
            ]

            S.Room {
                id: captureRoom

                required property var modelData

                across: root.inside

                Capture {
                    shows: captureRoom.modelData.shows ?? "idle"
                    elapsed: captureRoom.modelData.elapsed ?? "0:42"
                    first: captureRoom.modelData.first ?? ""
                    all: captureRoom.modelData.all ?? false
                }
            }
        }

        Repeater {
            model: [
                {},
                {
                    pinned: "lit"
                },
                {
                    pinned: "pressed"
                },
                {
                    pinned: "signs-off"
                },
                {
                    muted: true
                },
                {
                    volume: 0
                }
            ]

            S.Room {
                id: volumeRoom

                required property var modelData

                across: root.inside

                Volume {
                    value: volumeRoom.modelData.volume ?? 0.62
                    toggled: volumeRoom.modelData.muted ?? false
                    pinned: volumeRoom.modelData.pinned ?? ""
                }
            }
        }

        S.Room {
            across: root.inside

            Brightness {
            }
        }

        S.Room {
            across: root.inside

            Brightness {
                focused: true
            }
        }

        Repeater {
            model: CC.powerStops.length

            S.Room {
                id: stop

                required property int index

                across: root.inside

                Power {
                    index: stop.index
                }
            }
        }

        // The Wi-Fi tab.

        Radio {
        }

        Radio {
            rows: CC.wifiRows()
            current: 4
        }

        Radio {
            rows: CC.wifiRows()
            current: 4
            pressed: true
        }

        Radio {
            rows: CC.wifiRows()
            current: 1
        }

        Radio {
            rows: CC.wifiRows()
            hovered: true
        }

        Radio {
            rows: CC.wifiRows("scanning")
        }

        Radio {
            rows: CC.wifiRows("none", [], [])
        }

        Radio {
            rows: CC.wifiRows("none", [])
        }

        Radio {
            rows: CC.wifiRows("rest", CC.many())
        }

        Repeater {
            model: [root.longNetwork, Samples.translated(root.longNetwork)]

            Radio {
                required property string modelData

                rows: CC.wifiRows("rest", CC.nearbyNamed(modelData))
            }
        }

        Radio {
            off: "wifi"
        }

        Radio {
            off: "wifi-none"
        }

        Repeater {
            model: [CC.wifi(), CC.wifi({
                    value: "hunter2hunter2",
                    status: "Connecting…"
                }), CC.openForm, CC.wifi({
                    title: "Golden Gai",
                    icon: "network_wifi_3_bar",
                    status: "The saved password didn't work",
                    failed: true,
                    ready: true
                }), CC.wifi({
                    status: "Out of range",
                    failed: true,
                    subtitle: "",
                    subtitleIcon: "",
                    icon: "signal_wifi_0_bar"
                }), CC.wifi({
                    value: "hunter22",
                    status: "Wrong password",
                    failed: true,
                    ready: true
                }), CC.wifi({
                    title: "7SPOT"
                }), CC.wifi({
                    title: root.longNetwork
                }), CC.wifi({
                    title: Samples.translated(root.longNetwork)
                })]

            Radio {
                required property var modelData

                form: modelData
            }
        }

        // The Bluetooth tab.

        Radio {
            rows: CC.btRows()
        }

        Radio {
            rows: CC.btRows()
            current: 7
        }

        Radio {
            rows: CC.btRows()
            current: 7
            pressed: true
        }

        Radio {
            rows: CC.btRows()
            current: 1
        }

        Radio {
            rows: CC.btRows()
            hovered: true
        }

        Radio {
            rows: CC.btRows("rest", "open")
            unfolded: true
            down: true
        }

        Radio {
            rows: CC.btRows("scanning")
        }

        Radio {
            rows: CC.btRows("none", "none")
        }

        Radio {
            rows: CC.btRows("failed", "none")
        }

        Radio {
            rows: CC.btRows("rest", "none", CC.btNearby.slice(2))
        }

        Repeater {
            model: ["Pixel 9", root.longDevice, Samples.translated(root.longDevice)]

            Radio {
                required property string modelData

                rows: CC.btRows("rest", "closed", CC.btNamed(modelData))
            }
        }

        Radio {
            off: "bt"
        }

        Radio {
            off: "bt-blocked"
        }

        Radio {
            off: "bt-none"
        }

        Repeater {
            model: [CC.bt(), CC.bt({
                    status: "Pairing…",
                    ready: false
                }), CC.bt({
                    subtitle: "Type this code on it, then press its Enter",
                    ask: "code",
                    code: "482 913",
                    status: "3 of 6 typed",
                    ready: false,
                    title: "MX Keys Mini",
                    icon: "keyboard"
                }), CC.bt({
                    subtitle: "Check that it shows the same code",
                    ask: "code",
                    code: "204 117"
                }), CC.bt({
                    subtitle: "Type the passkey it shows",
                    ask: "field",
                    placeholder: "Six digits"
                }), CC.bt({
                    subtitle: "It asks to pair"
                }), CC.bt({
                    status: "Authentication failed: the device said no",
                    failed: true
                }), CC.bt({
                    subtitle: "Type this code on it, then press its Enter",
                    ask: "code",
                    code: "482 913"
                }), CC.bt({
                    title: "Pixel 9"
                }), CC.bt({
                    title: root.longDevice
                }), CC.bt({
                    title: Samples.translated(root.longDevice)
                })]

            Radio {
                required property var modelData

                form: modelData
            }
        }

        // The Output tab.

        Repeater {
            model: [CC.outputs, CC.outputs.slice(0, 1), [CC.outputs[0], Object.assign({}, CC.outputs[1], {
                        title: root.longOutput
                    })], [CC.outputs[0], Object.assign({}, CC.outputs[1], {
                        title: Samples.translated(root.longOutput)
                    })]]

            Alone {
                id: outputRoom

                required property var modelData

                Outputs {
                    anchors.fill: parent
                    rows: outputRoom.modelData
                }
            }
        }

        // The Keyboard tab.

        Repeater {
            model: [
                {},
                {
                    selected: 1
                },
                {
                    selected: 1,
                    pressed: true
                },
                {
                    active: 1
                },
                {
                    layouts: CC.four
                },
                {
                    explaining: true
                },
                {
                    selected: 1,
                    dragFrom: 1,
                    dragTo: 0
                },
                {
                    layouts: CC.layouts.slice(0, 1),
                    selected: 0
                },
                {
                    layouts: [CC.layouts[0], {
                            name: root.longLayout,
                            spelling: "us(altgr-intl)"
                        }]
                },
                {
                    layouts: [CC.layouts[0], {
                            name: Samples.translated(root.longLayout),
                            spelling: "us(altgr-intl)"
                        }]
                },
                {
                    layouts: [CC.layouts[0], {
                            name: "German",
                            spelling: "us(altgr-intl)"
                        }]
                },
                {
                    problem: "The keyboard layouts weren't changed: Hyprland didn't reload."
                },
                {
                    selected: 1,
                    signsOff: true
                },
                {
                    addLit: true
                }
            ]

            Alone {
                id: layoutRoom

                required property var modelData

                Layouts {
                    anchors.fill: parent
                    layouts: layoutRoom.modelData.layouts ?? CC.layouts
                    selected: layoutRoom.modelData.selected ?? -1
                    pressed: layoutRoom.modelData.pressed ?? false
                    active: layoutRoom.modelData.active ?? 0
                    explaining: layoutRoom.modelData.explaining ?? false
                    dragFrom: layoutRoom.modelData.dragFrom ?? -1
                    dragTo: layoutRoom.modelData.dragTo ?? -1
                    problem: layoutRoom.modelData.problem ?? ""
                    signsOff: layoutRoom.modelData.signsOff ?? false
                    addLit: layoutRoom.modelData.addLit ?? false
                }
            }
        }

        Repeater {
            model: [
                {
                    query: "pol"
                },
                {
                    query: "",
                    empty: "searching"
                },
                {
                    query: "xyzzy",
                    empty: "none"
                },
                {
                    query: "",
                    empty: "offline"
                }
            ]

            Alone {
                id: addRoom

                required property var modelData

                Adding {
                    anchors.fill: parent
                    query: addRoom.modelData.query
                    empty: addRoom.modelData.empty ?? ""
                }
            }
        }

        // The keys its pages name that no other part of the specimen draws.
        K.Row {
            gap: K.Tokens.space.s8
            align: "centre"

            Repeater {
                model: ["4", "Alt", "d", "Delete", "End", "h", "Home", "J", "j", "k", "l", "x"]

                K.Keycap {
                    required property string modelData

                    key: modelData
                }
            }
        }
    }

    // A tile pinned as the mockup pins one: lit, pressed, or lit with the signs off.
    component Toggle: K.Tile {
        property string pinned: ""

        focused: pinned !== ""
        preview: pinned === "pressed" ? "pressed" : ""
        signs: pinned === "signs-off" ? 0 : K.Look.signs
    }

    // The quick toggles, two to a row, the keyboard tile across a row of its own with no Proxy
    // tile, and the Proxy tile's detail under them.
    component Toggles: K.Stack {
        id: toggles

        property bool proxy: true
        property bool detail: false
        property bool wifiOn: true

        gap: K.Tokens.space.s8
        fill: true

        K.Grid {
            columns: 2
            gap: K.Tokens.space.s8

            K.Tile {
                icon: toggles.wifiOn ? "signal_wifi_4_bar" : "wifi_off"
                title: "Wi-Fi"
                subtitle: toggles.wifiOn ? "Shinjuku-5G" : "Off"
                checked: toggles.wifiOn
            }

            K.Tile {
                icon: "bluetooth_connected"
                title: "Bluetooth"
                subtitle: "2 connected"
                checked: true
            }

            K.Tile {
                icon: "notifications"
                title: "Do not disturb"
                subtitle: "Off"
            }

            K.Tile {
                icon: "motion_photos_auto"
                title: "Wallpaper motion"
                subtitle: "On AC, paused"
                checked: true
            }

            KeyboardTile {
                visible: toggles.proxy
            }

            K.Tile {
                visible: toggles.proxy
                icon: "vpn_lock"
                title: "Proxy"
                subtitle: "vpn.example.org:51820"
                checked: true
                expandable: true
            }
        }

        KeyboardTile {
            visible: !toggles.proxy
        }

        ProxyCard {
            visible: toggles.detail
        }
    }

    component KeyboardTile: K.Tile {
        icon: "keyboard"
        title: "Keyboard"
        subtitle: "US · 1 of 2"
        checked: true
        expandable: true
    }

    // The Proxy tile's detail: the steady rows, the local network's switch, then the live ones.
    component ProxyCard: K.Card {
        id: detail

        property bool openvpn: false
        property bool steady: false
        property bool local: true
        readonly property var steadyRows: [["State", "On"], ["VPN", `${detail.openvpn ? "OpenVPN" : "WireGuard"}, full tunnel, kill switch`], ["Server", detail.openvpn ? "vpn.example.org:1194" : "vpn.example.org:51820"]]
        readonly property var liveRows: detail.steady ? [] : [["Last received", "12 s ago"], ...(detail.openvpn ? [] : [["Last handshake", "32 s ago"]]), ["Moved", "48.2 MB in · 3.1 MB out"]]

        // A card holds its parts in one stack, 16 apart.
        K.Stack {
            fill: true
            gap: K.Tokens.space.s16

            K.Stack {
                fill: true
                gap: K.Tokens.space.s4

                Repeater {
                    model: detail.steadyRows

                    ValueRow {
                    }
                }

                K.Row {
                    fill: true
                    gap: K.Tokens.space.s12
                    align: "centre"

                    K.Text {
                        text: "Allow local network"
                        style: K.Tokens.type.small
                        color: K.Tokens.color.on_surface_variant
                    }

                    K.Fill {
                    }

                    K.Switch {
                        checked: detail.local
                    }
                }

                Repeater {
                    model: detail.liveRows

                    ValueRow {
                    }
                }
            }
        }
    }

    component ValueRow: K.Row {
        id: valueRow

        required property var modelData

        fill: true
        gap: K.Tokens.space.s12
        align: "centre"

        K.Text {
            text: valueRow.modelData[0]
            style: K.Tokens.type.small
            color: K.Tokens.color.on_surface_variant
        }

        K.Fill {
        }

        K.Text {
            text: valueRow.modelData[1]
            style: K.Tokens.type.mono
            maximumLines: 1
        }
    }

    // Capture: its two lines, then the screenshot, annotate, record and replay buttons, `shows`
    // "idle", "recording" or "replay". `first` pins the first button as the mockup does; `all`
    // lights every one, as the theme's moves do.
    component Capture: K.Card {
        id: capture

        property string shows: "idle"
        property string elapsed: "0:42"
        property string first: ""
        property bool all: false
        readonly property bool recording: capture.shows === "recording"

        // A card holds its parts in one stack, 16 apart.
        K.Stack {
            fill: true
            gap: K.Tokens.space.s16

            K.Row {
                fill: true
                gap: K.Tokens.space.s4
                align: "centre"

                K.Stack {
                    fill: true

                    K.Text {
                        text: "Capture"
                        style: K.Tokens.type.body_strong
                        maximumLines: 1
                    }

                    K.Text {
                        text: capture.recording ? `Recording · ${capture.elapsed}` : capture.shows === "replay" ? "Replay buffer on" : "Screenshot or record"
                        style: capture.recording ? K.Tokens.type.mono : K.Tokens.type.small
                        color: capture.recording ? K.Tokens.color.error : K.Tokens.color.on_surface_variant
                        maximumLines: 1
                    }
                }

                CaptureButton {
                    icon: "screenshot_region"
                    label: "Screenshot region"
                    focused: capture.all || capture.first !== ""
                    preview: capture.first === "pressed" ? "pressed" : ""
                    signs: capture.first === "signs-off" ? 0 : K.Look.signs
                }

                CaptureButton {
                    icon: "draw"
                    label: "Screenshot and annotate"
                    focused: capture.all
                }

                CaptureButton {
                    icon: capture.recording ? "stop" : "screen_record"
                    label: capture.recording ? "Stop recording" : "Record region"
                    kind: capture.recording ? "Danger" : "Tonal"
                    focused: capture.all
                }

                CaptureButton {
                    visible: !capture.recording
                    icon: "desktop_windows"
                    label: "Record screen"
                    focused: capture.all
                }

                CaptureButton {
                    icon: "replay_30"
                    label: capture.shows === "replay" ? "Replay buffer off" : "Replay buffer: keep the last 30 s"
                    kind: capture.shows === "replay" ? "Filled" : "Tonal"
                    focused: capture.all
                }
            }
        }
    }

    component CaptureButton: K.IconButton {
        kind: "Tonal"
        size: "Sm"
        activeFocusOnTab: false
    }

    // Volume, brightness and the power stops, compact, as the panel's sliders are.
    component Volume: K.Slider {
        property string pinned: ""

        size: "Compact"
        icon: value <= 0 ? "volume_off" : value < 0.34 ? "volume_mute" : value < 0.67 ? "volume_down" : "volume_up"
        toggledIcon: "volume_off"
        toggledWords: "Muted"
        toggleLabel: "Mute"
        toggledLabel: "Unmute"
        focused: pinned !== ""
        preview: pinned === "pressed" ? "pressed" : ""
        signs: pinned === "signs-off" ? 0 : K.Look.signs
    }

    component Brightness: K.Slider {
        size: "Compact"
        icon: value < 0.34 ? "brightness_low" : value < 0.67 ? "brightness_medium" : "brightness_high"
        value: 0.7
    }

    component Power: K.Slider {
        size: "Compact"
        icon: CC.powerIcons[index]
        icons: CC.powerIcons
        stops: CC.powerStops.length
        index: 2
        names: CC.powerStops
    }

    component Sliders: K.Stack {
        id: sliders

        property bool brightness: true
        property bool all: false

        fill: true
        gap: K.Tokens.space.s8

        Volume {
            value: 0.62
            focused: sliders.all
        }

        Brightness {
            visible: sliders.brightness
            focused: sliders.all
        }

        Power {
        }
    }

    // A tab's well alone: the panel's room wide and six rows tall.
    component Alone: Item {
        implicitWidth: root.inside
        implicitHeight: root.well
    }

    // A radio tab's well, the shell's own: `rows`, a form in their place, or the radio off.
    component Radio: Alone {
        id: radio

        property var rows: CC.wifiRows()
        property var form: null
        // "wifi", "wifi-none", "bt", "bt-blocked" or "bt-none", or "" while it is on.
        property string off: ""
        property int current: -1
        property bool pressed: false
        property bool unfolded: false
        // Scrolled to the end.
        property bool down: false
        // Every row as under the pointer, as the mockup's Hovered column pins them.
        property bool hovered: false

        Module.RadioTab {
            id: tab

            anchors.fill: parent
            rows: radio.rows
            unfolded: radio.unfolded
            formOpen: radio.form !== null
            off: radio.off !== ""
            offIcon: radio.off.startsWith("wifi") ? "wifi_off" : "bluetooth_disabled"
            offTitle: ({
                    wifi: "Wi-Fi is off",
                    "wifi-none": "No Wi-Fi adapter",
                    bt: "Bluetooth is off",
                    "bt-blocked": "Bluetooth is blocked",
                    "bt-none": "No Bluetooth adapter"
                })[radio.off] ?? ""
            offBody: ({
                    wifi: "The Wi-Fi tile turns it on.",
                    "wifi-none": "Nothing to connect with on this machine.",
                    bt: "Turn it on to find devices.",
                    "bt-blocked": "Blocked by rfkill (airplane mode). Unblock it: rfkill unblock bluetooth",
                    "bt-none": "Nothing to pair with on this machine."
                })[radio.off] ?? ""
            offAction: radio.off === "bt" ? turnOn : null
            list.currentIndex: radio.current
            // Every row made, as the mockup has them all, however far down they are.
            list.cacheBuffer: radio.rows.length * K.Tokens.size.row_two_line
            list.highlightShown: radio.current >= 0
            form.icon: radio.form?.icon ?? ""
            form.title: radio.form?.title ?? ""
            form.subtitle: radio.form?.subtitle ?? ""
            form.subtitleIcon: radio.form?.subtitleIcon ?? ""
            form.ask: radio.form?.ask ?? ""
            form.placeholder: radio.form?.placeholder ?? ""
            form.secret: radio.form?.secret ?? false
            form.code: radio.form?.code ?? ""
            form.status: radio.form?.status ?? ""
            form.failed: radio.form?.failed ?? false
            form.action: radio.form?.action ?? "Connect"
            form.ready: radio.form?.ready ?? true
        }

        // What is typed, once the form has opened empty.
        Binding {
            target: tab.form
            property: "value"
            value: radio.form?.value ?? ""
            delayed: true
        }

        // The rows marked once they are made, and again as more are.
        Connections {
            target: tab.list
            enabled: radio.hovered

            function onContentHeightChanged(): void {
                const point = item => {
                    for (const child of item.children) {
                        if (typeof child.pointed === "boolean" && typeof child.forgets === "boolean")
                            child.pointed = true;
                        point(child);
                    }
                };
                point(tab.list.contentItem);
            }
        }

        // The lit row in view, as the keys that reach it leave it, once it and the rows are in.
        Connections {
            target: tab.list
            enabled: radio.current >= 0

            function onCurrentItemChanged(): void {
                tab.list.reveal();
            }

            function onContentHeightChanged(): void {
                tab.list.reveal();
            }

            function onHeightChanged(): void {
                tab.list.reveal();
            }
        }

        // Scrolled as far down as the rows and the room after the last one go, once the rows are in
        // and again whenever the list is laid out anew.
        Connections {
            target: tab.list
            enabled: radio.down

            // The view's own end, which makes every row on the way, then the room after the last.
            function toEnd(): void {
                tab.list.positionViewAtEnd();
                tab.list.contentY = tab.list.originY + tab.list.contentHeight + tab.list.bottomMargin - tab.list.height;
            }

            function onContentHeightChanged(): void {
                toEnd();
            }

            function onHeightChanged(): void {
                toEnd();
            }

            function onWidthChanged(): void {
                toEnd();
            }
        }

        Component {
            id: turnOn

            K.Button {
                text: "Turn on"
                kind: "Tonal"
            }
        }
    }

    // The outputs in their well, the default checked.
    component Outputs: K.ScrollingList {
        id: outputs

        property var rows: CC.outputs

        K.ListRows {
            anchors.fill: parent
            topMargin: K.Tokens.space.s12
            bottomMargin: K.Tokens.space.s12
            highlightShown: false
            model: outputs.rows

            delegate: K.ListRow {
                required property var modelData

                width: ListView.view.width
                icon: modelData.icon
                title: modelData.title
                subtitle: modelData.subtitle
                checkable: true
                checked: modelData.checked
            }
        }
    }

    // The keyboard layouts' well, as `KeyboardList.qml` lays it out: the rows, the toolbar at its
    // foot, and a problem under it.
    component Layouts: Item {
        id: keys

        property var layouts: CC.layouts
        property int active: 0
        property int selected: -1
        property bool pressed: false
        property bool explaining: false
        property int dragFrom: -1
        property int dragTo: -1
        property string problem: ""
        // The well's signs off, as a sample shows them.
        property bool signsOff: false
        // The + lit, its hint shown.
        property bool addLit: false

        K.ScrollingList {
            id: keysWell

            width: keys.width
            height: Math.max(0, keys.height - (note.visible ? K.Tokens.space.s12 + note.height : 0))
            focused: keys.selected >= 0
            signs: keys.signsOff ? 0 : K.Look.signs

            K.ListRows {
                id: rows

                width: parent.width
                height: Math.max(0, toolbar.y - K.Tokens.space.s4)
                topMargin: K.Tokens.space.s12
                model: keys.layouts
                currentIndex: keys.selected
                highlightShown: keys.selected >= 0

                delegate: K.ListRow {
                    id: layoutRow

                    required property var modelData
                    required property int index

                    width: ListView.view.width
                    icon: "keyboard"
                    tile: true
                    accent: layoutRow.index === keys.active
                    title: layoutRow.modelData.name
                    subtitle: layoutRow.modelData.spelling
                    checkable: true
                    checked: layoutRow.index === keys.active
                    selected: layoutRow.ListView.isCurrentItem && layoutRow.ListView.view.highlightShown
                    lifted: layoutRow.index === keys.dragFrom
                    preview: keys.pressed && layoutRow.ListView.isCurrentItem ? "pressed" : ""
                }

                K.ListDropLine {
                    parent: rows.contentItem
                    visible: keys.dragFrom >= 0 && keys.dragTo !== keys.dragFrom
                    // Read again once the rows are made.
                    row: rows.contentHeight > 0 ? rows.itemAtIndex(keys.dragTo) : null
                    below: keys.dragTo > keys.dragFrom
                }
            }

            K.Row {
                id: toolbar

                parent: keysWell
                x: keysWell.inset
                y: keysWell.height - keysWell.inset - height
                width: keysWell.width - 2 * keysWell.inset
                room: width
                fill: true
                gap: K.Tokens.space.s4
                align: "centre"

                // The chip, and its tooltip beside it over the same room.
                Item {
                    implicitWidth: accentsChip.implicitWidth
                    implicitHeight: accentsChip.implicitHeight

                    K.Chip {
                        id: accentsChip

                        text: "Mac accents"
                        icon: "keyboard_option_key"
                        kind: "Selected"
                        pressable: true
                    }

                    K.Tooltip {
                        title: "Mac accents on Left Alt"
                        body: "On. Type accents as a Mac does: hold Left Alt with the accent's key, then type the letter."
                        shown: keys.explaining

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
                }

                K.Fill {
                }

                ToolbarButton {
                    enabled: keys.selected > 0
                    icon: "arrow_upward"
                    label: "Move up"
                    kind: "Text"
                }

                ToolbarButton {
                    enabled: keys.selected >= 0 && keys.selected < keys.layouts.length - 1
                    icon: "arrow_downward"
                    label: "Move down"
                    kind: "Text"
                }

                ToolbarButton {
                    enabled: keys.layouts.length < 4
                    icon: "add"
                    label: "Add a language"
                    kind: "Tonal"
                    focused: keys.addLit
                }

                ToolbarButton {
                    enabled: keys.selected >= 0 && keys.layouts.length > 1
                    icon: "close"
                    label: "Remove"
                    kind: "Text"
                }
            }
        }

        K.Text {
            id: note

            y: keysWell.height + K.Tokens.space.s12
            visible: keys.problem !== ""
            text: keys.problem
            room: keys.width
            style: K.Tokens.type.body
            color: K.Tokens.color.error
            maximumLines: 1
        }
    }

    component ToolbarButton: K.IconButton {
        size: "Sm"
        hintAbove: true
        activeFocusOnTab: false
    }

    // "Add a language" in the well, as `KeyboardAddView.qml` lays it out: Back and its title, the
    // search, and its matches or why there are none.
    component Adding: K.ScrollingList {
        id: adding

        property string query
        // "searching", "none" or "offline", or "" with matches.
        property string empty: ""

        focused: adding.empty === ""

        Item {
            id: view

            anchors.fill: parent

            K.Row {
                id: header

                y: K.Tokens.space.s12
                width: view.width
                room: view.width
                gap: K.Tokens.space.s8
                align: "centre"

                K.IconButton {
                    icon: "arrow_back"
                    label: "Back"
                    kind: "Text"
                    size: "Sm"
                    activeFocusOnTab: false
                }

                K.Text {
                    text: "Add a language"
                    style: K.Tokens.type.body_strong
                }
            }

            K.Field {
                id: search

                y: header.y + header.height + K.Tokens.space.s4
                width: view.width
                icon: "search"
                placeholder: "Search languages and layouts"
                text: adding.query
                focused: true
            }

            K.ListRows {
                id: matches

                y: search.y + search.height + K.Tokens.space.s4
                width: view.width
                height: Math.max(0, view.height - y)
                bottomMargin: K.Tokens.space.s12
                visible: adding.empty === ""
                model: CC.matches

                delegate: K.ListRow {
                    required property var modelData

                    width: ListView.view.width
                    icon: "keyboard"
                    tile: true
                    title: modelData.title
                    subtitle: modelData.subtitle
                    adds: true
                    selected: ListView.isCurrentItem
                }
            }

            K.EmptyState {
                y: matches.y
                width: view.width
                room: view.width
                visible: adding.empty !== ""
                icon: ({
                        offline: "error",
                        searching: "search",
                        none: "search_off"
                    })[adding.empty] ?? ""
                title: ({
                        offline: "Nothing to search",
                        searching: "Searching…",
                        none: "No match"
                    })[adding.empty] ?? ""
                body: ({
                        offline: "The Command menu's search (kotodamad) isn't running.",
                        searching: "The layouts show up here.",
                        none: `No layout matches “${adding.query}”.`
                    })[adding.empty] ?? ""
            }
        }
    }

    // The whole panel on a desktop's corner, under the bar, as `ControlCenter.qml` lays it out:
    // the header, the tiles, capture and the sliders in a container, then the tabs and the tab's
    // well in what is left. The screen is the shots' 1000 high, or a short one.
    component Panel: K.Desk {
        id: corner

        property bool tall: true
        property int tab: 0
        // The tab just picked, its well not faded in yet.
        property bool picking: false
        property string date: CC.date
        property bool powerLit: false
        property bool allLit: false
        property bool proxy: true
        property bool detail: false
        property bool brightness: true
        // The Wi-Fi tab's well: "rest", "scanning" or "off".
        property string wifi: "rest"
        property var wifiForm: null

        readonly property real dpr: corner.Window.window ? corner.Window.window.devicePixelRatio : 1

        implicitWidth: K.Tokens.size.panel + K.Tokens.space.s64 + K.Tokens.space.s8
        implicitHeight: corner.tall ? K.Tokens.size.app_min_height * 2 + K.Tokens.space.s40 : K.Tokens.size.app_min_height + K.Tokens.space.s64 * 2
        // The screen's edge, which a hint stays inside.
        clip: true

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
                id: opener

                x: corner.width - K.Tokens.size.gap - width
                y: K.Look.centre(parent.height - height, corner.dpr)
                width: K.Tokens.size.control_lg
                height: K.Tokens.size.bar_row
            }
        }

        Connections {
            target: wifiTab.list
            enabled: corner.allLit

            function onContentHeightChanged(): void {
                const point = item => {
                    for (const child of item.children) {
                        if (typeof child.pointed === "boolean" && typeof child.forgets === "boolean")
                            child.pointed = true;
                        point(child);
                    }
                };
                point(wifiTab.list.contentItem);
            }
        }

        K.Sheet {
            id: sheet

            desk: corner
            under: opener
            // Shown open, without the motion that opens it.
            shown: true
            progress: 1
            takesFocus: false
            animateSize: false
            contentWidth: K.Tokens.size.panel
            contentHeight: sheet.room

            K.Container {
                id: body

                width: sheet.contentWidth

                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s16
                    topPadding: K.Tokens.space.s16
                    bottomPadding: K.Tokens.space.s16

                    K.Row {
                        fill: true
                        gap: K.Tokens.space.s8
                        align: "centre"

                        K.Header {
                            accent: "火曜日"
                            title: "21:47"
                            subtitle: corner.date
                        }

                        K.IconButton {
                            icon: "wallpaper"
                            label: "Wallpaper"
                            kind: "Tonal"
                            focused: corner.allLit
                            activeFocusOnTab: false
                        }

                        K.IconButton {
                            icon: "power_settings_new"
                            label: "Power"
                            kind: "Tonal"
                            focused: corner.powerLit || corner.allLit
                            activeFocusOnTab: false
                        }
                    }

                    Toggles {
                        proxy: corner.proxy
                        detail: corner.detail
                        wifiOn: corner.wifi !== "off"
                    }

                    Capture {
                        all: corner.allLit
                    }

                    Sliders {
                        brightness: corner.brightness
                        all: corner.allLit
                    }
                }
            }

            // The tabs and their well in a container of their own, 16 clear of the panel's foot.
            K.Container {
                id: tabsBox

                y: body.height
                width: sheet.contentWidth
                height: Math.max(0, sheet.contentHeight - y)

                Item {
                    id: tabs

                    readonly property bool fillWidth: true

                    implicitHeight: Math.max(0, tabsBox.height - K.Tokens.space.s16)

                    K.Tabs {
                        id: tabBar

                        width: parent.width
                        labels: ["Wi-Fi", "Bluetooth", "Output", "Keyboard"]
                        currentIndex: corner.tab
                        activeFocusOnTab: false
                    }

                    Item {
                        y: tabBar.height + K.Tokens.space.s12
                        width: parent.width
                        height: Math.max(0, parent.height - y)
                        opacity: corner.picking ? 0 : 1

                        Module.RadioTab {
                            id: wifiTab

                            anchors.fill: parent
                            visible: corner.tab === 0
                            rows: CC.wifiRows(corner.wifi)
                            off: corner.wifi === "off"
                            offIcon: "wifi_off"
                            offTitle: "Wi-Fi is off"
                            offBody: "The Wi-Fi tile turns it on."
                            formOpen: corner.wifiForm !== null
                            list.highlightShown: false
                            form.icon: corner.wifiForm?.icon ?? ""
                            form.title: corner.wifiForm?.title ?? ""
                            form.subtitle: corner.wifiForm?.subtitle ?? ""
                            form.subtitleIcon: corner.wifiForm?.subtitleIcon ?? ""
                            form.ask: corner.wifiForm?.ask ?? ""
                            form.placeholder: corner.wifiForm?.placeholder ?? ""
                            form.secret: corner.wifiForm?.secret ?? false
                            form.status: corner.wifiForm?.status ?? ""
                            form.failed: corner.wifiForm?.failed ?? false
                            form.action: corner.wifiForm?.action ?? "Connect"
                            form.ready: corner.wifiForm?.ready ?? true
                        }

                        // What is typed, once the form has opened empty.
                        Binding {
                            target: wifiTab.form
                            property: "value"
                            value: corner.wifiForm?.value ?? ""
                            delayed: true
                        }

                        Module.RadioTab {
                            anchors.fill: parent
                            visible: corner.tab === 1
                            rows: CC.btRows()
                            unfolded: false
                            list.highlightShown: false
                        }

                        Outputs {
                            anchors.fill: parent
                            visible: corner.tab === 2
                        }

                        Layouts {
                            anchors.fill: parent
                            visible: corner.tab === 3
                        }
                    }
                }
            }
        }
    }
}
