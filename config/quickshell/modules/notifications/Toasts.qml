import QtQuick
import Quickshell
import Quickshell.Services.Notifications
import KubaOS.Components as K
import qs.services
import "feed.js" as Feed

// The notification popups (`K.PopupStack`): one popup per app, a critical notification as its full
// card, `size.gap` under the bar, centred under the bell and clamped `size.gap` from the screen's
// edges. While a card stands open where the column would meet it, the column stands `size.gap`
// beside it toward the middle, gliding there and back; with no room left beside it, the popups
// wait, their time held, until the card goes. On the screen with the keyboard only.
//
// Each popup runs its own time down and rises away when it is up. Opening the Notifications card
// is seeing them: they drop into it as it opens (`Notifs.listing`).
Item {
    id: root

    required property K.Desk desk
    // The bar's bell, which the column stands under.
    property Item bell: null
    // Whether this screen shows the popups: the one with the keyboard.
    property bool here: false
    // The cards that may open where the column stands, which it stands beside.
    property var cards: []
    // The popups, newest first: one per app, keyed by it, a critical one alone.
    readonly property var entries: root.here ? Feed.groups(Notifs.popups, n => n.urgency === NotificationUrgency.Critical) : []
    readonly property bool hasPopups: root.entries.length > 0
    // The notifications on screen now, each of a popup's: none while the column waits.
    readonly property int drawn: root.waiting ? 0 : root.entries.reduce((sum, e) => sum + e.items.length, 0)
    // The popup opened into its card, by key, one at a time.
    property string opened: ""
    // Whether every popup's time stands still without a pointer: the shots.
    property alias held: stack.held

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real gap: K.Look.snap(K.Tokens.size.gap, root.dpr)
    // Where the column stands under the bell, clamped from the screen's edges.
    readonly property real underBell: {
        const most = K.Look.snap(root.desk.width - root.gap - root.width, root.dpr);
        if (!root.bell)
            return most;
        let left = 0;
        for (let at = root.bell; at && at !== root.desk; at = at.parent)
            left += at.x;
        return Math.max(root.gap, Math.min(most, Math.floor(left + root.bell.width / 2 - root.width / 2)));
    }
    // The open card the column would meet under the bell, or null. One on its way out still counts,
    // so the column waits for it to go before it glides back.
    readonly property K.Sheet beside: root.cards.find(card => (card.shown || card.active) && card.area.x < root.underBell + root.width && card.area.x + card.area.width > root.underBell) ?? null
    readonly property real besideX: root.beside ? Math.floor(root.beside.area.x - root.gap - root.width) : root.underBell
    // Whether there is no room beside the open card: the popups wait for it to go.
    readonly property bool waiting: root.beside !== null && root.besideX < root.gap
    property bool gliding: false
    // Whether the column is on its way beside a card or back: the toast probe's frames in motion.
    readonly property bool moving: glide.running

    onBesideChanged: root.gliding = !K.Motion.reduced

    x: root.waiting ? root.underBell : root.besideX
    y: root.desk.barFoot + root.gap
    width: K.Tokens.size.panel
    height: stack.height
    visible: !root.waiting

    Behavior on x {
        enabled: root.gliding

        NumberAnimation {
            id: glide

            duration: K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_decel
            onRunningChanged: {
                if (!running)
                    root.gliding = false;
            }
        }
    }

    K.PopupStack {
        id: stack

        width: root.width
        entries: root.entries
        taking: Notifs.listing
        delegate: Toast {}
    }

    NotificationMenu {
        id: menu

        modal: true
    }

    // One popup of the stack: a critical notification as its full card, any other two lines.
    component Toast: Item {
        id: toast

        required property var entry
        required property K.PopupStack stack
        readonly property bool held: toast.stack.holding || root.waiting || toast.entry.items.includes(menu.notification)

        implicitHeight: shown.item?.implicitHeight ?? 0

        Loader {
            id: shown

            width: toast.width
            sourceComponent: toast.entry.critical ? critical : popup
        }

        Component {
            id: popup

            NotificationPopup {
                notification: toast.entry.items[0]
                items: toast.entry.items
                held: toast.held
                open: root.opened === toast.entry.key
                onOpenRequested: open => root.opened = open ? toast.entry.key : ""
                onMenuRequested: at => menu.open(notification, at)
                onTimedOut: {
                    toast.stack.leaving(toast.entry.key, "up");
                    Notifs.hidePopups(toast.entry.items);
                }
            }
        }

        Component {
            id: critical

            NotificationCard {
                notification: toast.entry.items[0]
                dot: false
                popped: true
                activeFocusOnTab: true
                onMenuRequested: at => menu.open(notification, at)
            }
        }
    }
}
