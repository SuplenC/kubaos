pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Hyprland
import KubaOS.Components as K
import "stills.js" as Placed

// The desktop's windows as they were at a moment, for what plays on the desktop as it was: the
// lock's still, and the desktops the wallpaper picker's frames and the power menu draw. One set at
// a time, taken in one call: for each screen, the windows on the workspace it shows, each with its
// Wayland handle and where Hyprland lays it out (`stills.js`). Nothing here captures: whoever
// draws the set (`components/WindowStills.qml`) asks the compositor for one frame of each, into
// its own window, so taking it costs a read of what Quickshell already holds.
Singleton {
    id: root

    // Each screen's windows by the screen's name, from the back: `{ toplevel, address, x, y,
    // width, height }`, `toplevel` Quickshell's Wayland handle, the place in logical pixels from
    // the screen's top left. Empty until `take`.
    property var taken: ({})
    // Hyprland's client list read again as `take` asks: the windows it holds move to where the
    // answer puts them while the set settles, then hold still.
    property bool settling: false
    readonly property var reading: root.settling ? root.read() : null

    onReadingChanged: {
        if (root.reading !== null && !Placed.same(root.reading, root.taken))
            root.taken = root.reading;
    }

    // Takes the set as Hyprland lays the desktop out now, and asks it for its client list again,
    // which a window opened or moved since the last read is missing from.
    function take(): void {
        root.taken = root.read();
        root.settling = true;
        settle.restart();
        Hyprland.refreshToplevels();
    }

    // Lets the set go: nothing holds its windows any more.
    function forget(): void {
        settle.stop();
        root.settling = false;
        root.taken = {};
    }

    // The windows of `screen`'s still, from the back.
    function on(screen: ShellScreen): var {
        return root.taken[screen?.name ?? ""] ?? [];
    }

    function read(): var {
        const toplevels = Hyprland.toplevels.values;
        const clients = toplevels.map(toplevel => toplevel.wayland ? toplevel.lastIpcObject : null);
        const sets = {};
        for (const screen of Quickshell.screens) {
            const monitor = Hypr.monitorOf(screen);
            const shown = monitor ? {
                id: monitor.id,
                x: monitor.x,
                y: monitor.y,
                workspace: monitor.activeWorkspace?.id ?? 0,
                special: monitor.lastIpcObject?.specialWorkspace?.id ?? 0
            } : null;
            sets[screen.name] = Placed.placed(clients, shown).map(each => ({
                        toplevel: toplevels[each.index].wayland,
                        address: toplevels[each.index].address,
                        x: each.x,
                        y: each.y,
                        width: each.width,
                        height: each.height
                    }));
        }
        return sets;
    }

    // How long a window may still move to where Hyprland's answer to `take`'s read puts it. The
    // answer comes within milliseconds, before the first frame drawn on the set, so a window
    // moves before anyone sees it.
    Timer {
        id: settle

        interval: K.Tokens.duration.short
        onTriggered: root.settling = false
    }
}
