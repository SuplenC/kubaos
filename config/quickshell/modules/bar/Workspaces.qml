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
//
// A workspace carried along the bar moves its windows, never its number: the places stay, so
// SUPER + 3 goes to what is now third. Let go off the bar, or on another screen's, the carry is
// given up. A right click opens its menu, the library's `Menu` under it: a workspace's actions under
// "Workspace N", then its group's under "This group"; on a group's name or `+`, the group's alone,
// under its name. While a workspace is carried, a menu is open or a name is typed over, the
// workspaces are a modal panel (`workspaces`), so the keyboard comes here and Esc gives it up; a
// click elsewhere closes it.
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

    // The menu open: on workspace `workspace` (0 for a group's own) of the group of `block`, and
    // its submenu shown, "group" or "screen", "" for none; null while none is open.
    property var menuOn: null
    property string submenu: ""
    // The groups as the menu opened, so what it lists holds still while it is open.
    property var menuGroups: []
    // Where the menu hangs from, in the window's coordinates.
    property real menuX: 0
    property real menuY: 0
    readonly property Item windowItem: Window.window ? Window.window.contentItem : null
    // The open menu's rows: what each shows, as `Menu` takes it, what taking it does, and whether
    // the menu stays open for it, as it does for a submenu and the way back.
    readonly property var rows: root.menuOn ? root.rowsOf(root.menuOn, root.submenu) : []

    function groupName(group: var): string {
        return group.name || `Group ${group.block + 1}`;
    }

    function rowsOf(on: var, submenu: string): var {
        const groups = root.menuGroups;
        const group = groups.find(each => each.block === on.block);
        if (!group)
            return [];
        if (submenu !== "") {
            const back = [
                {
                    entry: {
                        text: "Back",
                        icon: "arrow_back"
                    },
                    act: () => root.showSub(""),
                    stays: true
                },
                {
                    entry: {
                        separator: true
                    }
                }
            ];
            if (submenu === "group")
                return [...back, ...groups.filter(each => each.block !== group.block).map(each => ({
                                entry: {
                                    text: root.groupName(each),
                                    enabled: each.spaces.length < 10
                                },
                                act: () => Hypr.moveToGroup(root.monitor, on.workspace, each.block)
                            }))];
            return [...back, ...root.screensFor(group).map(name => ({
                            entry: {
                                text: root.screenName(name)
                            },
                            act: () => Hypr.moveGroupTo(group.block, name)
                        }))];
        }
        const rows = [];
        if (on.workspace > 0) {
            const space = group.spaces.find(each => each.id === on.workspace);
            rows.push({
                entry: {
                    heading: `Workspace ${space?.number ?? Hypr.slotOf(on.workspace)}`
                }
            }, {
                entry: {
                    text: "Move to group",
                    submenu: true,
                    enabled: groups.length > 1
                },
                act: () => root.showSub("group"),
                stays: true
            }, {
                entry: {
                    text: "Close all windows",
                    enabled: space?.occupied === true
                },
                act: () => Hypr.closeWindows(on.workspace)
            }, {
                entry: {
                    text: "Delete workspace",
                    held: true
                },
                act: () => Hypr.deleteWorkspace(root.monitor, on.workspace)
            }, {
                entry: {
                    separator: true
                }
            });
        }
        rows.push({
            entry: {
                heading: on.workspace > 0 ? "This group" : root.groupName(group)
            }
        }, {
            entry: {
                text: "Rename",
                enabled: group.borrowed && group.name !== "" && /^[0-9]+$/.test(Hypr.positionOf(group.block))
            },
            act: () => root.renaming = group.block
        }, {
            entry: {
                text: "Move to screen",
                submenu: true,
                enabled: root.screensFor(group).length > 0
            },
            act: () => root.showSub("screen"),
            stays: true
        }, {
            entry: {
                text: "Delete group",
                held: true
            },
            act: () => Hypr.deleteGroup(root.monitor, group.block)
        });
        return rows;
    }

    // The connectors of the screens `group` can move to: any but this one for this screen's own
    // group; any for a borrowed one, this one too, where it joins this screen's own group.
    function screensFor(group: var): var {
        const names = Hyprland.monitors.values.map(monitor => monitor.name);
        return group.borrowed ? names : names.filter(name => name !== root.monitor?.name);
    }

    // A screen as the menu names it: the laptop's own panel, or an external one by its desk
    // position.
    function screenName(connector: string): string {
        const position = Hypr.positionOf(Hypr.blocks[connector] ?? -1);
        return position === "panel" || position === "" && connector.startsWith("eDP") ? "Laptop" : `External ${position || connector}`;
    }

    // Opens the menu of workspace `workspace` (0 for the group's own) of the group of `block` under
    // `under`, `space.s12` below the bar less the menu's inset, its start at `under`'s.
    function showMenu(workspace: int, block: int, under: Item): void {
        if (!root.windowItem)
            return;
        const at = under.mapToItem(root.windowItem, 0, 0);
        const foot = root.mapToItem(root.windowItem, 0, root.height);
        root.menuGroups = root.groups;
        root.submenu = "";
        root.menuX = Math.max(K.Tokens.space.s8, Math.min(at.x, root.windowItem.width - K.Tokens.size.menu - K.Tokens.space.s8));
        root.menuY = foot.y + K.Tokens.space.s12 - K.Tokens.space.s4;
        root.menuOn = {
            workspace,
            block
        };
        root.marked = workspace;
        menu.currentIndex = -1;
        Panels.open("workspaces");
        menu.forceActiveFocus();
    }

    function showSub(name: string): void {
        root.submenu = name;
        menu.currentIndex = -1;
        menu.forceActiveFocus();
    }

    function closeMenu(): void {
        root.menuOn = null;
        root.submenu = "";
        root.marked = 0;
    }

    // The workspaces are the modal panel while anything of theirs takes the keyboard, and stop
    // being it once nothing does.
    function settle(): void {
        const busy = root.carrying || root.menuOn !== null || root.renaming >= 0;
        if (busy && Panels.current !== "workspaces")
            Panels.open("workspaces");
        else if (!busy && Panels.current === "workspaces")
            Panels.close();
    }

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
    menuOpen: root.menuOn !== null
    onChosen: id => Hypr.focusOn(root.monitor, id)
    onCarried: (id, block, index) => Hypr.carry(root.monitor, id, block, index)
    onMenuAsked: (workspace, block, under) => root.showMenu(workspace, block, under)
    onRenamed: (block, name) => Quickshell.execDetached(["kubaos", "workspaces", "name", Hypr.positionOf(block), name])
    onRenameEnded: root.renaming = -1
    onCarryingChanged: root.settle()
    onMenuOpenChanged: root.settle()
    onRenamingChanged: root.settle()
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

    // Another panel opening, a click elsewhere or Esc on the frame ends what was going on here.
    Connections {
        target: Panels

        function onCurrentChanged(): void {
            if (Panels.current === "workspaces")
                return;
            root.closeMenu();
            root.giveUp();
            root.renaming = -1;
        }
    }

    // Over the frame's window, above everything in the bar.
    K.Popover {
        id: popover

        parent: root.windowItem ?? root
        floating: true
        overDesktop: true
        menu: true
        fixedWidth: K.Tokens.size.menu
        x: root.menuX
        y: root.menuY
        shown: root.menuOn !== null && Panels.current === "workspaces"

        // Kept as they were while the menu fades out.
        Binding {
            target: menu
            property: "entries"
            value: root.rows.map(row => row.entry)
            when: popover.shown
            restoreMode: Binding.RestoreNone
        }

        K.Menu {
            id: menu

            onActivated: index => {
                const row = root.rows[index];
                if (!row?.act)
                    return;
                // Acted on first, so a rename takes the keyboard before the menu lets it go.
                row.act();
                if (!row.stays)
                    root.closeMenu();
            }
            // Esc backs out of a submenu, and closes the menu from its top.
            onDismissed: {
                if (root.submenu !== "")
                    root.showSub("");
                else
                    root.closeMenu();
            }
        }
    }
}
