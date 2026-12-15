import QtQuick
import Quickshell
import Quickshell.Wayland
import KubaOS.Components as K
import qs.services
import qs.theme

// Session lock (ext-session-lock). Locked through Session.lock(), which the
// `qs ipc call session lock` handler calls, in the same frame: nothing is drawn or read first.
// Unlocked only after PAM succeeded, as the screens' opening ends, and never later than the
// longest opening takes, whether or not a screen draws it.
Scope {
    id: root

    property bool opening: false
    property bool byFinger: false
    // Whether the session locked while this shell ran: a shell started on a locked session
    // stands at rest at once.
    property bool arrived: false

    function release(): void {
        if (!root.opening)
            return;
        release.stop();
        Session.unlock();
        root.opening = false;
    }

    Connections {
        target: Session

        function onLockedChanged(): void {
            if (Session.locked)
                root.arrived = true;
        }
    }

    // The lock draws in the wallpaper's night scheme, whatever the mode.
    Binding {
        target: Theme
        property: "night"
        value: Session.locked
    }

    Auth {
        id: authenticator

        active: Session.locked
        onSucceeded: byFinger => {
            if (root.opening)
                return;
            root.byFinger = byFinger;
            root.opening = true;
            release.restart();
        }
    }

    LockDepth {
        id: depth

        locked: Session.locked
    }

    // The longest opening: from `short` on, the clock's `long` flight into the bar, then the
    // `short` the bar's clock takes to fill in round its time. A screen that ends its own first
    // releases the session then; one that draws nothing (screens off) never holds it.
    Timer {
        id: release

        interval: K.Tokens.duration.short + K.Tokens.duration.long + K.Tokens.duration.short
        onTriggered: root.release()
    }

    WlSessionLock {
        locked: Session.locked

        LockSurface {
            auth: authenticator
            wallpaper: depth
            opening: root.opening
            byFinger: root.byFinger
            arrived: root.arrived
            onOpened: root.release()
        }
    }
}
