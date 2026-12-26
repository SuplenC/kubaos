import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import "fit.js" as Fit

// The bar along the screen's top, its items flat on the glass in groups parted by hairlines. At the
// start the Command menu's button and the workspaces, then what you're doing: the live preview
// (while the home is built from a KubaOS checkout), recording, Keep awake and a scheduled action,
// the Proxy, the keyboard layout (with two or more) and the update marker, each while there is one,
// the focused window's title, and now playing, beside the clock. The clock's time on the screen's
// exact centre. At the end what opens a card: the timers and alarms, the counters, the tray, the
// system monitor, the mute pill, the bell and status.
//
// The layouts (`layout`) hold the same items: "bar", a band `size.bar` tall flush with the
// screen's edges; "floating", one strip `size.bar_strip` tall, its ends round, `size.gap` from the
// top and the sides; "islands", the Command menu's button, the left, the clock and the right each a
// strip of its own.
//
// As it narrows its parts give way in one order (`fit.js`), each side keeping `space.s40` clear of
// the clock, or now playing `space.s8`: first the quiet items fold into the ⋯ (`MoreItem`).
//
// The edge light lies under what the pointer is on; under an item whose card is open it is the
// card's own (`K.Sheet`).
Item {
    id: root

    required property ShellScreen screen
    required property QsWindow window
    property string layout: "bar"
    // False while the bar is slid away over a full-screen window: what moves on it holds still.
    property bool seen: true
    // The pointer has rested on the bell: the frame shows the peek.
    readonly property bool bellPeeking: bell.peeking
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    // The items whose cards open under them, the ⋯ for one folded into it.
    readonly property alias clock: clock
    readonly property Item counters: countersPill.folded ? more : countersPill
    readonly property Item timeKeeping: timeKeepingPill.folded ? more : timeKeepingPill
    readonly property Item sysmon: root.shown.rings ? rings : sysmonPill
    readonly property alias mute: mutePill
    readonly property alias bell: bell
    readonly property alias status: status
    // The panel open on this screen, and the item it stands under, which needs no light of the
    // pointer's.
    readonly property string panel: Panels.screen === root.screen ? Panels.current : ""
    readonly property Item opened: ({
            clock: clock.openHalf,
            counters: root.counters,
            timekeeping: root.timeKeeping,
            sysmon: root.sysmon,
            audio: mutePill,
            notifications: bell,
            controlcenter: status
        })[root.panel] ?? null
    readonly property Item pointed: doing.pointed ?? playing.pointed ?? clock.pointed ?? apps.pointed ?? monitor.pointed ?? muting.pointed ?? ending.pointed ?? lastly.pointed

    readonly property bool band: root.layout === "bar"
    readonly property bool islands: root.layout === "islands"
    readonly property real gap: K.Look.snap(K.Tokens.size.gap, root.dpr)
    // How far from the screen's edges the glass stands, and how far in from its ends the items do.
    readonly property real out: root.band ? 0 : root.gap
    readonly property real pad: root.band ? root.gap : K.Tokens.space.s4
    readonly property real clear: K.Tokens.space.s40
    // How far the title may reach: to the clock's clear space, less an island's ends and the gap
    // between the two.
    readonly property real titleReach: Math.max(0, middle.x + clock.x - start.x - left.x - title.x - root.clear - (root.islands ? 2 * root.pad + root.gap : 0))
    // Where the glass ends at the bottom, which the cards hang under, in every layout alike.
    readonly property real foot: root.band ? K.Tokens.size.bar : root.out + K.Tokens.size.bar_strip
    // The glass's pieces, for the window's input: one, or an island per group.
    readonly property list<Item> pieces: root.islands ? [start, middle, end, commandIsland] : [start]

    // The start's room, by eye: from the glass's end to the Command menu button, from there to the
    // hairline after it, and from that, or an island's end, to the workspaces, whose first mark
    // starts inside its cell. Each is a whole device pixel.
    readonly property real markInset: (K.Tokens.size.bar_row - K.Tokens.size.bar_mark) / 2
    readonly property real beforeCommand: K.Look.snap(K.Tokens.size.bar_start - root.markInset - root.pad, root.dpr)
    readonly property real afterCommand: K.Look.snap(K.Tokens.size.bar_mark_air - root.markInset, root.dpr)
    readonly property real beforeWorkspaces: K.Look.snap(K.Tokens.size.bar_start - workspaces.ink - (root.islands ? root.pad : 0), root.dpr)
    // After workspaces that end in a borrowed group's own hairline, which stands in the middle of its
    // room: what follows is `space.s12` from it.
    readonly property real afterRuled: K.Look.snap(K.Tokens.space.s12 - K.Tokens.space.s20 / 2, root.dpr)

    // What the bar shows at this width.
    readonly property var shown: Fit.fit({
        left: root.width / 2 - root.out - root.pad - (root.islands ? 2 * root.pad + root.gap + K.Tokens.size.bar_strip - root.pad + root.gap : 0),
        right: root.width / 2 - root.out - root.pad - (root.islands ? 2 * root.pad + root.gap : 0),
        clear: root.clear,
        titleLeast: 2 * K.Tokens.space.s48,
        gap: K.Tokens.space.s8,
        rule: root.ruleWidth,
        start: root.beforeWorkspaces + workspaces.restWidth + (root.islands ? 0 : root.beforeCommand + command.width + root.afterCommand + K.Look.hairline(root.dpr)),
        reach: name => workspaces.reachOf(name),
        startRule: lone => workspaces.ruled ? root.afterRuled : root.ruleWidth(false, lone),
        doing: doing.items.filter(item => item.wanted).map(item => ({
                    width: item.implicitWidth,
                    lone: item.lone,
                    quiet: item !== recording,
                    recording: item === recording
                })),
        apps: [timeKeepingPill, countersPill, tray].filter(item => item.wanted).map(item => ({
                    width: item.implicitWidth,
                    lone: item.lone,
                    quiet: true
                })),
        more: more.implicitWidth,
        monitor: sysmonPill.wanted ? {
            numbers: sysmonPill.restWidth,
            rings: rings.implicitWidth
        } : null,
        bell: bell.wanted ? bell.implicitWidth : 0,
        playing: playing.wanted ? {
            wide: playing.extent(false),
            folded: playing.extent(true)
        } : null,
        titleWidth: title.title === "" ? 0 : title.lead + K.Advances.of(K.Tokens.type.body_strong, /[^\x00-\x7f]/.test(title.title), title.title),
        songRoom: K.Tokens.size.now_playing,
        mute: {
            both: mutePill.extent(false),
            mic: mutePill.extent(true)
        },
        status: shed => status.extent(shed),
        clock: (seal, date, weather, recording) => clock.extents(seal, date, weather, recording)
    })
    // The quiet items there are, which the ⋯ holds once they fold.
    readonly property var quiet: [timeKeepingPill, countersPill, update, preview, idle, proxy, keyboard].filter(item => item.wanted)

    // The last of `groups` that holds anything, which a hairline after it follows.
    function lastHolding(groups: var): Item {
        for (let index = groups.length - 1; index >= 0; index--) {
            if (groups[index].holds)
                return groups[index];
        }
        return null;
    }

    // How far down what is `height` tall starts, centred in the glass.
    function centred(height: real): real {
        return K.Look.centre(start.height - height, root.dpr);
    }

    // The room a hairline between two groups takes, as a `Rule` does.
    function ruleWidth(afterLone: bool, beforeLone: bool): real {
        return 2 * K.Tokens.space.s12 + K.Look.hairline(root.dpr) - (afterLone ? K.Tokens.space.s4 : 0) - (beforeLone ? K.Tokens.space.s4 : 0);
    }

    implicitHeight: root.foot

    // A group's piece of the glass: an island of its own, or all of it.
    component Piece: Item {
        id: piece

        // How wide its items are, which an island is `pad` wider than at both ends.
        property real holds: 0
        // Where its light stops: where its rounded ends begin to curve.
        readonly property real curve: root.band ? 0 : piece.height / 2

        y: root.out
        width: root.islands ? piece.holds + root.pad * 2 : root.width - root.out * 2
        height: root.foot - root.out

        K.Glass {
            anchors.fill: parent
            visible: root.islands || piece === start
            radius: root.band ? 0 : K.Tokens.radius.full
            flush: root.band
        }
    }

    component Space: Item {
        height: K.Tokens.size.bar_row
    }

    // The Command menu button's round island, as wide as it is tall.
    Piece {
        id: commandIsland

        x: root.out
        holds: commandIsland.height - root.pad * 2
        visible: root.islands
    }

    Piece {
        id: start

        x: root.out + (root.islands ? commandIsland.width + root.gap : 0)
        // Now playing, ending an island of its own after the title.
        holds: left.width + (root.islands && playing.shows ? K.Tokens.space.s8 + playing.width : 0)

        Row {
            id: left

            x: root.pad
            y: root.centred(K.Tokens.size.bar_row)

            Space {
                visible: !root.islands
                width: root.beforeCommand
            }

            Item {
                id: commandRoom

                visible: !root.islands
                width: command.width
                height: command.height
            }

            Rule {
                visible: !root.islands
                before: root.afterCommand
                after: 0
            }

            Space {
                width: root.beforeWorkspaces
            }

            Workspaces {
                id: workspaces

                y: K.Look.centre(left.height - height, root.dpr)
                screen: root.screen

                // What the fit picks reaches the row at the end of the turn: the fit reads the
                // row's width, which reads its entries, which read `named`, so a direct binding
                // would be a loop whenever both change at once, as a carry does.
                Binding on named {
                    value: root.shown.name
                    delayed: true
                }
            }

            Rule {
                visible: doing.holds
                drawn: !workspaces.ruled
                beforeLone: doing.startsLone
                before: workspaces.ruled ? 0 : K.Tokens.space.s12
                after: workspaces.ruled ? root.afterRuled : K.Tokens.space.s12 - (doing.startsLone ? K.Tokens.space.s4 : 0)
            }

            Group {
                id: doing

                PreviewIndicator {
                    id: preview

                    folded: root.shown.quiet
                }

                RecordingIndicator {
                    id: recording

                    folded: root.shown.merged
                }

                IdleIndicator {
                    id: idle

                    folded: root.shown.quiet
                }

                ProxyIndicator {
                    id: proxy

                    folded: root.shown.quiet
                }

                KeyboardLayout {
                    id: keyboard

                    folded: root.shown.quiet
                }

                UpdateIndicator {
                    id: update

                    folded: root.shown.quiet
                }
            }

            Rule {
                visible: title.visible
                drawn: doing.holds || !workspaces.ruled
                afterLone: doing.endsLone
                before: !doing.holds && workspaces.ruled ? 0 : K.Tokens.space.s12 - (doing.endsLone ? K.Tokens.space.s4 : 0)
                after: !doing.holds && workspaces.ruled ? root.afterRuled : K.Tokens.space.s12
            }

            ActiveWindow {
                id: title

                y: K.Look.centre(left.height - height, root.dpr)
                visible: title.title !== "" && root.shown.title
                // Up to the clock's clear space, and an island's ends and the gap between the two, or
                // `space.s8` before now playing. In islands now playing follows the title, so its
                // room is measured from the clock, never from now playing, which would only shrink.
                room: !playing.shows ? root.titleReach : root.islands ? Math.max(0, root.titleReach - playing.width - K.Tokens.space.s8) : Math.max(0, playing.x - left.x - title.x - K.Tokens.space.s8)
                screen: root.screen
            }
        }
    }

    // Now playing ends the start `space.s8` from the clock, as a pill of the clock's own would stand:
    // the clear space is for the title, which it keeps from the clock. In islands it follows the
    // title in the start's island.
    NowPlaying {
        id: playing

        parent: start
        x: root.islands ? left.x + left.width + K.Tokens.space.s8 : K.Look.snap(middle.x + clock.x - start.x - K.Tokens.space.s8 - playing.width, root.dpr)
        y: root.centred(K.Tokens.size.bar_row)
        window: root.window
        screen: root.screen
        unseen: !root.seen
        compact: root.shown.playing === "folded"
        // Gone from a bar too narrow for it: laid out still, drawn nowhere.
        folded: root.shown.playing === "none"
    }

    K.CommandButton {
        id: command

        x: root.islands ? commandIsland.x + K.Look.centre(commandIsland.width - width, root.dpr) : start.x + left.x + commandRoom.x
        y: root.out + root.centred(height)
        open: MenuRequests.shown
        tooltip: "Command menu"
        onActivated: MenuRequests.toggle()
    }

    Piece {
        id: middle

        x: root.islands ? clock.place - root.pad : root.out
        holds: clock.width

        Clock {
            id: clock

            // Where it starts for its time to stand on the screen's middle, whatever it shows: the
            // time's place is the pill's own to say.
            readonly property real place: K.Look.snap(root.width / 2 - clock.capsuleMiddle, root.dpr)

            x: clock.place - middle.x
            y: root.centred(clock.height)
            seal: root.shown.seal
            dateShown: root.shown.date
            weather: root.shown.weather
            recording: root.shown.merged && recording.wanted
            open: root.panel === "clock" ? Time.view : ""
        }
    }

    Piece {
        id: end

        x: root.width - root.out - width
        holds: right.width

        Row {
            id: right

            anchors.right: parent.right
            y: root.centred(K.Tokens.size.bar_row)
            anchors.rightMargin: root.pad

            Group {
                id: apps

                TimeKeepingPill {
                    id: timeKeepingPill

                    folded: root.shown.quiet
                }

                CountersPill {
                    id: countersPill

                    folded: root.shown.quiet
                }

                Tray {
                    id: tray

                    window: root.window
                    folded: root.shown.quiet
                }

                MoreItem {
                    id: more

                    wanted: root.quiet.length > 0 || tray.wanted
                    folded: !root.shown.quiet
                    tray: tray
                    items: root.quiet
                }
            }

            Rule {
                visible: apps.holds && monitor.holds
                afterLone: apps.endsLone
                beforeLone: monitor.startsLone
            }

            Group {
                id: monitor

                SysmonPill {
                    id: sysmonPill

                    folded: root.shown.rings
                }

                SysmonRings {
                    id: rings

                    folded: !root.shown.rings
                }
            }

            Rule {
                readonly property Item prior: root.lastHolding([apps, monitor])

                visible: muting.holds && prior !== null
                afterLone: prior?.endsLone ?? false
                beforeLone: muting.startsLone
            }

            Group {
                id: muting

                MutePill {
                    id: mutePill

                    micOnly: root.shown.micOnly
                }
            }

            Rule {
                readonly property Item prior: root.lastHolding([apps, monitor, muting])

                visible: ending.holds && prior !== null
                afterLone: prior?.endsLone ?? false
                beforeLone: ending.startsLone
            }

            Group {
                id: ending

                Bell {
                    id: bell
                }
            }

            Rule {
                readonly property Item prior: root.lastHolding([apps, monitor, muting, ending])

                visible: prior !== null
                afterLone: prior?.endsLone ?? false
                beforeLone: lastly.startsLone
            }

            Group {
                id: lastly

                Status {
                    id: status

                    shed: root.shown.shed
                }
            }
        }
    }

    K.EdgeRail {
        host: root
        foot: root.foot
        under: root.pointed === root.opened ? null : root.pointed
    }
}
