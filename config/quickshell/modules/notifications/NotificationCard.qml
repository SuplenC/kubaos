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
    readonly property var buttons: Feed.actions(root.notification?.actions ?? [])
    readonly property var arrived: root.notification ? Notifs.arrived(root.notification) : null

    // `body` as plain words. A notification's body may carry the spec's small set of markup
    // (bold, italics, links, line breaks, entities), which a type style draws as written. A number
    // keeps its unit on its line ("41 s", "20 %"), so a line never ends in a lone number.
    // https://specifications.freedesktop.org/notification-spec/latest/markup.html
    function plain(body: string): string {
        return body.replace(/<br\s*\/?>/gi, "\n").replace(/<[^>]*>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, "\"").replace(/&apos;|&#39;/g, "'").replace(/&amp;/g, "&").replace(/(\d) (?=[A-Za-z%°]{1,3}\b)/g, "$1 ");
    }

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
    when: {
        const at = root.arrived;
        if (!at)
            return "";
        const now = Time.now;
        const day = d => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
        const days = Math.round((day(now) - day(at)) / 86400000);
        const time = Qt.formatDateTime(at, Time.timeFormat);
        if (days === 0)
            return time;
        if (days === 1)
            return `Yesterday ${time}`;
        return `${Qt.formatDateTime(at, Time.shortDateFormat)} ${time}`;
    }
    count: root.items.length
    unread: root.items.some(n => Notifs.isUnread(n))
    critical: root.notification?.urgency === NotificationUrgency.Critical
    counting: root.popup && !root.critical
    // expireTimeout is the raw D-Bus value in milliseconds (Quickshell's docs say seconds).
    timeout: root.notification?.expireTimeout > 0 ? root.notification.expireTimeout : Settings.notificationTimeout
    summary: root.notification?.summary ?? ""
    body: root.plain(root.notification?.body ?? "")
    mainAction: root.buttons.label
    otherActions: root.buttons.others.map(a => a.text)
    onDismissRequested: root.dismiss()
    onMainPicked: root.run(root.buttons.main)
    onOtherPicked: index => root.run(root.buttons.others[index])
    onMarkReadPicked: {
        Notifs.markRead(root.items);
        if (root.popup)
            Notifs.hidePopup(root.notification);
    }
    onTimedOut: Notifs.hidePopups(root.items)
}
