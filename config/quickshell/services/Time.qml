pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import qs.settings
import "../modules/timekeeping/keeping.js" as Keeping

// The clock card's state, and the time-keeping things: timers, alarms,
// countdowns and the stopwatch.
//
// Dates come from `kubaos-clock serve`, one process for the shell's life: a
// request is a line of JSON on its stdin, the reply a line on its stdout with
// the request's id. A keystroke in the date search costs a line each way, not
// a process. The settings file (~/.config/kubaos/desktop/clock/clock.toml) is watched,
// so a change from the Command menu shows at once.
//
// The time-keeping things are the engine's, in its file, so they outlive the
// shell: this asks it what is due at the next moment one is, rings what it
// says rings with a notification and a sound until answered (to the engine's
// cap), and opens the time-keeping sheet by itself without the keyboard.
Singleton {
    id: root

    readonly property string configDir: UserLayer.dir("clock")
    readonly property string sound: (Quickshell.env("XDG_DATA_HOME") || `${Quickshell.env("HOME")}/.local/share`) + "/kubaos/clock/alarm.oga"

    // What `{"op":"state"}` answers: settings, today, clocks, countdowns.
    property var state: ({})
    readonly property bool ready: state.settings !== undefined
    readonly property var settings: state.settings ?? ({})
    // The engine's reason the settings were not read, or "".
    readonly property string problem: state.problem ?? ""
    // The engine is running; false where kubaos-clock isn't installed.
    readonly property bool available: engine.running

    // How the shell writes times and dates: the clock settings' `time_format`
    // and `date_order`, else the locale's, which Qt reads from LC_TIME. Until
    // the engine answers, the locale's.
    readonly property bool twelveHourByLocale: root.localeTwelveHour(Qt.locale().timeFormat(Locale.ShortFormat))
    readonly property bool dayFirstByLocale: root.localeDayFirst(Qt.locale().dateFormat(Locale.LongFormat))
    readonly property bool twelveHour: settings.timeFormat ? settings.timeFormat === "12h" : twelveHourByLocale
    readonly property bool dayFirst: settings.dateOrder ? settings.dateOrder === "day-month" : dayFirstByLocale
    // Hours and minutes alone, for a face that puts the seconds or AM/PM apart.
    readonly property string clockFormat: twelveHour ? "h:mm" : "HH:mm"
    readonly property string timeFormat: twelveHour ? "h:mm AP" : "HH:mm"
    readonly property string shortDateFormat: dayFirst ? "ddd d MMM" : "ddd MMM d"
    readonly property string dateFormat: dayFirst ? "dddd, d MMMM" : "dddd, MMMM d"
    readonly property string fullDateFormat: dayFirst ? "dddd, d MMMM yyyy" : "dddd, MMMM d, yyyy"
    // A day's title in the clock card: no comma between its weekday and the day after it.
    readonly property string dayTitleFormat: dayFirst ? "dddd d MMMM" : "dddd, MMMM d"

    // The time-keeping things `kubaos-clock` keeps (`crates/kubaos-clock/src/keeping.rs`): timers,
    // alarms, the countdowns and the stopwatch, what rings, when the next one is due and the
    // snooze's minutes. `modules/timekeeping/keeping.js` reads them.
    readonly property var keeping: state.keeping ?? ({
            things: [],
            ringing: null,
            next: null,
            snooze: 10
        })
    readonly property var things: root.keeping.things ?? []
    readonly property var ringing: root.keeping.ringing ?? null
    // How the time-keeping rows write a time and a date.
    readonly property var formats: ({
            time: root.twelveHour ? "h:mm AP" : "H:mm",
            date: root.shortDateFormat
        })
    // What shows a count by the second (a pill, the sheet), by name: the clock ticks each second
    // only while one does and something counts.
    property var watchers: ({})
    readonly property bool watched: Object.keys(root.watchers).length > 0
    readonly property bool counting: root.watched && Keeping.counts(root.things, Date.now(), root.ringing)
    // The ring the shell has answered with its sound and the sheet, as `key@since`.
    property string heard: ""
    // The ring's sound plays until it is answered, up to the engine's cap.
    property bool sounding: false

    // Now, to the second while something on screen counts; to the minute otherwise.
    readonly property date now: clock.date

    // The clock card's view, "clock" or "weather", and whose weather that is: "home", or another
    // city's by its zone's IANA name.
    property string view: "clock"
    property string whose: "home"

    // What `qs ipc call clock search` asked the card for, until it shows: the date a question
    // lands on is picked in its month.
    property string pendingSearch: ""

    signal showRequested

    // Opens the card on `view`, the weather `whose`, or turns it there if it is open.
    function openOn(view: string, whose: string): void {
        root.view = view;
        root.whose = whose;
        Panels.open("clock");
    }

    // A half of the bar's clock pressed: its view, home's for the weather; pressed again, the card
    // closes.
    function press(view: string): void {
        if (Panels.current === "clock" && root.view === view && (view === "clock" || root.whose === "home"))
            Panels.close();
        else
            root.openOn(view, "home");
    }

    // Opens the card on the clock view with the day `text` lands on picked.
    function search(text: string): void {
        root.pendingSearch = text;
        root.openOn("clock", "home");
        root.showRequested();
    }

    function notify(title: string, body: string): void {
        Quickshell.execDetached(["notify-send", "-a", "Clock", "-i", "alarm-symbolic", title, body]);
    }

    property int nextId: 1
    property var waiting: ({})

    // Sends `op` with `fields`, and calls `done(reply)` with the reply.
    function request(op: string, fields: var, done: var): void {
        if (!engine.running) {
            done?.({ error: "kubaos-clock isn't running" });
            return;
        }
        const id = root.nextId++;
        if (done)
            root.waiting[id] = done;
        engine.write(JSON.stringify(Object.assign({ id: id, op: op }, fields ?? {})) + "\n");
    }

    function refresh(): void {
        request("state", {}, reply => {
            if (!reply.error)
                root.state = reply;
        });
    }

    // A change to the settings: the reply is the new state, or the reason it
    // was refused, which `done` gets.
    function change(op: string, fields: var, done: var): void {
        request(op, fields, reply => {
            if (!reply.error)
                root.state = reply;
            done?.(reply.error ?? "");
        });
    }

    function copy(text: string): void {
        if (text !== "")
            Quickshell.execDetached(["wl-copy", "--", text]);
    }

    // A Qt date or time format without its quoted literals, whose letters
    // would read as fields: es writes "d 'de' MMMM".
    function fields(format: string): string {
        return format.replace(/'[^']*'/g, "");
    }

    // The locale's short time format has an AM/PM field.
    function localeTwelveHour(format: string): bool {
        return /a/i.test(root.fields(format));
    }

    // The locale's long date format puts the day of the month before the
    // month; the weekday's name (ddd, dddd) doesn't count.
    function localeDayFirst(format: string): bool {
        const plain = root.fields(format).replace(/d{3,}/g, "");
        const day = plain.indexOf("d"), month = plain.indexOf("M");
        return day >= 0 && (month < 0 || day < month);
    }

    // `who` shows a count by the second, or no longer does.
    function watch(who: string, on: bool): void {
        const next = Object.assign({}, root.watchers);
        if (on)
            next[who] = true;
        else
            delete next[who];
        root.watchers = next;
    }

    // Makes what `text` reads as (`pasta 10 min`, `7:30 weekdays`, `vacation 30 jan`,
    // `stopwatch`), held to `kind` unless it is ""; `done(error)`, "" once made.
    function make(text: string, kind: string, done: var): void {
        root.change("make", {
            text: text,
            kind: kind
        }, done);
    }

    // What `text` would make: `done({ kind, words })`, or `done(null)` with the examples' words.
    function read(text: string, done: var): void {
        root.request("read", {
            text: text
        }, reply => done?.(reply.reading ?? null, reply.try ?? ""));
    }

    // Does `what` to the thing `key` (`kubaos-clock`'s `keep`): pause, resume, restart, end,
    // remove, on, off, rename, pin, unpin, add, lap, reset, toggle, stop, snooze.
    function keep(what: string, key: string, value: string): void {
        root.change("keep", {
            do: what,
            key: key,
            value: value ?? ""
        }, error => {
            if (error !== "")
                console.warn(`Time: ${what} ${key}: ${error}`);
        });
    }

    // Answers what rings: Stop.
    function stop(): void {
        if (root.ringing)
            root.keep("stop", root.ringing.key, "");
    }

    // Asks the engine what came due: it rings, or says it was missed.
    function tick(): void {
        root.request("tick", {}, reply => {
            if (reply.error)
                return;
            root.state = reply;
            for (const due of reply.due ?? []) {
                const at = Qt.formatDateTime(new Date(due.at), root.formats.time);
                if (due.missed)
                    root.notify("Missed while asleep or off", `${due.title}, due at ${at}`);
                else
                    Quickshell.execDetached(["notify-send", "-a", "Clock", "-i", "alarm-symbolic", "-u", "critical", "Time's up", due.title]);
            }
        });
    }

    // The next moment something is due, ticked then, or in a minute at the latest: a suspend
    // stops the timer's clock, and the machine may wake past it.
    function arm(): void {
        const next = root.keeping.next;
        if (next === null || next === undefined) {
            due.stop();
            return;
        }
        due.interval = Math.max(0, Math.min(root.minute, next - Date.now()));
        due.restart();
    }

    // A ring the shell hasn't answered yet: its sound, and the sheet opened by itself, which leaves
    // the keyboard where it is.
    function answer(): void {
        const ringing = root.ringing;
        const heard = ringing ? `${ringing.key}@${ringing.since}` : "";
        if (heard === root.heard)
            return;
        root.heard = heard;
        root.sounding = ringing !== null && Date.now() < ringing.soundUntil;
        if (ringing && !Session.locked)
            Panels.openQuietly("timekeeping");
    }

    // A minute, in milliseconds: the longest the shell waits before asking what is due.
    readonly property int minute: 60000

    onKeepingChanged: {
        root.arm();
        root.answer();
    }

    Connections {
        target: Session

        function onLockedChanged(): void {
            if (!Session.locked && root.ringing)
                Panels.openQuietly("timekeeping");
        }
    }

    Timer {
        id: due

        onTriggered: {
            const next = root.keeping.next;
            if (next !== null && next !== undefined && Date.now() >= next)
                root.tick();
            else
                root.arm();
        }
    }

    // The sound stops at the engine's cap; the ring stays until it is answered.
    Timer {
        running: root.sounding && root.ringing !== null
        interval: root.ringing ? Math.max(0, root.ringing.soundUntil - Date.now()) : 0
        onTriggered: root.sounding = false
    }

    Process {
        id: bell

        command: ["pw-play", root.sound]
        running: root.sounding && root.ringing !== null
        onExited: {
            if (root.sounding && root.ringing !== null)
                bell.running = true;
        }
    }

    // What `qs ipc call clock status` says.
    function status(): var {
        return {
            available: root.available,
            ready: root.ready,
            problem: root.problem,
            today: state.today ?? null,
            zones: (state.clocks ?? []).map(c => c.name),
            countdowns: (state.countdowns ?? []).map(c => c.name),
            things: root.things,
            ringing: root.ringing,
            next: root.keeping.next ?? null
        };
    }

    SystemClock {
        id: clock

        precision: root.counting ? SystemClock.Seconds : SystemClock.Minutes
        // The day, the week and the countdowns move on: the state is read
        // again each minute, which costs a line. A clock set forward, or a
        // wake from a suspend, may have passed what was due.
        onDateChanged: {
            const next = root.keeping.next;
            if (next !== null && next !== undefined && Date.now() >= next)
                root.tick();
            else if (date.getSeconds() === 0 || clock.precision === SystemClock.Minutes)
                root.refresh();
        }
    }

    Process {
        id: engine

        command: ["kubaos-clock", "serve"]
        running: true
        stdinEnabled: true
        stdout: SplitParser {
            onRead: line => {
                let reply;
                try {
                    reply = JSON.parse(line);
                } catch (e) {
                    console.warn(`Time: unreadable reply from kubaos-clock: ${line}`);
                    return;
                }
                restart.failures = 0;
                const done = root.waiting[reply.id];
                delete root.waiting[reply.id];
                done?.(reply);
            }
        }
        onStarted: root.refresh()
        // A crash or an update of the binary: start again, a little later,
        // and later each time it fails before answering, up to a minute.
        onExited: (code, status) => {
            root.waiting = {};
            restart.interval = Math.min(60000, 2000 * Math.pow(2, restart.failures++));
            restart.restart();
        }
    }

    Timer {
        id: restart

        property int failures: 0

        onTriggered: engine.running = true
    }

    FileView {
        path: `${root.configDir}/clock.toml`
        watchChanges: true
        printErrors: false
        onFileChanged: root.refresh()
    }

    // What the Command menu and `kubaos-clock make` or `keep` change shows at once.
    FileView {
        path: `${Quickshell.env("XDG_STATE_HOME") || `${Quickshell.env("HOME")}/.local/state`}/kubaos/time-keeping.json`
        watchChanges: true
        printErrors: false
        onFileChanged: root.refresh()
    }
}
