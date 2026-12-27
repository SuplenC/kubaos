.pragma library

// Which of Hyprland's windows a screen's still holds, where, and in what order, as
// `services/Stills.qml` takes them; and every window of every workspace, for a set of the whole
// desk (the Overview's).

// The windows of `clients` that show on `monitor`, each placed within it as Hyprland lays it out,
// from the back: `{ index, x, y, width, height }`, `index` the window's place in `clients`.
//
// `clients` are Hyprland's client list as Quickshell keeps it (`lastIpcObject`): `at` and `size`
// in the layout's logical pixels, `workspace.id`, `monitor` (its id), `floating`, `pinned`,
// `fullscreen`, `hidden`, `mapped` and `focusHistoryID` (0 the window used last). `monitor` is
// `{ id, x, y, workspace, special }`, the ids of the workspace it shows and of the special
// workspace open over it (0 for none).
//
// A screen shows its workspace's windows, the pinned ones on it, and over them the special
// workspace's. Within each, the tiled windows lie at the back, the floating ones over them and a
// fullscreen one on top, each kind in the order it was last used, the most recent in front. A
// window hidden behind another of its group, unmapped, or that the list has no place for yet
// (one Hyprland opened since the list was last read) is left out.
function placed(clients, monitor) {
    if (!monitor)
        return [];
    const layer = client => {
        const id = client.workspace?.id;
        if (monitor.special && id === monitor.special)
            return 1;
        if (id === monitor.workspace || (client.pinned === true && client.monitor === monitor.id))
            return 0;
        return -1;
    };
    const kind = client => (client.fullscreen ?? 0) > 0 ? 2 : client.floating === true ? 1 : 0;
    const shown = [];
    clients.forEach((client, index) => {
        if (!client || client.hidden === true || client.mapped === false)
            return;
        const at = client.at;
        const size = client.size;
        if (!Array.isArray(at) || !Array.isArray(size) || size[0] <= 0 || size[1] <= 0)
            return;
        const where = layer(client);
        if (where < 0)
            return;
        shown.push({
            index: index,
            layer: where,
            kind: kind(client),
            used: client.focusHistoryID ?? 0,
            x: at[0] - monitor.x,
            y: at[1] - monitor.y,
            width: size[0],
            height: size[1]
        });
    });
    shown.sort((a, b) => a.layer - b.layer || a.kind - b.kind || b.used - a.used || a.index - b.index);
    return shown.map(each => ({
        index: each.index,
        x: each.x,
        y: each.y,
        width: each.width,
        height: each.height
    }));
}

// Whether two takings (`{ screen: [{ address, x, y, width, height }] }`) hold the same windows
// in the same places and order: a set read again unchanged is kept, so nothing that draws it
// captures its windows again.
function same(a, b) {
    const screens = Object.keys(a);
    if (screens.length !== Object.keys(b).length)
        return false;
    return screens.every(screen => {
        const one = a[screen];
        const other = b[screen];
        return Array.isArray(other) && one.length === other.length && one.every((each, i) => each.address === other[i].address && each.x === other[i].x && each.y === other[i].y && each.width === other[i].width && each.height === other[i].height);
    });
}

// Every window of `clients` (as `placed` reads them) on a regular workspace, wherever it is shown
// or not: `{ index, workspace, x, y, width, height, floating, used }`, the place in the layout's
// logical pixels, `used` its `focusHistoryID`, the one used last first. A pinned window, which
// follows its screen rather than a workspace, a hidden, an unmapped and an unplaced one are left
// out, as `placed` leaves them.
function everywhere(clients) {
    const all = [];
    clients.forEach((client, index) => {
        if (!client || client.hidden === true || client.mapped === false || client.pinned === true)
            return;
        const id = client.workspace?.id ?? 0;
        const at = client.at;
        const size = client.size;
        if (id <= 0 || !Array.isArray(at) || !Array.isArray(size) || size[0] <= 0 || size[1] <= 0)
            return;
        all.push({
            index: index,
            workspace: id,
            x: at[0],
            y: at[1],
            width: size[0],
            height: size[1],
            floating: client.floating === true,
            used: client.focusHistoryID ?? 0
        });
    });
    all.sort((a, b) => a.used - b.used || a.index - b.index);
    return all;
}

// Whether two sets of the whole desk hold the same windows on the same workspaces in the same
// places and order.
function sameEverywhere(a, b) {
    return a.length === b.length && a.every((each, i) => each.address === b[i].address && each.workspace === b[i].workspace && each.x === b[i].x && each.y === b[i].y && each.width === b[i].width && each.height === b[i].height && each.floating === b[i].floating);
}

// Who holds the set once `who` takes it (`taking`) or lets it go: each owner once, in the order
// they took it. The set is let go only once nobody holds it, so the power menu letting go as it
// closes never takes the lock's windows from under it.
function holding(holders, who, taking) {
    const others = holders.filter(each => each !== who);
    return taking ? others.concat([who]) : others;
}
