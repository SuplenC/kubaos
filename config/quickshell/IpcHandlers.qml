import QtQuick
import Quickshell
import Quickshell.Io
import qs.services
import qs.modules.overview

// Entry points for `qs ipc call <target> <function>`, bound in Hyprland.
// The table in docs/CONTRACTS.md is the source of truth; keep them in sync.
Scope {
    IpcHandler {
        target: "controlcenter"

        function toggle(): void {
            Panels.toggle("controlcenter");
        }

        // The Wi-Fi tab, which scans while it shows.
        function wifi(): void {
            Net.show();
        }

        // The Bluetooth tab, which scans for devices to pair while it shows.
        function bluetooth(): void {
            Bt.show();
        }

        // The Keyboard tab: the layouts, "Add a language…" and the Mac accents.
        function keyboard(): void {
            Keyboard.show();
        }
    }

    IpcHandler {
        target: "audio"

        // The Audio panel, under the mute pill: opened, or closed if it is open. Its keybind and
        // the Command menu call it, so it opens as a key opens it.
        function toggle(): void {
            Panels.toggleByKey("audio");
        }

        // The Command menu's Audio device: the panel's one default picked by its key, as the
        // panel picks it, answering the key, or "" for one the shell's device list doesn't hold;
        // and the key of the one in use.
        function device(key: string): string {
            return Audio.pickDefault(key) ? key : "";
        }

        function chosen(): string {
            return Audio.chosen?.key ?? "";
        }
    }

    IpcHandler {
        target: "bluetooth"

        // Whether Nearby lists the devices that send no name: show or hide. Remembered.
        function unnamed(state: string): string {
            if (state !== "show" && state !== "hide")
                return `unknown state '${state}': show or hide`;
            Bt.setShowUnnamed(state === "show");
            return Bt.showUnnamed ? "show" : "hide";
        }
    }

    // The Overview, on every screen at once.
    IpcHandler {
        target: "overview"

        function toggle(): void {
            Overview.toggle();
        }

        function open(): void {
            Overview.show();
        }

        function close(): void {
            Overview.hide("", "", null);
        }
    }

    IpcHandler {
        target: "powermenu"

        function toggle(): void {
            Overview.togglePowerMenu();
        }
    }

    IpcHandler {
        target: "wallpaper"

        function toggle(): void {
            Panels.toggle("wallpaper");
        }

        // The picker opened on a view: picture, desktop or lock; already open, it goes to that
        // view. Locked, nothing opens.
        function view(name: string): string {
            if (!["picture", "desktop", "lock"].includes(name))
                return `unknown view '${name}': picture, desktop or lock`;
            if (Session.locked)
                return "locked: the wallpaper picker opens once the session is unlocked";
            // Open first: the panel moving to the focused screen shuts the other screen's gallery
            // before the view is asked for, so the one opening takes it.
            Panels.open("wallpaper");
            Wallpapers.openOn = name;
            return name;
        }

        // Wallpaper motion: always, ac or never. Remembered.
        function animate(mode: string): string {
            return Motion.setMode(mode) ? Motion.mode : `unknown mode '${mode}': always, ac or never`;
        }

        // JSON: what's shown, the motion mode, whether motion is allowed
        // right now, and which screens are playing which video.
        function status(): string {
            return JSON.stringify({
                wallpaper: Wallpapers.shown,
                video: Wallpapers.isVideo(Wallpapers.shown),
                mode: Motion.mode,
                allowed: Motion.allowed,
                onBattery: Motion.onBattery,
                screensOff: Motion.screensOff,
                playing: Motion.playing
            });
        }
    }

    IpcHandler {
        target: "session"

        function lock(): void {
            Session.lock();
        }

        // `scripts/dot-session` waits for false before it restarts the shell.
        function locked(): bool {
            return Session.locked;
        }
    }

    IpcHandler {
        target: "recorder"

        function toggle(): void {
            Recorder.toggle();
        }

        function stop(): void {
            Recorder.stop();
        }
    }

    IpcHandler {
        target: "clock"

        function toggle(): void {
            if (Panels.current === "clock")
                Panels.close();
            else
                Time.openOn("clock", "home");
        }

        // The card on home's weather.
        function weather(): void {
            Time.openOn("weather", "home");
        }

        // The card with the day `text` lands on picked: `next friday`, `days until christmas`.
        function search(text: string): void {
            Time.search(text);
        }

        // Starts a timer (25m, 1h30m, 90 seconds, pasta 10 min); a notification says why it
        // didn't. The time-keeping pill shows it.
        function timer(duration: string): void {
            Time.make(duration, "timer", error => {
                if (error !== "")
                    Time.notify("No timer", error);
            });
        }

        // Sets an alarm (7:30, 6pm, friday 17:00, 7:30 weekdays); a notification says why it
        // didn't.
        function alarm(time: string): void {
            Time.make(time, "alarm", error => {
                if (error !== "")
                    Time.notify("No alarm", error);
            });
        }

        // Starts the stopwatch, or stops it and runs it on; the pill shows it.
        function stopwatch(): void {
            Time.keep("toggle", "stopwatch", "");
        }

        // JSON: whether the engine runs, today, the zones, the countdowns' names,
        // the time-keeping things, what rings and when the next is due, and
        // whether the popup is open.
        function status(): string {
            return JSON.stringify(Object.assign(Time.status(), {
                open: Panels.current === "clock"
            }));
        }
    }

    IpcHandler {
        target: "timekeeping"

        // The time-keeping sheet, under its pill: opened, or closed if it is open.
        function toggle(): void {
            Panels.toggle("timekeeping");
        }

        function open(): void {
            Panels.open("timekeeping");
        }
    }

    IpcHandler {
        target: "sysmon"

        function toggle(): void {
            Sysmon.toggle();
        }

        function open(): void {
            Sysmon.show();
        }

        // The panel on process `pid`'s details, with End and Kill.
        function process(pid: int): void {
            Sysmon.showProcess(pid);
        }

        // The bar's pill: on, off or toggle. Remembered in sysmon.toml.
        function pill(state: string): string {
            const value = state === "toggle" ? (Sysmon.settings.pill ? "off" : "on") : state;
            Sysmon.set("pill", value, error => {
                if (error !== "")
                    console.warn(`Sysmon: ${error}`);
            });
            return value;
        }

        // What an alert's button asked for: open, process:<pid>,
        // files:<mount> or power-saver.
        function act(action: string): void {
            Sysmon.act(action);
        }

        // JSON: whether the engine runs, the mode it samples in, the pill's
        // settings, whether a sample has come and the panel is open.
        function status(): string {
            return JSON.stringify(Sysmon.status());
        }
    }

    IpcHandler {
        target: "notifications"

        // The notifications panel (SUPER + N).
        function toggle(): void {
            Panels.toggle("notifications");
        }

        function open(): void {
            Panels.open("notifications");
        }

        function toggleDnd(): void {
            Notifs.toggleDnd();
        }

        // Do not disturb on or off, whatever it is now: during a share or a fullscreen window,
        // off holds until that ends.
        function dnd(state: string): string {
            if (state !== "on" && state !== "off")
                return `unknown state '${state}': on or off`;
            Notifs.setDnd(state === "on");
            return Notifs.dnd ? "on" : "off";
        }

        function clear(): void {
            Notifs.clear();
        }

        // JSON: how many there are and are unread, and whether Do not disturb is on and why.
        function status(): string {
            return JSON.stringify({
                count: Notifs.count,
                unread: Notifs.unreadCount,
                dnd: Notifs.dnd,
                reason: Notifs.dndReason,
                open: Panels.current === "notifications"
            });
        }
    }
}
