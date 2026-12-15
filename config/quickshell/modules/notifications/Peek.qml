import QtQuick
import KubaOS.Components as K
import qs.services
import "feed.js" as Feed

// The bell's peek, a card of its own under the bell while the bar asks for it: the most recent
// unread notifications, one app's in a group (`NotificationGroup`), then "+N more" (which opens the
// panel) and two one-click actions on what it shows, Mark all read and Clear. Looking marks nothing
// read; a click on a group opens it, a click on a card unfolds its text, its buttons run its
// actions, and its × dismisses it. A group's preview floats past the groups' end (`overhang`),
// which the card makes room for. Where an opened group leaves them taller than the room under the
// bar, the groups scroll, by the wheel and the thumb, and the footer stays under them; a group just
// opened is brought into view.
K.Sheet {
    id: root

    // What there is to show now.
    readonly property var now: Feed.peek(Notifs.history, n => Notifs.isUnread(n))
    // Whether anything is unread, so there is a peek to show.
    readonly property bool has: root.now.stacks.length > 0
    // What it shows: the last cards it had once there are none, so it closes with them on it
    // rather than empty.
    property var peek: ({
            stacks: [],
            more: 0
        })
    readonly property var cards: [].concat(...root.peek.stacks.map(stack => stack.items))
    // Whether the pointer is on the peek, which keeps it open. An unseen peek takes no hover.
    readonly property bool hovered: root.active && (hover.hovered || (root.lifted?.pointed ?? false))
    // The notification whose card shows its whole text, one at a time, until the peek goes.
    property var unfolded: null
    // The groups opened, by app, until the peek goes.
    property var groupsOpen: ({})
    // The group whose preview shows, which may reach past the groups' end.
    property K.NotificationGroup lifted: null
    // The previewed group's top in the card's body, wherever its groups are scrolled.
    readonly property real liftedTop: root.lifted ? scroll.y + root.lifted.y - scroll.contentY : 0
    readonly property real overhang: root.lifted ? Math.max(0, root.liftedTop + root.lifted.extent - body.implicitHeight + K.Tokens.space.s16) : 0
    // How many groups are moving between two states, which the card's size follows frame by frame.
    property int settling: 0

    function setOpened(app: string, open: bool): void {
        const next = Object.assign({}, root.groupsOpen);
        if (open)
            next[app] = true;
        else
            delete next[app];
        root.groupsOpen = next;
    }

    takesFocus: false
    contentWidth: K.Tokens.size.panel
    contentHeight: body.implicitHeight + root.overhang
    // A group moving between two states sizes the card frame by frame, rather than one easing after
    // the other.
    animateSize: root.settling === 0
    onNowChanged: {
        if (root.has)
            root.peek = root.now;
    }
    onActiveChanged: {
        if (root.active)
            return;
        root.unfolded = null;
        root.groupsOpen = {};
    }
    Component.onCompleted: root.peek = root.now

    // Scrolls the groups just enough to show `group` clear of the foot fade, its top where it is
    // taller than their room.
    function reveal(group: Item): void {
        const top = group.y;
        const bottom = top + group.height + scroll.clearBelow;
        const to = scroll.contentY > top ? top : scroll.contentY + scroll.height < bottom ? Math.min(top, bottom - scroll.height) : scroll.contentY;
        scroll.contentY = Math.max(0, Math.min(scroll.travel, to));
    }

    // Its groups, `space.s8` apart and `space.s16` inside, so their corners run concentric with the
    // card's, then its footer, `space.s8` under them.
    Item {
        id: body

        width: root.contentWidth
        implicitHeight: scroll.y + scroll.height + K.Tokens.space.s8 + footer.height + K.Tokens.space.s16

        HoverHandler {
            id: hover
        }

        // Scrolled, the groups stop at the card's top and fade out above the footer, which stands
        // where its foot would, on the same glass; groups that fit cut nothing, so a preview
        // spreads past their end.
        K.Scroll {
            id: scroll

            x: K.Tokens.space.s16
            y: K.Tokens.space.s16
            width: body.width - K.Tokens.space.s16 * 2
            height: Math.min(scroll.natural, Math.max(0, root.room - K.Tokens.space.s16 * 2 - K.Tokens.space.s8 - footer.height))
            roomAbove: K.Tokens.space.s16
            startsCard: true
            roomBelow: K.Tokens.space.s8
            endsCard: true
            fitsUncut: true
            footFade: true
            thumbOut: K.Tokens.space.s16

            Column {
                id: column

                width: scroll.width
                spacing: K.Tokens.space.s8

                Repeater {
                    // No cards while the peek is away, so a new notification makes none unseen.
                    model: root.active ? root.peek.stacks : []

                    delegate: K.NotificationGroup {
                        id: group

                        required property var modelData

                        implicitWidth: column.width
                        z: group.raised ? 1 : 0
                        items: group.modelData.items
                        open: root.groupsOpen[group.modelData.app] === true
                        // Every other group sits back behind one's preview, and goes where it covers
                        // them.
                        opacity: root.lifted && root.lifted !== group ? Feed.behind(group.y, group.y + group.height, root.lifted.y, root.lifted.y + root.lifted.extent, root.lifted.recede, K.Tokens.opacity.recede) : 1
                        onOpenRequested: open => root.setOpened(group.modelData.app, open)
                        onRaisedChanged: {
                            if (group.raised)
                                root.lifted = group;
                            else if (root.lifted === group)
                                root.lifted = null;
                        }
                        onSettlingChanged: {
                            root.settling += group.settling ? 1 : -1;
                            if (!group.settling && group.isOpen)
                                root.reveal(group);
                        }
                        Component.onDestruction: {
                            if (group.settling)
                                root.settling -= 1;
                            if (root.lifted === group)
                                root.lifted = null;
                        }

                        delegate: NotificationCard {
                            required property int index

                            notification: group.items[index] ?? null
                            items: group.standing[index] ?? []
                            unfolded: root.unfolded !== null && root.unfolded === notification
                            onUnfoldRequested: open => root.unfolded = open ? notification : null
                        }
                    }
                }
            }
        }

        // +N more at its start, Mark all read and Clear at its end, `space.s4` apart.
        Item {
            id: footer

            x: scroll.x
            y: scroll.y + scroll.height + K.Tokens.space.s8
            width: scroll.width
            height: clear.height
            opacity: root.lifted ? Feed.behind(footer.y, footer.y + footer.height, root.liftedTop, root.liftedTop + root.lifted.extent, root.lifted.recede, K.Tokens.opacity.recede) : 1

            Quiet {
                visible: root.peek.more > 0
                text: `+${root.peek.more} more`
                onActivated: Panels.open("notifications")
            }

            Quiet {
                x: clear.x - K.Tokens.space.s4 - width
                text: Feed.MARK_ALL
                onActivated: Notifs.markRead(root.cards)
            }

            Quiet {
                id: clear

                x: footer.width - width
                text: "Clear"
                onActivated: Notifs.dismissAll(root.cards)
            }
        }
    }

    component Quiet: K.Button {
        kind: "Text"
        size: "Sm"
        activeFocusOnTab: false
    }
}
