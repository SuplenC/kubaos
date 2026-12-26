pragma Singleton
import QtQuick
import Quickshell.Hyprland

// Stand-in for Hypr. The drivers set `focusedScreen` to the screen they shoot.
QtObject {
    readonly property int slots: 10
    property var focusedScreen: null
    // Whether a window covers the whole screen.
    property bool fullscreen: false
    readonly property var screenLines: []
    readonly property var blocks: ({
            "HEADLESS-1": 0,
            "DP-1": 1
        })
    readonly property var names: ({
            "1": "Desk"
        })
    property var staleIds: ({})
    // The bar's workspace actions asked for, as the service dispatches them, the last one last.
    property var asked: []
    // As the service works it out (`occupied.js`): each window's own workspace, pinned windows
    // left out.
    readonly property string occupiedIds: {
        const ids = [];
        for (const toplevel of Hyprland.toplevels.values) {
            const id = toplevel.workspace?.id;
            if (id !== undefined && toplevel.lastIpcObject?.pinned !== true && !ids.includes(id))
                ids.push(id);
        }
        return `,${ids.sort((a, b) => a - b).join(",")},`;
    }

    function blockOf(id: int): int {
        return Math.floor((id - 1) / 10);
    }

    function slotOf(id: int): int {
        return (id - 1) % 10 + 1;
    }

    // The stand-in's one monitor, whichever the screen.
    function monitorOf(screen: var): var {
        return Hyprland.monitor;
    }

    function fullscreenOn(screen: var): bool {
        return fullscreen;
    }

    function blockOfScreen(name: string, monitor: var): int {
        return 0;
    }

    function occupied(id: int): bool {
        return occupiedIds.includes(`,${id},`);
    }

    function focusWorkspace(id: int): void {
    }

    // The workspaces asked to be shown, the last one last, each `{ monitor, id }`.
    property var went: []

    function focusOn(monitor: var, id: int): void {
        went = [...went, {
                monitor: monitor?.name ?? "",
                id
            }];
    }

    function step(monitor: var, direction: int, fallback: int): void {
    }

    // The screen a workspace is on, as the service reads it: the stand-in's workspaces carry their
    // monitor, and none is ever moved.
    function monitorNameOf(workspace: var): string {
        return workspace?.monitor?.name ?? "";
    }

    function isStale(id: int): bool {
        return false;
    }

    function workspaces(call: string): void {
        asked = [...asked, `dot.workspaces.${call}`];
    }

    function carry(monitor: var, id: int, block: int, index: int): void {
        workspaces(`carry(${id}, ${block}, ${index}, "${monitor.name}")`);
    }

    function moveToGroup(monitor: var, id: int, block: int): void {
        workspaces(`move_to_group(${block}, ${id}, "${monitor.name}")`);
    }

    function windowAddress(address: string): string {
        return address.startsWith("0x") ? address : `0x${address}`;
    }

    function moveWindowTo(address: string, id: int, beside: string, side: string, place: var): void {
        const by = beside !== "" ? `"${windowAddress(beside)}", "${side}"` : "nil, nil";
        const at = place ? `, ${Math.round(place.x)}, ${Math.round(place.y)}` : "";
        workspaces(`move_window_to("${windowAddress(address)}", ${id}, ${by}${at})`);
    }

    function moveWindowBetween(monitor: var, address: string, block: int, index: int): void {
        workspaces(`move_window_between("${windowAddress(address)}", ${block}, ${index}, "${monitor.name}")`);
    }

    function moveWindowAfter(monitor: var, address: string, block: int): void {
        workspaces(`move_window_after("${windowAddress(address)}", ${block}, "${monitor.name}")`);
    }

    function focusWindow(address: string): void {
        workspaces(`focus_window("${windowAddress(address)}")`);
    }

    function closeWindow(address: string): void {
        workspaces(`close_window("${windowAddress(address)}")`);
    }

    function closeWindows(id: int): void {
        workspaces(`close_windows(${id})`);
    }

    function deleteWorkspace(monitor: var, id: int): void {
        workspaces(`delete_workspace(${id}, "${monitor.name}")`);
    }

    function deleteGroup(monitor: var, block: int): void {
        workspaces(`delete_group(${block}, "${monitor.name}")`);
    }

    function moveGroupTo(block: int, target: string): void {
        workspaces(`move_group_to_monitor(${block}, "${target}")`);
    }

    // The stand-in's screen is the laptop's panel; the named group is desk position 1's.
    function positionOf(block: int): string {
        return ["panel", "1"][block] ?? "";
    }
}
