import QtQuick
import QtTest
import "../../config/quickshell/modules/powermenu/room.js" as Room

// The power menu's desktop as data: what each look leaves the room at, how the room goes dark and
// the sign goes out, and how a move stands at a moment of it, handed over from one cut short.
TestCase {
    name: "PowerRoom"

    // Durations by name, in milliseconds, as the tokens would give them.
    readonly property var durations: ({
            instant: 0,
            micro: 50,
            short: 100,
            medium: 200,
            long: 400,
            slow: 600,
            scene: 1000,
            hold: 800
        })
    readonly property var opacities: ({
            behind: 0.9,
            scrim: 0.6,
            power_dusk: 0.675,
            power_held: 0.8,
            power_cycle: 0.45,
            power_cycle_glass: 0.15,
            power_restart_held: 0.65
        })
    readonly property var strike: [0.2, 0, 0.6, 0.3, 1]

    function ms(name) {
        return durations[name];
    }

    function value(v) {
        return typeof v === "string" ? opacities[v] : v;
    }

    function linear(c, share) {
        return share;
    }

    // Every number as the tracks leave it once they have all played.
    function end(tracks) {
        const timed = Room.timed(tracks, ms);
        return Object.assign(Room.rest(3), Room.at(timed, Room.length(timed), value, linear, strike));
    }

    function test_rest() {
        const numbers = Room.rest(2);
        compare(numbers.w1, 1);
        compare(numbers.drop1, 0);
        compare(numbers.dark, 0);
        compare(numbers.splash, 0);
        verify(!("w2" in numbers));
    }

    function test_look_data() {
        return [
            {
                tag: "Lock",
                index: 0,
                dark: 0,
                bar: 1,
                barred: 0,
                clock: 1,
                windows: [0, 0, 0]
            },
            {
                tag: "Suspend",
                index: 1,
                dark: 0.6,
                bar: 1,
                barred: 1,
                clock: 0,
                windows: [1, 1, 1]
            },
            {
                tag: "Log out",
                index: 2,
                dark: 0,
                bar: 1,
                barred: 1,
                clock: 0,
                windows: [0, 0, 0]
            },
            {
                tag: "Restart",
                index: 3,
                dark: 0,
                bar: 1,
                barred: 1,
                clock: 0,
                windows: [1, 1, 1]
            },
            {
                tag: "Shut down",
                index: 4,
                dark: 0.675,
                bar: 0,
                barred: 0,
                clock: 0,
                windows: [0, 0, 0]
            }
        ];
    }

    function test_look(data) {
        const numbers = end(Room.looking(data.index, -1, 3, [], false));
        compare(numbers.dark, data.dark);
        compare(numbers.bar, data.bar);
        compare(numbers.barred, data.barred);
        compare(numbers.clock, data.clock);
        compare([numbers.w0, numbers.w1, numbers.w2], data.windows);
    }

    // Log out's windows leave one after another, falling as they go; one that won't quit stays,
    // its warning lit.
    function test_logout_stays() {
        const tracks = Room.timed(Room.previewing(2, 3, [false, true, false], false), ms);
        const numbers = end(Room.previewing(2, 3, [false, true, false], false));
        compare([numbers.w0, numbers.w1, numbers.w2], [0, 1, 0]);
        compare([numbers.drop0, numbers.drop1, numbers.drop2], [1, 0, 1]);
        compare([numbers.refuse0, numbers.refuse1, numbers.refuse2], [0, 1, 0]);
        compare(tracks.find(each => each.p === "w2").start, 2 * durations.micro);
    }

    // Leaving Lock's look, the clock goes home into the bar first.
    function test_unpreview() {
        const numbers = end(Room.looking(1, 0, 0, [], false));
        compare(numbers.dock, 1);
        compare(numbers.clock, 0);
        compare(numbers.barTime, 1);
        compare(Room.looking(1, 2, 0, [], false).length, Room.previewing(1, 0, [], false).length);
    }

    function test_reduced_has_no_drop() {
        verify(!Room.previewing(2, 2, [], true).some(each => each.p.startsWith("drop") || each.p === "barred"));
    }

    function test_cycle() {
        const tracks = Room.timed(Room.cycling(), ms);
        compare(Room.at(tracks, 200, value, linear, strike).dark, 0.45);
        compare(Room.at(tracks, Room.length(tracks), value, linear, strike).dark, 0);
        compare(Room.at(tracks, Room.length(tracks), value, linear, strike).bar, 1);
        compare(Room.cycleEvery(ms), 2400);
    }

    function test_holding() {
        compare(Room.holding(0), []);
        compare(end(Room.holding(4)).dark, 0.8);
        compare(end(Room.holding(3)).dark, 0.65);
        compare(end(Room.lettingGo(4)).dark, 0.675);
    }

    // The sign goes out OS first and ク last, a `short` apart after the lit sign's `slow`, then the
    // glass; the screen stays black.
    function test_going_down() {
        const tracks = Room.timed(Room.goingDown(3, false, true), ms);
        const starts = ["os", "kuba", "dakuten", "ba", "ku"].map(group => tracks.find(each => each.p === group).start);
        compare(starts, [1100, 1200, 1300, 1400, 1500]);
        compare(tracks.find(each => each.p === "glass").start, 1700);
        const numbers = Room.at(tracks, Room.length(tracks), value, linear, strike);
        compare(numbers.splash, 1);
        compare(numbers.black, 1);
        compare(numbers.glass, 0);
        compare(numbers.ku, 0);
        compare(numbers.sheet, 0);
    }

    // Each group switching off holds the strike's steps backwards.
    function test_strike_reversed() {
        compare(Room.progress("neon.strike.reversed", 0, strike, linear), 0);
        compare(Room.progress("neon.strike.reversed", 0.5, strike, linear), 0.4);
        compare(Room.progress("neon.strike.reversed", 1, strike, linear), 1);
        compare(Room.progress("neon.strike", 0.1, strike, linear), 0.2);
    }

    function test_going_down_reduced() {
        const tracks = Room.timed(Room.goingDown(0, true, false), ms);
        verify(!tracks.some(each => each.p === "os"));
        const numbers = Room.at(tracks, Room.length(tracks), value, linear, strike);
        compare(numbers.sign, 0);
        compare(numbers.black, 1);
    }

    function test_logging_out_and_suspend() {
        const out = end(Room.loggingOut(3, false));
        compare([out.w0, out.sheet, out.bar, out.splash, out.black, out.sign], [0, 0, 0, 1, 1, 0]);
        const asleep = end(Room.suspending(false));
        compare([asleep.sheet, asleep.dark, asleep.splash, asleep.sign], [0, 1, 1, 0]);
    }

    function test_blocking() {
        const tracks = Room.timed(Room.blocking(false), ms);
        compare(Room.at(tracks, 0, value, linear, strike).rise, 1);
        compare(Room.at(tracks, 400, value, linear, strike).rise, 0);
        compare(Room.at(tracks, 400, value, linear, strike).blocker, 1);
    }

    function test_lock_look() {
        const look = Room.lockLook(value);
        compare(look.wake, 1);
        compare(look.dim, 1);
        compare(look.clock, 1);
        compare(look.dock, 0);
        compare(look.barred, 0);
        compare(look.size, 0.9);
        compare(look.push, 1);
        compare(look.windows, 0, "the windows the look faded stay gone on the lock");
    }

    // Before a track starts its number holds its start; the last started one holds the number.
    function test_at_cues() {
        const tracks = Room.timed([
            {
                p: "dark",
                from: 0,
                to: 1,
                d: "short",
                c: "linear",
                cue: ["short"]
            },
            {
                p: "dark",
                from: 1,
                to: 0.5,
                d: "short",
                c: "linear",
                cue: ["medium"]
            }
        ], ms);
        compare(Room.at(tracks, 50, value, linear, strike).dark, 0);
        compare(Room.at(tracks, 150, value, linear, strike).dark, 0.5);
        compare(Room.at(tracks, 250, value, linear, strike).dark, 0.75);
    }

    // A move cut short: the new one starts its numbers where they stand, and the old one's other
    // numbers go on, on its time.
    function test_hand_over() {
        const playing = Room.timed([
            {
                p: "dark",
                from: 0,
                to: 1,
                d: "long",
                c: "linear",
                cue: []
            },
            {
                p: "bar",
                from: 1,
                to: 0,
                d: "long",
                c: "linear",
                cue: []
            }
        ], ms);
        const next = Room.timed([
            {
                p: "dark",
                from: 0,
                to: 0.2,
                d: "short",
                c: "linear",
                cue: []
            }
        ], ms);
        const handed = Room.handOver(next, {
            dark: 0.5,
            bar: 0.5
        }, playing, 200);
        compare(handed.length, 2);
        compare(handed[0].from, 0.5);
        compare(handed[1].p, "bar");
        compare(handed[1].start, -200);
        compare(handed[1].end, 200);
        compare(Room.at(handed, 100, value, linear, strike).bar, 0.25);
    }
}
