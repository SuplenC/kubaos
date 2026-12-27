import QtQuick
import Quickshell
import Quickshell.Services.Notifications
import KubaOS.Components as K
import qs.settings
import qs.services
import "feed.js" as Feed

// One notification, or the newest of a group standing for the whole of it, the same card in the
// popups, the bell's peek and the notifications panel: the library's card fed from the
// notification, its buttons wired to it. As a popup it hides itself, and what it stands for, after
// the timeout, from the whole time again when a newer notification takes it.
K.NotificationCard {
    id: root

    // The newest of `items`, which the card shows.
    required property Notification notification
    // The notifications the card stands for, newest first: one, or a group.
    property var items: [root.notification]
    // Whether it stands among the popups, which marking it read takes it from: a popup, or a
    // critical one's card.
    property bool popped: root.popup
    readonly property var buttons: Feed.actions(root.notification?.actions ?? [])
    readonly property var arrived: root.notification ? Notifs.arrived(root.notification) : null

    // Runs `action` of the newest and marks every notification the card stands for read.
    function run(action): void {
        Notifs.markRead(root.items);
        Notifs.run(root.notification, action);
    }

    onNotificationChanged: root.restart()

    function dismiss(): void {
        Notifs.dismissAll(root.items);
    }

    appName: root.notification?.appName ?? ""
    appIcon: {
        const icon = notification?.appIcon ?? "";
        if (icon === "")
            return "";
        return icon.startsWith("/") ? `file://${icon}` : Quickshell.iconPath(icon, true);
    }
    photo: root.notification?.image ?? ""
    // The day and time it came: the time alone today, the day's name before it otherwise.
    when: Feed.when(root.arrived, Time.now, Time.timeFormat, Time.shortDateFormat)
    count: root.items.length
    unread: root.items.some(n => Notifs.isUnread(n))
    critical: root.notification?.urgency === NotificationUrgency.Critical
    counting: root.popup && !root.critical
    // expireTimeout is the raw D-Bus value in milliseconds (Quickshell's docs say seconds).
    timeout: root.notification?.expireTimeout > 0 ? root.notification.expireTimeout : Settings.notificationTimeout
    summary: root.notification?.summary ?? ""
    body: Feed.plain(root.notification?.body ?? "")
    mainAction: root.buttons.label
    otherActions: root.buttons.others.map(a => a.text)
    onDismissRequested: root.dismiss()
    onMainPicked: root.run(root.buttons.main)
    onOtherPicked: index => root.run(root.buttons.others[index])
    onMarkReadPicked: {
        Notifs.markRead(root.items);
        if (root.popped)
            Notifs.hidePopup(root.notification);
    }
    onTimedOut: Notifs.hidePopups(root.items)
}
