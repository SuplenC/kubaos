.pragma library

// What the power menu says before it acts: the line over the tiles, its facts as chips, and the
// words of the apps that won't quit, each from what the shell knows (`PowerMenu.qml` reads them).
//
// `known` is `{ uptime, battery, windows, waiting, blocking }`: seconds since boot
// (/proc/uptime), the battery `{ percentage, icon }` or null without one (UPower), how many windows
// the desktop holds (Hyprland), the release whose install a restart finishes `{ version, codename }`
// or null when no restart waits (/run/reboot-required, /var/lib/kubaos/release), and the apps
// holding a lock that blocks a shut down `[{ who, why, pid }]` (logind).

const LOCK = 0;
const SUSPEND = 1;
const LOGOUT = 2;
const RESTART = 3;
const SHUTDOWN = 4;

// What the action at `index` does, in a sentence; Restart's with an update waiting for it.
function lead(index, waiting) {
    return ["Locks the screen. Everything keeps running behind it.", "Sleeps until you're back. The battery barely notices.", "Closes everything you have open. KubaOS stays up.", waiting ? "Off, update, back on. Takes about 40 s." : "Off and back on. The oldest fix there is.", "Closes everything and turns the lights off."][index] ?? "";
}

// The line while a held action is held: once the sign is up, it can't be stopped.
function holding(index) {
    return ["", "", "Keep holding to log out.", "Keep holding. Once the sign's up, it's restarting.", "Keep holding. Once the sign's up, it's going down."][index] ?? "";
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

// The release's name as `kubaos update` says it: "Shinjuku 0.1.3", or "0.1.3" without a codename.
function releaseName(release) {
    const codename = release.codename ?? "";
    return codename === "" ? release.version : `${codename.charAt(0).toUpperCase()}${codename.slice(1)} ${release.version}`;
}

// The chip naming the apps that won't quit, in `warning`.
function blockedChip(blocking) {
    const names = blocking.map(each => each.who).join(", ");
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
    const battery = known.battery ? chip(known.battery.icon, `${Math.round(known.battery.percentage * 100)}%`) : null;
    const blocked = known.blocking.length > 0 && index >= LOGOUT ? blockedChip(known.blocking) : null;
    const windows = known.windows > 0 ? chip("desktop_windows", known.windows === 1 ? "1 window closes" : `${known.windows} windows close`) : null;
    const waiting = known.waiting;
    const lists = [[up, battery], [battery], [blocked ?? windows], [waiting ? chip("system_update_alt", `Installs ${releaseName(waiting)}`) : up, blocked], [blocked, up, waiting ? chip("system_update_alt", `${waiting.version} waits for a restart`) : null]];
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
    return count === 1 ? "What it holds is lost." : "What they hold is lost.";
}

// Whether the window of process `pid` belongs to an app that won't quit.
function blocks(blocking, pid) {
    return pid > 0 && blocking.some(each => each.pid === pid);
}

// Why the window of process `pid` won't quit, for the chip on it: its app's own words.
function whyOf(blocking, pid) {
    return blocking.find(each => each.pid === pid)?.why ?? "";
}
