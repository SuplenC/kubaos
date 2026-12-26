pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../../../config/quickshell/modules/powermenu" as P
import "../../../config/quickshell/modules/powermenu/room.js" as Room
import "../../../config/quickshell/modules/powermenu/facts.js" as Facts

// The "Shell only" page's power menu: the Power menu page's samples (`design/mockups/src/pages/
// shell/power-menu.ts`), each on a screen of the page's size, its desktop the Lock template at the
// room's numbers as each move leaves them (`room.js`), its three windows, the lights over them and
// the card (`PowerCard`) with the page's words; then the room gone dark under the boot splash's
// sign as it goes out, and black.
K.Section {
    id: root

    // design-allow(size): a sample's room, as the page's.
    readonly property real screenWidth: 1536
    // design-allow(size): a sample's room, as the page's.
    readonly property real screenHeight: 960
    readonly property var actions: [
        {
            icon: "lock",
            name: "Lock",
            key: "L",
            held: false
        },
        {
            icon: "bedtime",
            name: "Suspend",
            key: "S",
            held: false
        },
        {
            icon: "logout",
            name: "Log out",
            key: "O",
            held: true
        },
        {
            icon: "restart_alt",
            name: "Restart",
            key: "R",
            held: true
        },
        {
            icon: "power_settings_new",
            name: "Shut down",
            key: "D",
            held: true
        }
    ]
    // The page's desktop: kitty and Zed hold on in the samples with unsaved work.
    readonly property var windows: [
        {
            glyph: "terminal",
            title: "kitty — ~/kubaos",
            line: "cargo build --release",
            why: "Still running cargo build."
        },
        {
            glyph: "code",
            title: "Zed — main.rs",
            line: "let menu = PowerMenu::new();",
            why: "Changes to main.rs aren't saved."
        },
        {
            glyph: "folder",
            title: "Files — Pictures",
            line: "wallpapers, shots, notes.md",
            why: ""
        }
    ]
    // The apps that won't quit: Zed with its icon (a symbol stands in for it), kitty with none, so
    // its initial.
    readonly property var unsaved: [
        {
            who: "Zed",
            why: "Changes to main.rs aren't saved.",
            icon: "code",
            address: "zed"
        },
        {
            who: "kitty",
            why: "Still running cargo build.",
            icon: "",
            address: "kitty"
        }
    ]
    readonly property var calm: ({
            uptime: 273600,
            battery: {
                percentage: 0.87,
                icon: "battery_full",
                asleep: "about 9 days asleep"
            },
            windows: 3,
            waiting: true,
            start: 40,
            blocking: []
        })

    title: "Power menu"
    description: "The desktop behind the card playing what each action would do: opened, each tile looked at, Restart with nothing waiting, a tile's tooltip, unsaved work and the apps that won't quit; then the room gone dark under the boot splash's sign as it goes out a group at a time, and black."

    function ms(name: string): real {
        return name === "instant" ? 0 : K.Tokens.duration[name];
    }

    function value(v: var): real {
        if (typeof v !== "string")
            return v;
        return v === "behind" ? K.Tokens.scale.behind : K.Tokens.opacity[v];
    }

    // The room's numbers once `tracks` have played `elapsed` milliseconds in (all of them by
    // default), from the desktop at rest with three windows.
    function at(tracks: var, elapsed: real): var {
        const timed = Room.timed(tracks, root.ms);
        const ease = (c, share) => K.LockMoves.eased(K.Tokens.easing[c], share);
        return Object.assign(Room.rest(3), Room.at(timed, elapsed < 0 ? Room.length(timed) : elapsed, root.value, ease, K.Tokens.neon.strike));
    }

    // The card open on the look at `index` (-1 for none), with `stays` the windows that won't quit.
    function looked(index: int, stays: var): var {
        const opened = root.at(Room.opening(false), -1);
        if (index < 0)
            return opened;
        return Object.assign(opened, root.at(Room.previewing(index, 3, stays, false), -1), {
            push: opened.push,
            size: opened.size
        });
    }

    // The room gone dark for Shut down, `elapsed` milliseconds into its going down.
    function down(elapsed: real): var {
        return root.at(Room.goingDown(3, false, true), elapsed);
    }

    // A screen of the page: the room at `numbers`, the card at `current` with its words.
    component Screen: Item {
        id: screen

        property var numbers: root.looked(-1, [])
        property int current: 0
        property bool keyed: false
        property bool blocked: false
        property var known: root.calm
        property string said: Facts.lead(screen.current, screen.known)
        property bool card: true

        readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

        implicitWidth: root.screenWidth
        implicitHeight: root.screenHeight
        clip: true

        K.Lock {
            id: lock

            readonly property string path: "../../../design/mockups/src/assets/lock/shinjuku-purple-hour"

            anchors.fill: parent
            held: true
            phase: "desktop"
            given: screen.numbers
            picture: Qt.resolvedUrl(`${lock.path}.jpg`)
            cutout: Qt.resolvedUrl(`${lock.path}-cutout.webp`)
            plate: Qt.resolvedUrl(`${lock.path}-plate.webp`)
            time: "21:47"
            place: "東京・月曜日"
            date: "Monday, 2 November"
            kanji: "月"
            barDate: "Mon 2 Nov"
            barDay: "Mon 2"
            whole: "Monday, 2 November 2026"
            weatherSymbol: "fair_night"
            temperature: "18°"

            // The desktop's windows, a third of the row each in whole device pixels, the last
            // taking what is left, each as the room dresses it: faded, dropped, or lit for one
            // that won't quit.
            Row {
                id: row

                readonly property real share: Math.floor((row.width - 2 * K.Tokens.size.gap) / 3 * screen.dpr) / screen.dpr

                x: K.Tokens.size.gap
                y: lock.deskTop
                width: lock.width - 2 * K.Tokens.size.gap
                height: lock.height - lock.deskTop - K.Tokens.size.gap
                spacing: K.Tokens.size.gap

                Repeater {
                    model: root.windows

                    delegate: Window {
                        required property var modelData
                        required property int index

                        // design-allow(size): two windows' shares beside the third, a count.
                        width: index < 2 ? row.share : row.width - 2 * (row.share + K.Tokens.size.gap)
                        glyph: modelData.glyph
                        title: modelData.title
                        line: modelData.line
                        why: modelData.why
                        opacity: screen.numbers[`w${index}`] ?? 1
                        drop: screen.numbers[`drop${index}`] ?? 0
                        refuse: screen.numbers[`refuse${index}`] ?? 0
                    }
                }
            }
        }

        // The lights going down over the desktop, under the card.
        Rectangle {
            anchors.fill: parent
            color: K.Tokens.color.scrim
            opacity: screen.numbers.dark
        }

        K.Desk {
            id: desk

            anchors.fill: parent

            K.Sheet {
                desk: desk
                edge: "bottom"
                // Shown at rest, without the motion that brings it.
                shown: screen.card
                progress: 1
                takesFocus: false
                animateSize: false
                showing: screen.numbers.sheet
                contentWidth: (K.Tokens.size.power_tile + K.Tokens.space.s8) * root.actions.length - K.Tokens.space.s8 + K.Tokens.space.s16 * 2
                contentHeight: card.implicitHeight

                P.PowerCard {
                    id: card

                    width: parent.width
                    actions: root.actions
                    current: screen.current
                    keyed: screen.keyed
                    blocked: screen.blocked
                    still: screen.blocked
                    said: screen.said
                    facts: Facts.facts(screen.current, screen.known)
                    blocking: root.unsaved
                }
            }
        }

        P.PowerSplash {
            anchors.fill: parent
            numbers: screen.numbers
            folder: Qt.resolvedUrl("../../../system/files/plymouth/kubaos").toString().replace("file://", "")
        }
    }

    // A window of the desktop on the shell's glass: its symbol and name, a line, and for one that
    // won't quit its warning tube and why, as the stills dress a window that won't quit.
    component Window: Item {
        id: window

        property string glyph
        property string title
        property string line
        property string why
        property real drop: 0
        property real refuse: 0

        height: parent.height

        K.Glass {
            width: window.width
            height: window.height
            y: window.drop * K.Tokens.space.s64
            radius: K.Tokens.radius.surface

            Column {
                x: K.Tokens.space.s16
                y: K.Tokens.space.s16
                spacing: K.Tokens.space.s8

                // The symbol centred down the title's line on a whole device pixel.
                K.Row {
                    gap: K.Tokens.space.s8
                    align: "centre"

                    K.Icon {
                        name: window.glyph
                        size: K.Tokens.type.small.icon
                        color: K.Tokens.color.on_surface_variant
                    }

                    K.Text {
                        text: window.title
                        style: K.Tokens.type.body_strong
                    }
                }

                K.Text {
                    text: window.line
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                }
            }

            K.FocusRing {
                anchors.fill: parent
                tone: "warning"
                controlRadius: K.Tokens.radius.surface
                shown: window.refuse > 0
                opacity: window.refuse
            }

            K.Chip {
                x: parent.width - width - K.Tokens.space.s12
                y: K.Tokens.space.s12
                visible: window.why !== ""
                opacity: window.refuse
                text: window.why
                room: window.width - 2 * K.Tokens.space.s12
                icon: "warning"
                kind: "Warning"
                tabStop: false
            }
        }
    }

    K.Stack {
        gap: K.Tokens.space.s24

        // Opened: the keyboard on Lock, nothing played yet.
        Screen {}

        Screen {
            numbers: root.looked(0, [])
        }

        Screen {
            current: 1
            numbers: root.looked(1, [])
        }

        Screen {
            current: 2
            numbers: root.looked(2, [])
        }

        // The lights mid-cycle, an update waiting.
        Screen {
            current: 3
            numbers: Object.assign(root.looked(3, []), root.at(Room.cycling(), K.Tokens.duration.medium + K.Tokens.duration.long / 2))
        }

        Screen {
            current: 3
            numbers: Object.assign(root.looked(3, []), root.at(Room.cycling(), K.Tokens.duration.medium + K.Tokens.duration.long / 2))
            known: Object.assign({}, root.calm, {
                waiting: false
            })
        }

        Screen {
            current: 4
            numbers: root.looked(4, [])
        }

        // A tile's tooltip: its name, held or not, and its letter.
        Screen {
            current: 4
            keyed: true
            numbers: root.looked(4, [])
        }

        // Unsaved work, looked at: the windows that won't quit stay lit.
        Screen {
            current: 2
            numbers: root.looked(2, [true, true, false])
            known: Object.assign({}, root.calm, {
                blocking: root.unsaved
            })
        }

        // Held to the end with unsaved work: the blocker.
        Screen {
            current: 4
            blocked: true
            numbers: root.looked(4, [true, true, false])
            known: Object.assign({}, root.calm, {
                blocking: root.unsaved
            })
            said: Facts.waitingOn(2)
        }

        // Gone dark, the sign lit; OS and Kuba out; only ク still lit; black.
        Screen {
            card: false
            numbers: root.down(K.Tokens.duration.long + K.Tokens.duration.slow / 2)
        }

        Screen {
            card: false
            numbers: root.down(K.Tokens.duration.long + K.Tokens.duration.slow + K.Tokens.duration.short * 2 + K.Tokens.duration.medium)
        }

        Screen {
            card: false
            numbers: root.down(K.Tokens.duration.long + K.Tokens.duration.slow + K.Tokens.duration.short * 4 + K.Tokens.duration.medium)
        }

        Screen {
            card: false
            numbers: root.down(-1)
        }
    }
}
