pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "notes.js" as Notes

// The "Shell only" page's notification surfaces, as their mockup pages draw them
// (`design/mockups/src/pages/shell/`): the notifications panel in its variants and states, the
// bell's peek, and the popup stack.
K.Section {
    id: root

    // The popup stack as a burst from four apps leaves it, newest first, and each one's time left.
    readonly property var settled: [Notes.battery, Notes.three, Notes.changed(Notes.kubaTwo, {
            main: "Reply"
        }), Notes.build]
    readonly property var times: [0.95, 0.8, 0.55, 0.3]
    // The peek's groups: the three most recent apps with anything unread.
    readonly property var peeked: [Notes.slack, [Notes.build], Notes.signal.map(note => Notes.changed(note, {
                unread: true
            }))]

    title: "Notification surfaces"
    description: "The notifications panel: New and Earlier with the keyboard on a group, all read, silenced, a card unfolded, a group previewed and opened, the keys' card, nothing, one, many and a card's menu. The bell's peek: three apps and more, nothing past it, a group previewed, a group opened, opened past its room and scrolled to its end. The popup stack: one, four apps, several from one app, one under the pointer, with the keyboard and opened, a critical one among them, and five apps."

    K.Flow {
        gap: K.Tokens.space.s24

        NotificationsPanel {
            selected: 0
        }

        NotificationsPanel {
            subtitle: "All read"
            sections: [
                {
                    label: "Earlier",
                    groups: [Notes.signal, Notes.kubaos]
                }
            ]
        }

        NotificationsPanel {
            subtitle: "Silenced until you turn it off"
            dnd: true
        }

        NotificationsPanel {
            selected: 1
        }

        NotificationsPanel {
            selected: 1
            unfolded: 1
        }

        NotificationsPanel {
            fanned: 0
        }

        NotificationsPanel {
            keys: true
        }

        NotificationsPanel {
            subtitle: "Silence is golden"
            sections: []
        }

        NotificationsPanel {
            subtitle: "1 new"
            sections: [
                {
                    label: "New",
                    groups: [[Notes.build]]
                }
            ]
        }

        NotificationsPanel {
            opened: [0, 2, 3]
        }

        // A card's right-click menu, on a card of its own under the bell.
        Corner {
            id: menuCorner

            itemEnd: K.Tokens.space.s64 + K.Tokens.space.s32 + K.Tokens.space.s8
            itemWidth: K.Tokens.space.s24
            contentWidth: menuPopover.implicitWidth
            contentHeight: menuPopover.implicitHeight
            panel: K.Popover {
                id: menuPopover

                menu: true
                fixedWidth: K.Tokens.size.menu

                K.Menu {
                    currentIndex: 0
                    entries: [
                        {
                            text: "Open"
                        },
                        {
                            text: "Open log"
                        },
                        {
                            separator: true
                        },
                        {
                            text: "Open"
                        },
                        {
                            text: "Dismiss"
                        },
                        {
                            text: "Clear all",
                            danger: true
                        }
                    ]
                }
            }
        }

        Peek {}

        Peek {
            groups: [[Notes.build]]
            more: 0
        }

        Peek {
            more: 4
        }

        Peek {
            fanned: true
        }

        Peek {
            opened: true
        }

        Peek {
            opened: true
            implicitHeight: K.Tokens.size.app_min_height
        }

        Peek {
            opened: true
            down: 1
            implicitHeight: K.Tokens.size.app_min_height
        }

        Popups {
            notes: [Notes.build]
            times: [0.6]
        }

        Popups {}

        Popups {
            notes: [Notes.three]
            times: [0.6]
        }

        Popups {
            pointed: 1
        }

        Popups {
            lit: 1
        }

        Popups {
            opened: 1
        }

        Popups {
            notes: [Notes.critical, Notes.three, Notes.build]
            times: [1, 0.8, 0.55]
        }

        Popups {
            notes: [Notes.update, Notes.battery, Notes.three, Notes.changed(Notes.kubaTwo, {
                    main: "Reply"
                }), Notes.build]
            times: [1, 0.9, 0.7, 0.5, 0.3]
        }

        Popups {
            notes: [Notes.build, Notes.ola]
            times: [0.7, 0.7]
        }
    }

    // The bell's peek: its groups, `space.s8` apart and `space.s16` inside, then +N more, Mark all
    // read and Clear.
    component Peek: Corner {
        id: peek

        property var groups: root.peeked
        property int more: 1
        // The first group previewed, the others and the footer sitting back, gone where it covers
        // them.
        property bool fanned: false
        // The first group opened in place.
        property bool opened: false
        // How far down its groups are scrolled, a share of the way.
        property real down: 0
        readonly property Item lifted: peek.fanned && peekGroups.count > 0 ? peekGroups.itemAt(0) : null

        // How much of a row from `top` down `height` shows behind the preview.
        function behind(top: real, height: real): real {
            const lifted = peek.lifted;
            if (!lifted)
                return 1;
            const covered = top < lifted.y + lifted.extent && top + height > lifted.y;
            return 1 - (covered ? 1 : K.Tokens.opacity.recede) * lifted.recede;
        }

        itemEnd: K.Tokens.space.s64 + K.Tokens.space.s32 + K.Tokens.space.s8
        itemWidth: K.Tokens.space.s24
        implicitHeight: K.Tokens.size.app_height
        contentWidth: K.Tokens.size.panel
        contentHeight: peekBody.implicitHeight

        panel: Item {
            id: peekBody

            implicitWidth: K.Tokens.size.panel
            implicitHeight: peekScroll.y + peekScroll.height + K.Tokens.space.s8 + peekFooter.height + K.Tokens.space.s16

            // Its groups, which scroll where an opened one leaves them taller than the room.
            K.Scroll {
                id: peekScroll

                x: K.Tokens.space.s16
                y: K.Tokens.space.s16
                width: peekBody.implicitWidth - K.Tokens.space.s16 * 2
                height: Math.min(peekScroll.natural, Math.max(0, peek.tallest - K.Tokens.space.s16 * 2 - K.Tokens.space.s8 - peekFooter.height))
                roomAbove: K.Tokens.space.s16
                startsCard: true
                roomBelow: K.Tokens.space.s8
                endsCard: true
                fitsUncut: true
                footFade: true
                thumbOut: K.Tokens.space.s16
                contentY: K.Look.snap(peek.down * peekScroll.travel, peek.dpr)

                Column {
                    id: peekStack

                    width: peekScroll.width
                    spacing: K.Tokens.space.s8

                    Repeater {
                        id: peekGroups

                        model: peek.groups

                        delegate: NoteGroup {
                            id: peekGroup

                            required property var modelData
                            required property int index

                            implicitWidth: peekStack.width
                            z: armed ? 1 : 0
                            items: modelData
                            armed: peek.fanned && index === 0
                            open: peek.opened && index === 0
                            opacity: index > 0 ? peek.behind(peekGroup.y, peekGroup.height) : 1
                        }
                    }
                }
            }

            // +N more at its start, Mark all read and Clear at its end.
            Item {
                id: peekFooter

                x: peekScroll.x
                y: peekScroll.y + peekScroll.height + K.Tokens.space.s8
                width: peekScroll.width
                height: clear.height
                opacity: peek.behind(peekFooter.y - peekScroll.y + peekScroll.contentY, peekFooter.height)

                Quiet {
                    visible: peek.more > 0
                    text: `+${peek.more} more`
                }

                Quiet {
                    x: clear.x - K.Tokens.space.s4 - width
                    text: "Mark all read"
                }

                Quiet {
                    id: clear

                    x: parent.width - width
                    text: "Clear"
                }
            }
        }
    }

    component Quiet: K.Button {
        kind: "Text"
        size: "Sm"
        activeFocusOnTab: false
    }

    // The popup stack, still: `notes` newest first, each with its time left, one of them under
    // the pointer, with the keyboard on it, or opened.
    component Popups: K.PopupStack {
        id: popups

        property var notes: root.settled
        property var times: root.times
        property int pointed: -1
        property int lit: -1
        property int opened: -1

        held: true
        entries: popups.notes.map((note, index) => Notes.changed(note, {
                key: `${index}`,
                remaining: popups.times[index] ?? 1,
                preview: index === popups.pointed ? "hovered" : "",
                selected: index === popups.lit,
                open: index === popups.opened
            }))
        delegate: Toast {}
    }

    // One popup of a stack: a critical one as its full card, any other two lines.
    component Toast: Item {
        id: toast

        required property var entry
        required property Item stack

        implicitHeight: shown.item?.implicitHeight ?? 0

        Loader {
            id: shown

            width: toast.width
            sourceComponent: toast.entry.critical ? critical : popup
        }

        Component {
            id: popup

            K.NotificationPopup {
                appName: toast.entry.app ?? ""
                when: toast.entry.when ?? ""
                count: toast.entry.count ?? 1
                summary: toast.entry.summary ?? ""
                body: toast.entry.body ?? ""
                mainAction: toast.entry.main ?? ""
                otherActions: toast.entry.others ?? []
                remaining: toast.entry.remaining
                preview: toast.entry.preview
                selected: toast.entry.selected
                open: toast.entry.open
                held: toast.stack.holding
            }
        }

        Component {
            id: critical

            K.NotificationCard {
                appName: toast.entry.app ?? ""
                when: toast.entry.when ?? ""
                count: 1
                unread: toast.entry.unread ?? false
                critical: true
                dot: false
                summary: toast.entry.summary ?? ""
                body: toast.entry.body ?? ""
                mainAction: toast.entry.main ?? ""
            }
        }
    }
}
