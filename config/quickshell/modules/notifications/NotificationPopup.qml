import QtQuick
import Quickshell
import Quickshell.Services.Notifications
import KubaOS.Components as K
import qs.settings
import qs.services
import "feed.js" as Feed

// One popup of the stack (`Toasts.qml`), standing for one app's new notifications: the library's
// two-line popup fed from the newest, its buttons wired to it. Its time runs from the whole again
// when a newer one comes. Its owner says what happens when the time is up, and keeps `open`.
K.NotificationPopup {
    id: root

    // The newest of `items`, which the popup shows.
    required property Notification notification
    // The notifications it stands for, newest first.
    property var items: [root.notification]
    readonly property var buttons: Feed.actions(root.notification?.actions ?? [])
    readonly property var arrived: root.notification ? Notifs.arrived(root.notification) : null

    // Runs `action` of the newest and marks every notification it stands for read.
    function run(action): void {
        Notifs.markRead(root.items);
        Notifs.run(root.notification, action);
    }

    onNotificationChanged: root.restart()

    appName: root.notification?.appName ?? ""
    appIcon: {
        const icon = notification?.appIcon ?? "";
        if (icon === "")
            return "";
        return icon.startsWith("/") ? `file://${icon}` : Quickshell.iconPath(icon, true);
    }
    photo: root.notification?.image ?? ""
    when: Feed.when(root.arrived, Time.now, Time.timeFormat, Time.shortDateFormat)
    count: root.items.length
    unread: root.items.some(n => Notifs.isUnread(n))
    counting: true
    // expireTimeout is the raw D-Bus value in milliseconds (Quickshell's docs say seconds).
    timeout: root.notification?.expireTimeout > 0 ? root.notification.expireTimeout : Settings.notificationTimeout
    summary: root.notification?.summary ?? ""
    body: Feed.plain(root.notification?.body ?? "")
    mainAction: root.buttons.label
    otherActions: root.buttons.others.map(a => a.text)
    onDismissRequested: Notifs.dismissAll(root.items)
    onMainPicked: root.run(root.buttons.main)
    onOtherPicked: index => root.run(root.buttons.others[index])
    onMarkReadPicked: {
        Notifs.markRead(root.items);
        Notifs.hidePopups(root.items);
    }
}
