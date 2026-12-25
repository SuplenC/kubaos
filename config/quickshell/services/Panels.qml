pragma Singleton

import Quickshell

// Which overlay panel is open (controlcenter, notifications, audio, powermenu, wallpaper, clock,
// traymenu, playersmenu, sysmon, counters, timekeeping, workspaces, or "") and on which screen. Only one panel is
// open at a time. One opened by itself (`quiet`: a timer or an alarm ringing) leaves the keyboard
// with the window in use until it is pressed.
Singleton {
    id: root

    property string current: ""
    property bool quiet: false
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
        root.current = name;
    }

    // Opens `name` by itself, leaving the keyboard where it is; one open already keeps its keys.
    function openQuietly(name: string): void {
        if (Session.locked || root.current === name)
            return;
        root.screen = Hypr.focusedScreen;
        root.quiet = true;
        root.current = name;
    }

    function close(): void {
        root.current = "";
        root.quiet = false;
    }

    function toggle(name: string): void {
        if (root.current === name)
            close();
        else
            open(name);
    }
}
