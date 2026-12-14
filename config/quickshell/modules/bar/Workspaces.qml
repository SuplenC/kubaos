import QtQuick
import Quickshell
import Quickshell.Hyprland
import KubaOS.Components as K
import qs.settings
import qs.services

// This screen's workspaces in groups, each numbered 1-10 as SUPER + 1-0 reach them, drawn by
// `K.Workspaces`. The groups come in block order, which is the order Hyprland's three-finger swipe
// walks the screen's workspaces in and `groups()` in config/hypr/workspace_blocks.lua, which next
// and previous walk: the screen's own group first, unless a waiting group has lower numbers (the
// laptop's, while its lid is closed). Its own group always shows its first workspace; a screen
// Hyprland lists no monitor for yet has no group of its own. The group of a desk position no screen
// holds, waiting here, is borrowed, and has the name the user gave it (the workspace groups file).
// Scroll to step through them.
//
// Each group keeps one empty workspace after its last with windows (config/hypr/workspaces.lua),
// where a swipe or next opens a new one. It is the group's `+` until it is shown.
K.Workspaces {
    id: root

    required property ShellScreen screen
    readonly property HyprlandMonitor monitor: Hypr.monitorOf(screen)
    readonly property int block: Hypr.blockOfScreen(screen?.name ?? "", monitor)
    // Lists of ids, one per group, in block order. A screen with no block yet has no group of
    // its own, only the workspaces Hyprland shows on it.
    readonly property var blocks: {
        const sets = {};
        if (block >= 0)
            sets[block] = [block * Hypr.slots + 1];
        for (const workspace of Hyprland.workspaces.values) {
            const id = workspace.id;
            const owner = Hypr.blockOf(id);
            if (id <= 0 || Hypr.isStale(id) || (owner !== block && Hypr.monitorNameOf(workspace) !== monitor?.name))
                continue;
            sets[owner] = sets[owner] ?? [];
            if (!sets[owner].includes(id))
                sets[owner].push(id);
        }
        return Object.keys(sets).map(owner => parseInt(owner, 10)).sort((a, b) => a - b).map(owner => sets[owner].sort((a, b) => a - b));
    }
    // Workspace ids only, in the bar's order: what scrolling steps through.
    readonly property var ids: [].concat(...root.blocks)
    readonly property var urgent: Hyprland.workspaces.values.filter(workspace => workspace.urgent === true).map(workspace => workspace.id)
    // With KUBAOS_WORKSPACES_PROBE=1, the groups and the shown workspace are logged on every
    // change, for `workspaces_hotplug_bar` in `test/lib/e2e.sh`.
    readonly property bool probed: Quickshell.env("KUBAOS_WORKSPACES_PROBE") === "1"

    function probeGroups(): void {
        console.info(`workspaces probe: ${screen?.name} ${JSON.stringify(blocks)}`);
    }

    function probeActive(): void {
        console.info(`active workspace probe: ${screen?.name} ${active}`);
    }

    groups: root.blocks.map(ids => {
        const owner = Hypr.blockOf(ids[0]);
        const last = ids[ids.length - 1];
        const room = ids.length > 1 && last !== root.active && !Hypr.occupied(last);
        return {
            block: owner,
            borrowed: owner !== root.block,
            name: owner !== root.block ? Hypr.names[owner] ?? "" : "",
            spaces: (room ? ids.slice(0, -1) : ids).map(id => ({
                        id,
                        number: Hypr.slotOf(id),
                        occupied: Hypr.occupied(id),
                        urgent: root.urgent.includes(id)
                    })),
            plus: room ? last : 0
        };
    })
    active: root.monitor?.activeWorkspace?.id ?? 0
    marks: Settings.workspaceMarks === "kanji" ? "numbers" : Settings.workspaceMarks
    kanji: Settings.workspaceMarks === "kanji"
    onlyCurrent: Settings.workspaceOnlyCurrent
    tooltip: "Workspaces"
    onChosen: id => Hypr.focusOn(root.monitor, id)
    onStepped: steps => {
        const count = root.ids.length;
        const at = Math.max(0, root.ids.indexOf(root.active));
        if (count > 0)
            Hypr.step(root.monitor, steps, root.ids[(at + steps + count) % count]);
    }
    onBlocksChanged: {
        if (probed)
            probeGroups();
    }
    onActiveChanged: {
        if (probed)
            probeActive();
    }
    Component.onCompleted: {
        if (probed) {
            probeGroups();
            probeActive();
        }
    }
}
