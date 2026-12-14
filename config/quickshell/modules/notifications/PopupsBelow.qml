import QtQuick
import Quickshell
import Quickshell.Services.Notifications
import KubaOS.Components as K
import qs.services

// Critical notifications while an open panel covers the popups' corner: a
// card at the screen's right, `size.gap` under that panel, so an urgent one is
// seen without drawing over the panel. With no room under the panel
// (the control center, the notifications panel, the system monitor and the
// wallpaper picker reach the bottom edge), they wait with the rest for the
// corner.
K.Sheet {
    id: root

    readonly property int padding: K.Tokens.space.s8
    // A card with its icon, and the padding around it.
    readonly property int oneCard: K.Tokens.size.control_md + K.Tokens.space.s12 * 2 + padding * 2
    // The open panel covering the corner, or null.
    property K.Sheet cover: null
    // Where that panel ends. It is kept once the panel closes, so the stack
    // retracts in place instead of jumping up into the corner.
    property real coverBottom: 0
    readonly property var critical: Notifs.popups.filter(n => n.urgency === NotificationUrgency.Critical)
    readonly property int drawn: list.drawn

    start: Math.max(0, root.coverBottom - root.desk.barFoot)
    shown: cover !== null && critical.length > 0 && room >= oneCard
    takesFocus: false
    contentWidth: K.Tokens.size.panel
    contentHeight: Math.min(Math.max(list.contentHeight + list.overhang, 0) + padding * 2, room)
    animateSize: list.settling === 0

    Binding {
        target: root
        property: "coverBottom"
        value: root.cover ? root.cover.area.y + root.cover.area.height : 0
        when: root.cover !== null
        restoreMode: Binding.RestoreNone
    }

    ToastList {
        id: list

        x: root.padding
        y: root.padding
        width: root.contentWidth - root.padding * 2
        drawer: root
        notifications: root.shown || root.active ? root.critical : []
        // The corner shows these cards as soon as the panel has gone, so
        // they leave here at once rather than fade beside their copies.
        opacity: root.cover ? 1 : 0
    }
}
