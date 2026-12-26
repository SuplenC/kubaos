pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import "session.js" as Start

// Lock state, power actions, how long the machine has been up and how long its last start took.
Singleton {
    id: root

    // Survives config hot-reloads so editing the shell never drops the lock.
    readonly property bool locked: persisted.locked
    // Seconds since boot, as last read (`readUptime`): the power menu reads it as it opens.
    property real uptime: 0
    // How long the last start took by itself, in seconds, as systemd measured it (firmware,
    // loader, kernel and userspace up to the desktop, as `systemd-analyze` adds them), or -1 when
    // not known: unread, or on a machine whose disk waits for a passphrase as it starts, where the
    // time a person took to type it is in the kernel's share.
    property real startSeconds: -1
    // Whether the disk asks for a passphrase as the machine starts (/etc/crypttab).
    property bool asksAtStart: false
    // Locked from the power menu's look at Lock: `{ screen, look }`, the screen the menu was on and
    // the look's numbers, which that screen's lock starts from. Null otherwise.
    property var lockedFrom: null
    // Whether the lock covers every screen (`WlSessionLock.secure`, which the lock module sets):
    // what stood over the desktop as it locked may go then.
    property bool secure: false
    // The reboot or power off under way ("reboot", "poweroff"), from when it is sent until
    // `dot-session` refuses it, or a minute after logind took it (`UnderWay`), or empty: nothing
    // cancels it, and no other goes meanwhile.
    readonly property string going: underWay.action

    onLockedChanged: lockFile.setText(locked ? "locked\n" : "")

    // Locked first, then the panel closed: a panel that hears its close finds the session locked
    // already, so the power menu's room stands where it is, over the dark or the look, until the
    // lock covers the screen, rather than lifting or closing over the desktop in between.
    function lock(): void {
        persisted.locked = true;
        Panels.close();
    }

    // Locks from the power menu's look at Lock on `screen`, standing at `look`'s numbers.
    function lockFrom(screen: string, look: var): void {
        root.lockedFrom = {
            screen: screen,
            look: look
        };
        root.lock();
    }

    // Only the lock screen calls this, after PAM succeeded. A security key's
    // touch is no keyboard or mouse input, so neither hypridle's resume nor
    // Hyprland lights screens its idle timer turned off: light them here,
    // the way hypridle's resume does, lid sync after so a failing script
    // leaves them on.
    function unlock(): void {
        root.lockedFrom = null;
        persisted.locked = false;
        Quickshell.execDetached(["sh", "-c", `hyprctl dispatch 'hl.dsp.dpms({ action = "enable" })'; exec dot-hypr-lid sync`]);
    }

    // The power menu's Reboot or Power off didn't go ahead: logind wouldn't take it, an app holds
    // a lock, or neither could be read, and `dot-session` stopped nothing; or it never started.
    signal refused(string action)

    function suspend(): void {
        Quickshell.execDetached(["systemctl", "suspend"]);
    }

    // `dot-session leave` stops the session's services first, while Hyprland
    // still runs, so they don't hold the shutdown.
    function logout(): void {
        Quickshell.execDetached(["dot-session", "leave", "logout"]);
    }

    // Reboots or powers off once logind says it will take it, else stops nothing and says so
    // (`refused`); `anyway`, past the apps' locks (Quit anyway).
    function reboot(anyway: bool): void {
        root.leave("reboot", anyway);
    }

    function poweroff(anyway: bool): void {
        root.leave("poweroff", anyway);
    }

    function leave(action: string, anyway: bool): void {
        if (!underWay.send(action))
            return;
        leaving.command = ["dot-session", "leave", action].concat(anyway ? ["--anyway"] : []);
        leaving.running = true;
    }

    function readUptime(): void {
        uptimeFile.reload();
    }

    // Reads again how long the last start took.
    function readStart(): void {
        crypttab.reload();
        start.running = true;
    }

    UnderWay {
        id: underWay

        // Said in the same critical toast as a scheduled one refused, so it isn't only the desktop
        // coming back.
        onRefused: action => {
            Quickshell.execDetached(["kubaos-idle", "refused", action]);
            root.refused(action);
        }
    }

    Process {
        id: leaving

        onExited: code => underWay.ended(code)
        onRunningChanged: {
            if (!leaving.running)
                underWay.stopped();
        }
    }

    // systemd's own clock of the last start, in microseconds: before the kernel (firmware, then
    // the loader), and from the kernel to the desktop.
    Process {
        id: start

        command: ["busctl", "--json=short", "get-property", "org.freedesktop.systemd1", "/org/freedesktop/systemd1", "org.freedesktop.systemd1.Manager", "FirmwareTimestampMonotonic", "FinishTimestampMonotonic"]
        stdout: StdioCollector {
            onStreamFinished: root.startSeconds = root.asksAtStart ? -1 : Start.startSeconds(text)
        }
    }

    FileView {
        id: crypttab

        path: "/etc/crypttab"
        printErrors: false
        blockLoading: true
        onLoaded: root.asksAtStart = Start.asksAtStart(crypttab.text())
        onLoadFailed: root.asksAtStart = false
    }

    FileView {
        id: uptimeFile

        path: "/proc/uptime"
        printErrors: false
        onLoaded: root.uptime = Number(uptimeFile.text().split(" ")[0]) || 0
    }

    PersistentProperties {
        id: persisted

        reloadableId: "session"

        property bool locked: false
    }

    // The lock outlives the shell. A shell that died with the screen locked
    // leaves Hyprland locked with no lock screen; the next one finds this file
    // saying so and locks again as it starts, taking the session lock over
    // (`allow_session_lock_restore`, `config/hypr/looks.lua`). In
    // $XDG_RUNTIME_DIR, so a new login starts unlocked.
    FileView {
        id: lockFile

        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/kubaos-session-lock`
        // Read and written at once: the shell locks before its first frame,
        // and a crash right after locking still finds the file saying so.
        blockLoading: true
        blockWrites: true
        printErrors: false
    }

    // HAZARD: read `text()` here, not in the FileView's `onLoaded`. A blocking
    // load finishes while the FileView is built, before its handlers are
    // connected, so `loaded` reaches nobody.
    Component.onCompleted: {
        if (lockFile.text().trim() === "locked")
            persisted.locked = true;
    }
}
