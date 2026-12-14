import QtQuick
import KubaOS.Components as K
import qs.services

// Keep awake and a scheduled action, while either is on: a cup, and the
// action's icon (suspend, power, restart, or a clock) with the time left. The
// tooltip says when Keep awake ends: a time, a battery level, or never, and
// whether it holds the lid. Click stops Keep awake, or cancels the action when
// only that is on.
QuietItem {
    id: root

    symbol: Idle.keepAwake ? "coffee" : Idle.scheduledIcon
    label: Idle.keepAwake ? "Stop keeping awake" : `Cancel ${Idle.scheduledNoun.toLowerCase()}`
    called: Idle.keepAwake ? "Keep awake" : "the scheduled action"
    wanted: Idle.keepAwake || Idle.scheduledPending
    lone: !Idle.scheduledPending
    spacing: K.Tokens.space.s4
    tooltip: {
        const parts = [];
        if (Idle.keepAwake && Idle.keepAwakeBattery > 0)
            parts.push(`Keeping awake until the battery is at ${Idle.keepAwakeBattery}%`);
        else if (Idle.keepAwake)
            parts.push(Idle.keepAwakeUntil === 0 ? "Keeping awake until you turn it off" : `Keeping awake until ${Qt.formatDateTime(new Date(Idle.keepAwakeUntil * 1000), Time.timeFormat)}`);
        if (Idle.keepAwakeLid)
            parts.push("Holding the lid: closing it does nothing");
        if (Idle.scheduledPending)
            parts.push(`${Idle.scheduledNoun} at ${Qt.formatDateTime(new Date(Idle.scheduledAt * 1000), Time.timeFormat)}`);
        parts.push(Idle.keepAwake ? "Click to stop keeping awake" : "Click to cancel it");
        return parts.join(". ");
    }
    onClicked: Idle.keepAwake ? Idle.stopKeepAwake() : Idle.cancelScheduled()

    K.PillRoom {
        shown: Idle.keepAwake

        K.Icon {
            name: "coffee"
            size: K.Tokens.icon.s16
            color: K.Tokens.color.tertiary
        }
    }

    K.PillRoom {
        shown: Idle.scheduledPending

        K.Icon {
            name: Idle.scheduledIcon
            size: K.Tokens.icon.s16
            color: K.Tokens.color.tertiary
        }

        K.Text {
            text: Idle.countdown(Idle.scheduledLeft)
            style: K.Tokens.type.mono
            color: K.Tokens.color.on_surface
        }
    }
}
