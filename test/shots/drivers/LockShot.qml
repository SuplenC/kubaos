import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.modules.lock

// The lock screen on a 1600×1000 screen, over the wallpaper named or the neon sign, in the night
// scheme whatever the mode, at a state or held at a moment of a move.
//
//   qml LockShot.qml -- MODE OUT [STATE [WALLPAPER]]
//
// STATE: rest (or none), awake, loading (a password being checked), error (a wrong password),
// unknown (a finger the reader doesn't know), desktop (the still locking and unlocking play on),
// or MOVE@MS, a move of `lockmoves.js` held MS milliseconds in, from the phase it starts in. After
// it, `+timer` (Pasta rang 12 s ago) or `+alarm` (the weekday alarm rang 40 s ago) rings on the
// lock, and `+late` holds the Terminal's still back, as a capture that never lands.
// WALLPAPER: a picture of the wallpaper sets, as `set/name.jpg`.
QtObject {
    id: driver

    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property bool light: driver.args[0] === "light"
    readonly property var words: (driver.args[2] ?? "rest").split("+")
    readonly property string state: driver.words[0]
    readonly property string wallpaper: driver.args[3] ?? "shinjuku/kubaos-neon-sign.jpg"
    readonly property var held: /^(\w+)@(\d+)$/.exec(driver.state)
    // The phase each move starts in.
    readonly property var starts: ({
            locking: "desktop",
            waking: "rest",
            resting: "awake",
            unlocking: "awake",
            knownAwake: "awake",
            touching: "rest",
            wrong: "awake",
            missing: "rest",
            missingAwake: "awake"
        })
    readonly property ShellScreen screen: ShellScreen {}
    property var surface: null

    property Component lock: Component {
        LockSurface {
            width: driver.screen.width
            height: driver.screen.height
            wallpaper: LockDepth {}
            auth: Auth {
                busy: driver.state === "loading"
            }

            // The window's own colour, which a grab of its content leaves out.
            Rectangle {
                z: -1
                anchors.fill: parent
                color: parent.Window.window ? parent.Window.window.color : K.Tokens.color.surface_container_lowest
            }
        }
    }

    property Capture capture: Capture {
        interval: 2000
        path: driver.args[1]
    }

    function pose(): void {
        const lock = driver.surface.template;
        lock.held = true;
        if (driver.held) {
            const move = driver.held[1];
            lock.phase = driver.starts[move] ?? "rest";
            if (move === "missing" || move === "missingAwake") {
                lock.error = "Finger not recognised";
                lock.moment = "unknown";
            }
            if (move === "unlocking" || move === "knownAwake" || move === "touching")
                lock.opening = true;
            lock.play(move);
            lock.seek(Number(driver.held[2]));
            return;
        }
        lock.phase = driver.state === "desktop" ? "desktop" : driver.state === "rest" ? "rest" : "awake";
        if (driver.state === "error") {
            lock.error = "Wrong password";
            lock.moment = "error";
        } else if (driver.state === "unknown") {
            lock.error = "Finger not recognised";
            lock.moment = "unknown";
        }
    }

    // What rings on the lock, as the clock engine says it.
    function ring(): void {
        const rings = driver.words.includes("timer") ? "timer:1" : driver.words.includes("alarm") ? "alarm:3" : "";
        if (rings === "")
            return;
        const since = Time.at - (rings === "timer:1" ? 12000 : 40000);
        Time.things = Time.things.map(thing => thing.key === rings && thing.kind === "timer" ? Object.assign({}, thing, {
                    state: "ended",
                    rang: since,
                    missed: false
                }) : thing);
        Time.ringing = {
            key: rings,
            since: since,
            soundUntil: since + 180000
        };
    }

    Component.onCompleted: {
        if (driver.words.includes("late"))
            Stills.late = ["0x7e2a1"];
        driver.ring();
        // The lock is drawn locked: in the wallpaper's night scheme, whatever the mode.
        K.Tokens.mode = driver.light ? "light" : "dark";
        Wallpapers.current = `@WALLPAPERS@/${driver.wallpaper}`;
        driver.surface = driver.lock.createObject(null);
        driver.pose();
        driver.capture.window = driver.surface;
        driver.capture.start();
    }
}
