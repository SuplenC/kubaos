pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

// Home's weather and the other cities', as the clock card and the bar's clock read it: plain data
// in plain units, which they put into words and format in the user's locale. The shape is the
// shell's contract (`docs/CONTRACTS.md`, "The weather").
//
// `kubaos-weather serve` reads it, one process for the shell's life, and writes the whole state as
// a line whenever it changes. The shell tells it how often to read: every half hour while someone
// can see the screens, less often in the saver stops, not at all under the lock or with the screens
// off. A network coming back and a change to the clock settings, where the weather's settings and
// the cities live, are told at once. So is whose weather the clock card shows (`watching`), whose
// official warnings are read while it shows and never otherwise.
Singleton {
    id: root

    property var state: ({})

    // Home's city, as `cities` holds each, or null with none set or the weather off.
    readonly property var home: state.home ?? null
    // How fresh the last reading is: "current", "aged" (offline a while) or "lost" (offline past a
    // day, the reading too old to show).
    readonly property string reading: state.reading ?? "current"
    // When the forecast was last read, in milliseconds since the epoch; 0 before the first.
    readonly property real readAt: state.readAt ?? 0
    // Where the forecast comes from, credited beside it as its licence asks: `weather` and `air`,
    // each source's name as it writes it, and `site`, the forecast's site to link; and `warnings`,
    // MeteoAlarm's `name`, `site` and the `disclaimer` its terms ask to be published.
    readonly property var source: state.source ?? ({})
    // The other cities with a forecast.
    readonly property var cities: state.cities ?? []
    // The weather is on, and the bar's clock shows it.
    readonly property bool on: state.on ?? false
    readonly property bool bar: state.bar ?? false
    // The units to show it in: `temperature` "c" or "f", `wind` "km/h", "m/s" or "mph".
    readonly property var units: state.units ?? ({ temperature: "c", wind: "km/h" })
    // Whose weather the clock card shows, "home" or a clock's zone, whose official warnings are
    // read; empty while it shows none. Every screen's card shows the same, so it is worked out
    // here once.
    readonly property string watching: {
        if (Panels.current !== "clock" || Time.view !== "weather")
            return "";
        const city = Time.whose === "home" ? root.home : root.of(Time.whose);
        return city ? Time.whose : "";
    }

    // How often the service may read: nobody sees the weather under the lock or with the screens
    // off, and the saver stops want fewer wake-ups.
    readonly property string pace: Session.locked || Motion.screensOff ? "paused" : Power.quiet ? "quiet" : "watched"
    readonly property bool online: Net.wired || Net.active !== null

    // The city of the time zone `zone`, by its IANA name, or null where none has a forecast.
    function of(zone: string): var {
        return root.cities.find(city => city.zone === zone) ?? null;
    }

    function send(fields: var): void {
        if (engine.running)
            engine.write(JSON.stringify(fields) + "\n");
    }

    onPaceChanged: send({ op: "pace", pace: root.pace })
    onWatchingChanged: send({ op: "watch", whose: root.watching })
    onOnlineChanged: {
        if (root.online)
            send({ op: "online" });
    }

    Process {
        id: engine

        command: ["kubaos-weather", "serve"]
        running: true
        stdinEnabled: true
        stdout: SplitParser {
            onRead: line => {
                let state;
                try {
                    state = JSON.parse(line);
                } catch (e) {
                    console.warn(`Weather: unreadable line from kubaos-weather: ${line}`);
                    return;
                }
                restart.failures = 0;
                if (state.error)
                    console.warn(`Weather: kubaos-weather refused a line: ${state.error}`);
                else
                    root.state = state;
            }
        }
        onStarted: {
            root.send({ op: "pace", pace: root.pace });
            root.send({ op: "watch", whose: root.watching });
        }
        // A crash or an update of the binary: start again, a little later, and later each time it
        // fails before answering, up to a minute.
        onExited: (code, status) => {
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
        path: `${Time.configDir}/clock.toml`
        watchChanges: true
        printErrors: false
        onFileChanged: root.send({ op: "reload" })
    }
}
