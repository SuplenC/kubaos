import QtQuick
import KubaOS.Components as K
import qs.settings
import qs.services
import "../notifications/feed.js" as Feed

// The bell: its symbol alone, no count, with the accent's dot on its corner while anything is
// unread, under Do not disturb too. It is there while there is a notification or Do not disturb
// is on (always, with the "Always show the bell" setting), crossed out while Do not disturb is
// on, so it says why things are quiet. A click opens or closes the notifications panel. The
// pointer resting on it a moment asks for the peek (`peeking`), so passing over it shows nothing;
// with nothing unread there is no peek, and a hint says so.
BarItem {
    id: root

    // The pointer has rested on the bell long enough for the peek.
    readonly property bool peeking: root.hovered && root.rested
    property bool rested: false

    wanted: Feed.bellShown(Notifs.count, Settings.alwaysShowBell, Notifs.dnd)
    lone: true
    opens: true
    tooltip: Notifs.unreadCount === 0 ? "No new notifications" : ""
    // The panel takes the peek's place, and closing it doesn't bring the peek back until the
    // pointer rests on the bell again.
    onClicked: {
        root.rested = false;
        rest.stop();
        Panels.toggle("notifications");
    }
    onHoveredChanged: {
        root.rested = false;
        if (root.hovered)
            rest.restart();
        else
            rest.stop();
    }

    // About as long as a glance: the pointer passing over the bell on its way elsewhere is gone
    // before it ends.
    Timer {
        id: rest

        interval: K.Tokens.duration.medium
        onTriggered: root.rested = true
    }

    K.BadgedIcon {
        name: Notifs.dnd ? "notifications_off" : "notifications"
        accent: true
        badged: Notifs.unreadCount > 0
    }
}
