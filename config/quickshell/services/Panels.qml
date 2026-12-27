pragma Singleton

import Quickshell

// Which overlay panel is open (controlcenter, notifications, audio, powermenu, wallpaper, clock,
// traymenu, playersmenu, sysmon, counters, timekeeping, workspaces, or "") and on which screen.
// Only one panel is open at a time. One opened by itself (`quiet`: a timer or an alarm ringing)
// leaves the keyboard with the window in use until it is pressed. One opened by a key (`keyed`,
// `openByKey`, which the Audio panel's keybind and the Command menu use, through `qs ipc`) lights
// the control the keyboard lands on; the Audio panel opened by the pointer lights nothing until a
// key is used.
Singleton {
    id: root

    property string current: ""
    property bool quiet: false
    property bool keyed: false
    property ShellScreen screen: Hypr.focusedScreen

    // A screen unplugged takes its open panel with it: Quickshell deletes the screen's object,
    // which leaves `screen` null and the panel drawn nowhere, and the next toggle would close it
    // rather than open it.
    onScreenChanged: {
        if (!root.screen)
            root.close();
    }

    function open(name: string): void {
        if (Session.locked)
            return;
        root.screen = Hypr.focusedScreen;
        root.quiet = false;
        root.keyed = false;
        root.current = name;
    }

    // Opens `name` as a key asked for it; set before `current`, so the panel opening reads it.
    function openByKey(name: string): void {
        if (Session.locked)
            return;
        root.screen = Hypr.focusedScreen;
        root.quiet = false;
        root.keyed = true;
        root.current = name;
    }

    // Opens `name` by itself, leaving the keyboard where it is; one open already keeps its keys.
    function openQuietly(name: string): void {
        if (Session.locked || root.current === name)
            return;
        root.screen = Hypr.focusedScreen;
        root.quiet = true;
        root.keyed = false;
        root.current = name;
    }

    function close(): void {
        root.current = "";
        root.quiet = false;
        root.keyed = false;
    }

    function toggle(name: string): void {
        if (root.current === name)
            close();
        else
            open(name);
    }

    function toggleByKey(name: string): void {
        if (root.current === name)
            close();
        else
            openByKey(name);
    }
}
