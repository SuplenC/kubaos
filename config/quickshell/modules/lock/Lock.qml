import QtQuick
import Quickshell
import Quickshell.Wayland
import KubaOS.Components as K
import qs.services
import qs.theme

// Session lock (ext-session-lock). Locked through Session.lock(), which the
// `qs ipc call session lock` handler calls, in the same frame: nothing is drawn or read first.
// As it locks, the desktop's windows are taken as a set of stills (`services/Stills.qml`) that
// locking and unlocking play on; a capture that comes late or never holds nothing back. Unlocked
// only after PAM succeeded, as the screens' opening ends, and never later than the longest
// opening takes, whether or not a screen draws it.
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
        held.stop();
        Session.unlock();
        root.opening = false;
    }

    Connections {
        target: Session

        function onLockedChanged(): void {
            if (Session.locked) {
                root.arrived = true;
                Stills.take("lock");
            } else {
                Stills.forget("lock");
            }
        }
    }

    Binding {
        target: Session
        property: "secure"
        value: sessionLock.secure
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
            held.restart();
        }
    }

    LockDepth {
        id: depth

        locked: Session.locked
    }

    // The longest opening, its moves' own length: a screen that ends its own first releases the
    // session then; one that draws nothing (screens off) never holds it.
    Timer {
        id: held

        interval: K.LockMoves.longestOpening(K.Tokens.duration)
        onTriggered: root.release()
    }

    WlSessionLock {
        id: sessionLock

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
