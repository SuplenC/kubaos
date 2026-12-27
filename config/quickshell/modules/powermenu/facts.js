.pragma library

// What the power menu says before it acts: the line over the tiles, its facts as chips, and the
// words of the apps that won't quit, each from what the shell knows (`PowerMenu.qml` reads them).
//
// `known` is `{ uptime, battery, windows, waiting, start, blocking }`: seconds since boot
// (/proc/uptime); the battery `{ percentage, icon, asleep }` or null without one (UPower, and
// `asleep` how long it lasts asleep, "about 9 days asleep", from the sleeps `SleepDrain` measured,
// empty before any); how many windows the desktop
// holds (Hyprland); whether an installed update waits for a restart (/run/reboot-required, which
// names no release); how long the last start took in seconds, or -1 when not known (systemd's
// timestamps); and the apps holding a lock that blocks a shut down `[{ who, why, pid, pids }]`
// (logind).

const LOCK = 0;
const SUSPEND = 1;
const LOGOUT = 2;
const RESTART = 3;
const SHUTDOWN = 4;

// What the action at `index` does, in a sentence: Suspend's naming the battery only on a machine
// with one, Restart's with an update waiting for it, and how long the last start took when that
// was measured.
function lead(index, known) {
    const suspend = known.battery ? "Sleeps until you're back. The battery barely notices." : "Sleeps until you're back.";
    const update = known.start > 0 ? `Off, update, back on. Takes ${about(known.start)}.` : "Off, update, back on.";
    return ["Locks the screen. Everything keeps running behind it.", suspend, "Closes everything you have open. KubaOS stays up.", known.waiting ? update : "Off and back on. The oldest fix there is.", "Closes everything and turns the lights off."][index] ?? "";
}

// "about 40 s" to the nearest 5 under a minute, "about 2 min" past it.
function about(seconds) {
    if (seconds < 57.5)
        return `about ${Math.max(5, Math.round(seconds / 5) * 5)} s`;
    return `about ${Math.round(seconds / 60)} min`;
}

// The line while a held action is held: once the sign is up, it can't be stopped.
function holding(index) {
    return ["", "", "Keep holding to log out.", "Keep holding. Once the sign's up, it's restarting.", "Keep holding. Once the sign's up, it's going down."][index] ?? "";
}

// The line once the apps' locks couldn't be read for a held action, which then didn't run.
function unchecked() {
    return "Couldn't check which apps won't quit.";
}

// The line while a restart or shut down sent is under way, which takes no other.
function underWay(action) {
    return action === "reboot" ? "Already restarting." : "Already shutting down.";
}

// The line once a held action meets `count` apps that won't quit.
function waitingOn(count) {
    return count === 1 ? "Waiting on 1 app. It won't quit on its own." : `Waiting on ${count} apps. They won't quit on their own.`;
}

// "Up 3 d 4 h": days and hours, or hours and minutes under a day, or minutes under an hour.
function upFor(seconds) {
    const minutes = Math.floor(seconds / 60);
    const hours = Math.floor(minutes / 60);
    const days = Math.floor(hours / 24);
    if (days > 0)
        return `Up ${days} d ${hours % 24} h`;
    if (hours > 0)
        return `Up ${hours} h ${minutes % 60} min`;
    return `Up ${minutes} min`;
}

// The apps' names, the first two and how many more.
function named(blocking) {
    const names = blocking.map(each => String(each.who).replace(/\s+/g, " "));
    return names.length > 2 ? `${names.slice(0, 2).join(", ")} and ${names.length - 2} more` : names.join(", ");
}

// The chip naming the apps that won't quit, in `warning`.
function blockedChip(blocking) {
    const names = named(blocking);
    return {
        icon: "warning",
        text: blocking.length === 1 ? `1 app isn't done: ${names}` : `${blocking.length} apps aren't done: ${names}`,
        kind: "Warning"
    };
}

// The facts beside the line for the action at `index`, each `{ icon, text, kind }`.
function facts(index, known) {
    const chip = (icon, text) => ({
            icon: icon,
            text: text,
            kind: "Neutral"
        });
    const up = chip("schedule", upFor(known.uptime));
    const level = known.battery ? `${Math.round(known.battery.percentage * 100)}%` : "";
    const battery = known.battery ? chip(known.battery.icon, level) : null;
    const asleep = known.battery ? chip(known.battery.icon, [level, known.battery.asleep ?? ""].filter(each => each !== "").join(", ")) : null;
    const blocked = known.blocking.length > 0 && index >= LOGOUT ? blockedChip(known.blocking) : null;
    const windows = known.windows > 0 ? chip("desktop_windows", known.windows === 1 ? "1 window closes" : `${known.windows} windows close`) : null;
    const waiting = known.waiting;
    const lists = [[up, battery], [asleep], [blocked ?? windows], [waiting ? chip("system_update_alt", "Finishes an update") : up, blocked], [blocked, up, waiting ? chip("system_update_alt", "An update waits for a restart") : null]];
    return (lists[index] ?? []).filter(each => each !== null);
}

// The words of the blocker: its title, and the Danger banner's title and body.
function blockerTitle(count) {
    return count === 1 ? "1 app won't quit" : `${count} apps won't quit`;
}

function quitTitle(count) {
    return count === 1 ? "Quit it anyway" : "Quit them anyway";
}

function quitBody(count) {
    return count === 1 ? "It closes at once; anything unsaved in it is lost." : "They close at once; anything unsaved in them is lost.";
}

// Whether `app` runs as process `pid`: any of its processes holding a lock.
function runs(app, pid) {
    return pid > 0 && (app.pids ?? [app.pid]).includes(pid);
}

// Whether the window of process `pid` belongs to an app that won't quit.
function blocks(blocking, pid) {
    return blocking.some(each => runs(each, pid));
}

// Why the window of process `pid` won't quit, for the chip on it: its app's own words.
function whyOf(blocking, pid) {
    return blocking.find(each => runs(each, pid))?.why ?? "";
}

// The window Show brings forward for `app`: of Hyprland's windows `[{ address, pid, focus }]`
// (`focus` its place in the focus history, 0 the latest), the one of its processes used last, on
// any workspace or screen; or empty.
function windowOf(app, windows) {
    const its = windows.filter(each => runs(app, each.pid)).sort((a, b) => a.focus - b.focus);
    return its[0]?.address ?? "";
}
