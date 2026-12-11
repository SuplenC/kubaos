import QtQuick
import KubaOS.Components as K

// Where a surface's toasts show: laid over the surface, each at its bottom, 24 above the edge and
// at least 24 in from the sides, in the middle on a whole device pixel. `kubaos-ui`'s
// `toast::Toasts`.
//
// `say` shows one in place of the one showing, which goes over `micro`. It stays `duration.toast`
// once it has arrived, or until its surface withdraws it where the surface times it (`timed:
// false`). The pointer on it holds it, and its stay starts again once the pointer leaves.
Item {
    id: root

    // Whether a toast goes by itself after its stay.
    property bool timed: true

    readonly property bool held: root.current !== null && root.current.pointerOver
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The toast showing, or the last to show.
    property Item current: null
    // Whether the surface has withdrawn the one showing, which goes as soon as nothing holds it.
    property bool withdrawn: false

    // Says `text`, with a symbol and the key that undoes it, as `Toast` takes them.
    function say(text: string, icon: string, undo: var): void {
        const shown = root.current;
        if (shown) {
            shown.leave = "micro";
            shown.shown = false;
        }
        const next = shown === first ? second : first;
        next.text = text;
        next.icon = icon;
        next.undo = undo;
        next.leave = "medium";
        next.shown = true;
        root.current = next;
        root.withdrawn = false;
        stay.stop();
        if (root.timed) {
            stay.interval = Tokens.duration.short + Tokens.duration.toast;
            stay.start();
        }
    }

    // What the one showing says is over: it goes unless the pointer holds it, and its key with it.
    function withdraw(): void {
        if (!root.current?.shown)
            return;
        root.withdrawn = true;
        if (root.held || stay.running)
            root.current.undo = [];
        else
            root.dismiss();
    }

    // Sends the one showing away, held or not.
    function dismiss(): void {
        stay.stop();
        if (root.current)
            root.current.shown = false;
    }

    onHeldChanged: {
        if (root.held) {
            stay.stop();
        } else if (root.current?.shown) {
            stay.interval = Tokens.duration.toast;
            stay.start();
        }
    }

    Timer {
        id: stay

        onTriggered: {
            if (root.timed || root.withdrawn)
                root.dismiss();
        }
    }

    component Placed: K.Toast {
        x: K.Look.centre(root.width - width, root.dpr)
        y: root.height - Tokens.space.s24 - height
        width: implicitWidth
        height: implicitHeight
        room: root.width - Tokens.space.s24 * 2
        shown: false
    }

    Placed {
        id: first
    }

    Placed {
        id: second
    }
}
