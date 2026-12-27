pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Hyprland
import KubaOS.Components as K
import "stills.js" as Placed

// The desktop's windows as they were at a moment, for what plays on the desktop as it was: the
// lock's still, and the desktops the wallpaper picker's frames and the power menu draw. One set at
// a time, taken in one call and held by whoever took it (the lock, the power menu, each screen's
// wallpaper picker) until the last of them lets it go: for each screen, the windows on the workspace it shows, each with its
// Wayland handle and where Hyprland lays it out (`stills.js`). Nothing here captures: whoever
// draws the set (`components/WindowStills.qml`) asks the compositor for one frame of each, into
// its own window, so taking it costs a read of what Quickshell already holds. Beside it, a set of
// the whole desk (`everywhere`): every window of every workspace, shown or not, for the Overview,
// taken and let go on its own so the two never wait on each other.
Singleton {
    id: root

    // Each screen's windows by the screen's name, from the back: `{ toplevel, address, pid, x, y,
    // width, height }`, `toplevel` Quickshell's Wayland handle, `pid` its client's process, the
    // place in logical pixels from the screen's top left. Empty until `take`.
    property var taken: ({})
    // Hyprland's client list read again as `take` asks: the windows it holds move to where the
    // answer puts them while the set settles, then hold still.
    property bool settling: false
    // Who holds the set: `take`'s and `forget`'s `who`, each once.
    property var holders: []
    readonly property var reading: root.settling ? root.read() : null

    onReadingChanged: {
        if (root.reading !== null && !Placed.same(root.reading, root.taken))
            root.taken = root.reading;
    }

    // Takes the set as Hyprland lays the desktop out now for `who`, and asks it for its client list
    // again, which a window opened or moved since the last read is missing from.
    function take(who: string): void {
        root.holders = Placed.holding(root.holders, who, true);
        const now = root.read();
        if (!Placed.same(now, root.taken))
            root.taken = now;
        root.settling = true;
        settle.restart();
        Hyprland.refreshToplevels();
    }

    // `who` lets the set go; once nobody holds it, nothing holds its windows any more.
    function forget(who: string): void {
        root.holders = Placed.holding(root.holders, who, false);
        if (root.holders.length > 0)
            return;
        settle.stop();
        root.settling = false;
        root.taken = {};
    }

    // The windows of `screen`'s still, from the back.
    function on(screen: ShellScreen): var {
        return root.taken[screen?.name ?? ""] ?? [];
    }

    // Every window of every workspace, the one used last first: `{ toplevel, address, workspace,
    // x, y, width, height, floating, used, title, app }`, the place in the layout's logical pixels.
    // Empty until `takeEverywhere`.
    property var everywhere: []
    // Hyprland's client list read again as `takeEverywhere` asks, as `settling` is for `taken`.
    property bool everywhereSettling: false
    readonly property var readingEverywhere: root.everywhereSettling ? root.readEverywhere() : null

    onReadingEverywhereChanged: {
        if (root.readingEverywhere !== null && !Placed.sameEverywhere(root.readingEverywhere, root.everywhere))
            root.everywhere = root.readingEverywhere;
    }

    // Takes the set of the whole desk as Hyprland has it now, and asks for its client list again;
    // taken again, the windows move to where the new answer puts them.
    function takeEverywhere(): void {
        root.everywhere = root.readEverywhere();
        root.everywhereSettling = true;
        settleEverywhere.restart();
        Hyprland.refreshToplevels();
    }

    // Lets the set of the whole desk go.
    function forgetEverywhere(): void {
        settleEverywhere.stop();
        root.everywhereSettling = false;
        root.everywhere = [];
    }

    // The Wayland handle of window `address` in the set of the whole desk, for its still; null for
    // one the set does not hold.
    function toplevelOf(address: string): var {
        return root.everywhere.find(each => each.address === address)?.toplevel ?? null;
    }

    // Hyprland's events keep a window's workspace current between reads, so it is taken from them;
    // the rest is the last read's.
    function readEverywhere(): var {
        const toplevels = Hyprland.toplevels.values;
        const clients = toplevels.map(toplevel => toplevel.wayland && toplevel.lastIpcObject ? Object.assign({}, toplevel.lastIpcObject, {
                workspace: {
                    id: toplevel.workspace?.id ?? 0
                }
            }) : null);
        return Placed.everywhere(clients).map(each => ({
                    toplevel: toplevels[each.index].wayland,
                    address: toplevels[each.index].address,
                    workspace: each.workspace,
                    x: each.x,
                    y: each.y,
                    width: each.width,
                    height: each.height,
                    floating: each.floating,
                    used: each.used,
                    title: toplevels[each.index].title,
                    app: toplevels[each.index].lastIpcObject.class ?? ""
                }));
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
                        pid: clients[each.index]?.pid ?? 0,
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

    Timer {
        id: settleEverywhere

        interval: K.Tokens.duration.short
        onTriggered: root.everywhereSettling = false
    }
}
