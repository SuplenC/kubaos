pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../sections/samples.js" as Samples

// The "Shell only" page's bar items: the Bar contents, Recording and Tray pages' samples
// (`design/mockups/src/pages/shell/bar-contents.ts`, `recording.ts`, `tray.ts`), with their words.
// `config/quickshell/modules/bar/` draws the same contents from the system's state.
K.Section {
    id: root

    readonly property var readings: [
        {
            icon: "memory",
            text: "37%",
            fill: 0.37,
            level: 0
        },
        {
            icon: "memory_alt",
            text: "71%",
            fill: 0.71,
            level: 0
        },
        {
            icon: "thermostat",
            text: "61°",
            fill: 0.61,
            level: 0
        }
    ]
    readonly property string symbols: "balance signal_wifi_4_bar bluetooth"

    function reading(index: int, changes: var): var {
        return Object.assign({}, root.readings[index], changes);
    }

    // A minute of a reading, a sample a second.
    function minute(seed: int): var {
        return Array.from({
            length: 61
        }, (_, i) => {
            const second = 540 + i;
            return [second * 1000, 40 + 25 * Math.sin(second / (3 + seed)) + 10 * Math.sin(second * 1.7 + seed)];
        });
    }

    title: "Bar items"
    description: "The bar's items flat on its glass: resting, pressed, and hovered, each with its edge light; then what each one shows."

    component Glyph: K.Icon {
        size: K.Tokens.icon.s16
        color: K.Tokens.color.on_surface_variant
    }

    component Value: K.Text {
        style: K.Tokens.type.mono
    }

    component Pair: K.Row {
        id: pair

        // Caught as something starts to come: what comes has no room yet, and no gap is whole.
        property bool changing: false

        gap: K.Tokens.space.s4
        align: "centre"
        probe: ({
                role: pair.changing ? "box" : "layout",
                axis: "x",
                gap: pair.gap,
                align: pair.align
            })
    }

    component Pointed: K.Pill {
        interactive: true
    }

    // A pill of a lone symbol, badged or not.
    component Lone: Pointed {
        id: one

        property string icon
        property color colour: K.Tokens.color.on_surface_variant
        property bool badged: false
        // Whether its symbol is one that can carry a badge, though it has none now.
        property bool badges: one.badged
        property bool accent: false
        property int count: 0

        lone: true

        Loader {
            sourceComponent: one.badges ? marked : bare
        }

        Component {
            id: bare

            Glyph {
                name: one.icon
                color: one.colour
            }
        }

        Component {
            id: marked

            K.BadgedIcon {
                name: one.icon
                color: one.colour
                badged: one.badged
                accent: one.accent
                count: one.count
            }
        }
    }

    component Status: Pointed {
        id: status

        // The symbols before the battery's, and the battery's own with its share.
        property string icons: root.symbols
        property string battery: "battery_2_bar"
        property string share: "64%"
        property color tint: K.Tokens.color.on_surface_variant

        opens: true
        lone: status.icons === "" && status.share === ""
        tooltip: "Home 5G  ·  Battery 64%"

        Repeater {
            model: status.icons.split(" ").filter(Boolean)

            Glyph {
                required property string modelData

                name: modelData
            }
        }

        Loader {
            active: status.battery !== ""
            visible: active
            sourceComponent: status.share === "" ? alone : shared
        }

        Component {
            id: alone

            Glyph {
                name: status.battery
                color: status.tint
            }
        }

        Component {
            id: shared

            Pair {
                Glyph {
                    name: status.battery
                    color: status.tint
                }

                Value {
                    text: status.share
                }
            }
        }
    }

    component Bell: Lone {
        icon: "notifications"
        accent: true
        opens: true
    }

    component Layout: Pointed {
        id: layout

        property string code: "US"

        tooltip: `Typing with ${layout.code}. Click or SUPER+SHIFT+Space for the next layout`

        K.Text {
            text: layout.code
            style: K.Tokens.type.button_small
        }
    }

    // Keep awake, and a scheduled action's symbol and time left.
    component Awake: Pointed {
        id: awake

        property bool cup: true
        property string action: ""
        property string remaining: ""

        lone: awake.remaining === ""
        spacing: K.Tokens.space.s4
        tooltip: awake.remaining !== "" ? "Suspend at 23:00. Click to cancel it" : "Keeping awake until you turn it off. Click to stop keeping awake"

        Glyph {
            visible: awake.cup
            name: "coffee"
            color: K.Tokens.color.tertiary
        }

        Pair {
            visible: awake.remaining !== ""

            Glyph {
                name: awake.action
                color: K.Tokens.color.tertiary
            }

            Value {
                text: awake.remaining
            }
        }
    }

    component Recording: Pointed {
        id: recording

        property bool replay: false
        property string words: "1:23"
        // Caught as a digit more starts to come.
        property bool changing: false

        tone: "recording"
        tooltip: recording.replay ? "Replay buffer on: SUPER+SHIFT+P saves the last 30 s. Click to turn off" : "Recording. Click to stop"

        Pair {
            changing: recording.changing

            Rectangle {
                implicitWidth: K.Tokens.size.radio_dot
                implicitHeight: K.Tokens.size.radio_dot
                radius: K.Tokens.radius.full
                color: recording.replay ? "transparent" : K.Tokens.color.error
                border.width: recording.replay ? K.Look.thin(recording.dpr) : 0
                border.color: K.Tokens.color.error
            }

            Value {
                text: recording.words
                color: recording.ink
            }
        }
    }

    component OnAir: Pointed {
        id: air

        property string icon
        property int count: 1
        // Caught as a second starts to come: its count has no room yet.
        property bool changing: false

        opens: true
        spacing: K.Tokens.space.s4

        Glyph {
            name: air.icon
            color: air.ink
        }

        K.Text {
            visible: air.count > 1
            text: `${air.count}`
            style: K.Tokens.type.label_number
            color: air.ink
        }

        Repeater {
            model: air.changing ? 1 : 0

            K.PillRoom {
                shown: false
                caught: true
            }
        }
    }

    component Monitor: Pointed {
        id: monitor

        property var readings: root.readings
        // "numbers", "bars" or "sparklines".
        property string look: "numbers"
        property bool fullDisk: false
        property bool offering: false
        // Caught as it starts to change: Hide has no room yet.
        property bool changing: false

        opens: true
        tooltip: monitor.offering ? "" : "CPU 37%  ·  61 °C  ·  RAM 11.2 GB of 15.6 GB"

        Pair {
            visible: monitor.offering

            Glyph {
                name: "visibility_off"
            }

            K.Text {
                text: "Hide"
                style: K.Tokens.type.label
            }
        }

        Repeater {
            model: monitor.offering ? [] : monitor.readings

            Pair {
                id: one

                required property var modelData
                required property int index
                changing: monitor.changing && one.index === 0
                readonly property color tint: one.modelData.level === 2 ? K.Tokens.color.error : one.modelData.level === 1 ? K.Tokens.color.warning : K.Tokens.color.on_surface_variant
                readonly property color ink: one.modelData.level > 0 ? one.tint : K.Tokens.color.primary

                Glyph {
                    name: one.modelData.icon
                    color: one.tint
                }

                K.Meter {
                    visible: monitor.look === "bars"
                    compact: true
                    parts: [
                        {
                            value: one.modelData.fill,
                            color: one.ink
                        }
                    ]
                }

                K.Sparkline {
                    visible: monitor.look === "sparklines"
                    inline: true
                    points: root.minute(one.index)
                    color: one.ink
                }

                Item {
                    visible: monitor.look === "numbers"
                    implicitWidth: K.Look.snapUp(K.Advances.of(K.Tokens.type.mono, true, "100%"), monitor.dpr)
                    implicitHeight: value.implicitHeight

                    Value {
                        id: value

                        text: one.modelData.text
                        color: one.modelData.level > 0 ? one.tint : K.Tokens.color.on_surface
                    }
                }
            }
        }

        Repeater {
            model: monitor.changing ? 1 : 0

            K.PillRoom {
                shown: false
                caught: true
            }
        }

        Glyph {
            visible: monitor.fullDisk
            name: "hard_drive"
            color: K.Tokens.color.error
        }
    }

    component Rings: Pointed {
        id: rings

        property var loads: root.readings.map(each => ({
                    share: each.fill,
                    level: each.level
                }))

        lone: true
        padding: 0
        opens: true
        tooltip: `CPU ${Math.round(rings.loads[0].share * 100)}%  ·  RAM ${Math.round(rings.loads[1].share * 100)}%  ·  Temperature 61 °C`

        K.LoadRings {
            loads: rings.loads
        }
    }

    // The tray: each app's picture in a target a chip wide.
    component Tray: K.Pill {
        id: tray

        property int apps: 3

        spacing: 0
        padding: K.Tokens.space.s4

        Repeater {
            model: tray.apps

            Item {
                implicitWidth: K.Tokens.size.chip
                implicitHeight: K.Tokens.size.chip

                Rectangle {
                    x: K.Look.centre(parent.width - width, tray.dpr)
                    y: K.Look.centre(parent.height - height, tray.dpr)
                    width: K.Tokens.icon.s16
                    height: K.Tokens.icon.s16
                    radius: K.Tokens.radius.full
                    color: K.Tokens.color.on_surface
                }
            }
        }
    }

    // Every item that answers the pointer, each made in a state.
    component Every: Item {
        id: every

        property string kind
        property string preview: ""
        property bool above: false
        // Wide enough that its hint reaches over no other's.
        readonly property bool spread: every.preview === "hovered"

        implicitWidth: every.spread ? Math.max(strip.implicitWidth, K.Tokens.size.panel) : strip.implicitWidth
        implicitHeight: every.spread ? strip.implicitHeight + K.Tokens.space.s48 : strip.implicitHeight

        GlassStrip {
            id: strip

            width: implicitWidth
            height: implicitHeight
            lit: every.preview === "" ? null : made.item

            Loader {
                id: made

                sourceComponent: root.kinds[every.kind]
                onLoaded: {
                    item.hintAbove = every.above;
                    item.preview = every.preview;
                }
            }
        }
    }

    readonly property var kinds: ({
            status: statusKind,
            bell: bellKind,
            unread: unreadKind,
            layout: layoutKind,
            awake: awakeKind,
            proxy: proxyKind,
            failing: failingKind,
            update: updateKind,
            security: securityKind,
            preview: previewKind,
            monitor: monitorKind,
            rings: ringsKind,
            more: moreKind,
            counters: countersKind,
            recording: recordingKind,
            replay: replayKind,
            scheduled: scheduledKind,
            both: bothKind
        })

    Component {
        id: statusKind

        Status {}
    }

    Component {
        id: bellKind

        Bell {}
    }

    Component {
        id: unreadKind

        Bell {
            badged: true
        }
    }

    Component {
        id: layoutKind

        Layout {}
    }

    Component {
        id: awakeKind

        Awake {}
    }

    Component {
        id: proxyKind

        Lone {
            icon: "vpn_lock"
            badges: true
            colour: K.Tokens.color.tertiary
            opens: true
            tooltip: "Proxy on: socks5 to vps.example.net. Click for the control center"
        }
    }

    Component {
        id: failingKind

        Lone {
            icon: "key"
            colour: K.Tokens.color.tertiary
            badged: true
            opens: true
            tooltip: "Proxy: the tunnel dropped. Click for the control center"
        }
    }

    Component {
        id: updateKind

        Lone {
            icon: "system_update_alt"
            colour: K.Tokens.color.tertiary
            badged: true
            tooltip: "KubaOS 0.5 is ready. Click and I'll run kubaos update"
        }
    }

    Component {
        id: securityKind

        Lone {
            icon: "system_update_alt"
            colour: K.Tokens.color.tertiary
            badged: true
            count: 3
            tooltip: "3 security updates are waiting"
        }
    }

    Component {
        id: previewKind

        Lone {
            icon: "code"
            colour: K.Tokens.color.cold
            tone: "preview"
            tooltip: "Live preview of feature/issue-228-live-preview. Click to go back to the release"
        }
    }

    Component {
        id: monitorKind

        Monitor {}
    }

    Component {
        id: ringsKind

        Rings {}
    }

    Component {
        id: moreKind

        Lone {
            icon: "more"
            opens: true
            tooltip: "Tray apps, the update and the preview"
        }
    }

    Component {
        id: countersKind

        Lone {
            icon: "tallymarks"
            opens: true
            tooltip: "Counters"
        }
    }

    Component {
        id: recordingKind

        Recording {}
    }

    Component {
        id: replayKind

        Recording {
            replay: true
            words: "Replay 30 s"
        }
    }

    Component {
        id: scheduledKind

        Awake {
            cup: false
            action: "bedtime"
            remaining: "12:08"
        }
    }

    Component {
        id: bothKind

        Awake {
            action: "bedtime"
            remaining: "12:08"
        }
    }

    // A strip near the start of what cuts it, with room for its hints above and under it.
    component Cut: Item {
        id: cut

        default property alias content: strip.content
        property real inset: K.Tokens.space.s24

        implicitWidth: K.Tokens.size.panel * 2
        implicitHeight: strip.implicitHeight + K.Tokens.space.s40 * 2
        clip: true

        GlassStrip {
            id: strip

            x: cut.inset
            y: K.Tokens.space.s40
            width: implicitWidth
            height: implicitHeight
        }
    }

    component Named: K.Stack {
        id: named

        required property string title

        gap: K.Tokens.space.s8

        K.Text {
            text: named.title
            style: K.Tokens.type.label
            color: K.Tokens.color.on_surface_variant
        }
    }

    K.Stack {
        gap: K.Tokens.space.s24

        Repeater {
            model: [
                {
                    title: "Resting",
                    preview: ""
                },
                {
                    title: "Pressed",
                    preview: "pressed"
                },
                {
                    title: "Hovered",
                    preview: "hovered"
                },
                {
                    title: "Hovered, its hint above",
                    preview: "hovered",
                    above: true
                }
            ]

            Named {
                id: group

                required property var modelData

                title: group.modelData.title

                K.Flow {
                    gap: K.Tokens.space.s16

                    Repeater {
                        model: Object.keys(root.kinds)

                        Every {
                            required property string modelData

                            kind: modelData
                            preview: group.modelData.preview
                            above: group.modelData.above === true
                        }
                    }
                }
            }
        }

        Named {
            title: "What they show"

            K.Flow {
                gap: K.Tokens.space.s16

                GlassStrip {
                    Status {
                        icons: "balance lan"
                        battery: ""
                    }
                }

                GlassStrip {
                    Status {
                        battery: "battery_0_bar"
                        share: "8%"
                        tint: K.Tokens.color.error
                    }
                }

                GlassStrip {
                    Status {
                        battery: "battery_charging_full"
                        tint: K.Tokens.color.primary
                    }
                }

                GlassStrip {
                    Status {
                        icons: "balance signal_wifi_4_bar"
                        battery: ""
                    }
                }

                GlassStrip {
                    Bell {
                        icon: "notifications_off"
                        badged: true
                    }
                }

                GlassStrip {
                    Bell {
                        icon: "notifications_off"
                    }
                }

                Repeater {
                    model: ["PL-prog", Samples.translated("PL-prog")]

                    GlassStrip {
                        id: named

                        required property string modelData

                        Layout {
                            code: named.modelData
                        }
                    }
                }

                GlassStrip {
                    Awake {
                        cup: false
                        action: "bedtime"
                        remaining: "10:04"
                    }
                }

                GlassStrip {
                    Recording {
                        words: "9:55"
                    }
                }

                GlassStrip {
                    Recording {
                        words: "9:59"
                        changing: true
                    }
                }

                GlassStrip {
                    Awake {
                        cup: false
                        action: "schedule"
                        remaining: "3 d"
                    }
                }

                GlassStrip {
                    Recording {
                        words: "1:04:09"
                    }
                }

                GlassStrip {
                    Tray {}
                }
            }
        }

        Named {
            title: "The system monitor"

            K.Flow {
                gap: K.Tokens.space.s16

                GlassStrip {
                    Monitor {
                        look: "bars"
                    }
                }

                GlassStrip {
                    Monitor {
                        look: "bars"
                        readings: root.readings.slice(0, 1)
                    }
                }

                GlassStrip {
                    Monitor {
                        look: "sparklines"
                    }
                }

                GlassStrip {
                    Monitor {
                        readings: root.readings.slice(0, 1)
                    }
                }

                GlassStrip {
                    Monitor {
                        readings: root.readings.slice(0, 2)
                    }
                }

                GlassStrip {
                    Monitor {
                        readings: [root.readings[0], root.reading(2, {
                                text: "82°",
                                level: 1
                            })]
                    }
                }

                GlassStrip {
                    Monitor {
                        fullDisk: true
                        readings: [root.reading(0, {
                                text: "97%",
                                level: 2
                            }), root.readings[1]]
                    }
                }

                GlassStrip {
                    Monitor {
                        offering: true
                    }
                }

                GlassStrip {
                    Monitor {
                        offering: true
                        tooltip: "CPU 37%  ·  61 °C  ·  RAM 11.2 GB of 15.6 GB"
                    }
                }

                GlassStrip {
                    Monitor {
                        changing: true
                    }
                }

                GlassStrip {
                    Rings {
                        loads: [
                            {
                                share: 0.37,
                                level: 0
                            },
                            {
                                share: 0.88,
                                level: 1
                            },
                            {
                                share: 0.61,
                                level: 0
                            }
                        ]
                    }
                }

                GlassStrip {
                    Rings {
                        loads: [
                            {
                                share: 0.97,
                                level: 2
                            },
                            {
                                share: 0.71,
                                level: 0
                            },
                            {
                                share: 0.61,
                                level: 0
                            }
                        ]
                    }
                }
            }
        }

        Named {
            title: "Status on a narrow bar"

            K.Flow {
                gap: K.Tokens.space.s16

                Repeater {
                    model: ["balance signal_wifi_4_bar bluetooth", "signal_wifi_4_bar bluetooth", "bluetooth", ""]

                    GlassStrip {
                        id: shed

                        required property string modelData

                        Status {
                            icons: shed.modelData
                            share: ""
                        }
                    }
                }
            }
        }

        Named {
            title: "On air"

            K.Flow {
                gap: K.Tokens.space.s16

                Repeater {
                    model: [
                        {
                            tone: "sharing",
                            icon: "desktop_windows",
                            count: 1
                        },
                        {
                            tone: "sharing",
                            icon: "app_window",
                            count: 1
                        },
                        {
                            tone: "sharing",
                            icon: "screenshot_region",
                            count: 1
                        },
                        {
                            tone: "sharing",
                            icon: "desktop_windows",
                            count: 2
                        },
                        {
                            tone: "sharing",
                            icon: "desktop_windows",
                            count: 3
                        },
                        {
                            tone: "camera",
                            icon: "video",
                            count: 1
                        },
                        {
                            tone: "camera",
                            icon: "video",
                            count: 2
                        },
                        {
                            tone: "sharing",
                            icon: "desktop_windows",
                            count: 1,
                            changing: true
                        }
                    ]

                    GlassStrip {
                        id: air

                        required property var modelData

                        OnAir {
                            tone: air.modelData.tone
                            icon: air.modelData.icon
                            count: air.modelData.count
                            changing: air.modelData.changing === true
                        }
                    }
                }
            }
        }

        // Far enough apart for their hints.
        Named {
            title: "Their hints"

            K.Grid {
                weights: [1, 1]
                gap: K.Tokens.space.s40

                Bell {
                    tooltip: "No new notifications"
                    preview: "hovered"
                }

                OnAir {
                    tone: "sharing"
                    icon: "desktop_windows"
                    tooltip: "Sharing the left screen · Chromium"
                    preview: "hovered"
                }

                OnAir {
                    tone: "camera"
                    icon: "video"
                    tooltip: "Camera · Discord"
                    preview: "hovered"
                }

                Repeater {
                    model: ["fix", Samples.translated("issue-228-live-preview")]

                    Lone {
                        id: branch

                        required property string modelData

                        icon: "code"
                        colour: K.Tokens.color.cold
                        tone: "preview"
                        tooltip: `Live preview of feature/${branch.modelData}. Click to go back to the release`
                        preview: "hovered"
                    }
                }
            }
        }

        // Beside the edge of what cuts them, which their hints move aside to stay within.
        Named {
            title: "Near an edge"

            Cut {
                Recording {
                    hintAbove: true
                    preview: "hovered"
                }

                Awake {
                    hintAbove: true
                    preview: "hovered"
                }
            }

            Cut {
                OnAir {
                    tone: "sharing"
                    icon: "desktop_windows"
                    tooltip: "Sharing the left screen · Chromium"
                    hintAbove: true
                    preview: "hovered"
                }

                OnAir {
                    tone: "camera"
                    icon: "video"
                    tooltip: "Camera · Discord"
                    hintAbove: true
                    preview: "hovered"
                }
            }

            Cut {
                inset: K.Tokens.space.s48

                OnAir {
                    tone: "sharing"
                    icon: "desktop_windows"
                    tooltip: "Sharing the left screen · Chromium"
                    preview: "hovered"
                }
            }
        }

        Named {
            title: "Its card open"

            GlassStrip {
                lit: opened
                opened: true

                Bell {}

                Status {
                    id: opened
                }
            }
        }
    }
}
