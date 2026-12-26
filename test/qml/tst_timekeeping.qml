import QtQuick
import QtTest
import "../../config/quickshell/modules/timekeeping/keeping.js" as Keeping

// What the time-keeping pill and sheet show of the things `kubaos-clock` keeps: which go in the
// pill and in what order, the sheet's groups, and the words of a row, the ringing block and the
// pill. The clock is passed in; nothing rings.
TestCase {
    id: suite

    name: "TimeKeeping"

    readonly property var formats: ({
            time: "H:mm",
            date: "ddd d MMM"
        })
    // Wednesday 9 December 2026, 14:32.
    readonly property real now: new Date(2026, 11, 9, 14, 32).getTime()
    readonly property real minute: 60000

    function timer(id, state, extra) {
        return Object.assign({
            key: `timer:${id}`,
            kind: "timer",
            name: "15 min timer",
            total: 15 * suite.minute,
            state: state
        }, extra ?? {});
    }

    function alarm(id, at, next, extra) {
        return Object.assign({
            key: `alarm:${id}`,
            kind: "alarm",
            name: "",
            at: at,
            days: [],
            repeat: "",
            day: "",
            on: next !== null,
            next: next,
            snoozed: null,
            missed: null
        }, extra ?? {});
    }

    function countdown(name, end, pinned) {
        return {
            key: `countdown:${name}`,
            kind: "countdown",
            name: name,
            end: end,
            date: "",
            timed: false,
            pinned: pinned
        };
    }

    function watch(running, elapsed, laps) {
        return {
            key: "stopwatch",
            kind: "stopwatch",
            running: running,
            from: running ? suite.now - elapsed : null,
            elapsed: elapsed,
            laps: laps ?? []
        };
    }

    function test_the_pill_holds_what_runs_or_is_set_for_today_in_its_order() {
        const later = suite.now + 3 * 86400000;
        const things = [countdown("Vacation", later, true), alarm(2, 16 * 60, suite.now + 88 * suite.minute), watch(true, 5000), timer(1, "running", {
                ends: suite.now + 12 * suite.minute
            }), alarm(3, 7 * 60, suite.now + 86400000), countdown("Release", later, false), timer(4, "paused", {
                left: suite.minute
            })];

        const parts = Keeping.pillParts(things, suite.now, null);

        compare(parts.map(part => part.key), ["timer:1", "stopwatch", "alarm:2", "countdown:Vacation"]);
        compare(parts.map(part => part.full), [true, false, false, false]);
    }

    function test_the_ringing_one_leads_the_pill_alone_in_its_capsule() {
        const things = [timer(1, "ended", {
                rang: suite.now
            }), watch(true, 5000)];

        const parts = Keeping.pillParts(things, suite.now, {
            key: "timer:1",
            since: suite.now - 12000
        });

        compare(parts.map(part => [part.key, part.ringing, part.full]), [["timer:1", true, true], ["stopwatch", false, false]]);
        compare(Keeping.pillWords(parts[0], suite.now, {
            since: suite.now - 12000
        }, suite.formats), "+0:12");
    }

    function test_a_snoozed_alarm_rings_under_its_snoozed_time() {
        // Set for 14:20, snoozed ten minutes: it rings at 14:30, and the pill and the ringing block
        // say 14:30, the time it rang.
        const snoozedTo = suite.now - 2 * suite.minute;
        const things = [alarm(1, 14 * 60 + 20, null, {
                name: ""
            })];
        const ringing = {
            key: "alarm:1",
            since: snoozedTo
        };

        const parts = Keeping.pillParts(things, suite.now, ringing);

        compare(Keeping.pillWords(parts[0], suite.now, ringing, suite.formats), "14:30 +2:00");
        compare(Keeping.ringHead(things[0], snoozedTo, suite.now, suite.formats), {
            title: "14:30",
            subtitle: "Rang at 14:30"
        });
    }

    function test_nothing_counts_by_the_second_without_a_timer_stopwatch_or_ring() {
        verify(!Keeping.counts([alarm(1, 16 * 60, suite.now + suite.minute)], suite.now, null));
        verify(Keeping.counts([watch(true, 0)], suite.now, null));
        verify(Keeping.counts([], suite.now, {
            key: "alarm:1",
            since: suite.now
        }));
    }

    function test_the_sheet_lists_the_stopwatch_then_today_later_and_paused() {
        const things = [alarm(3, 7 * 60, suite.now + 86400000), timer(1, "running", {
                ends: suite.now + 12 * suite.minute
            }), timer(2, "ended", {
                rang: suite.now - suite.minute
            }), alarm(4, 9 * 60, null), watch(false, 5000, [1000, 2000]), timer(5, "paused", {
                left: suite.minute
            })];

        const rows = Keeping.rows(things, suite.now);

        compare(rows.map(row => row.kind === "label" ? row.text : row.key), ["stopwatch", "laps", "Today", "timer:1", "timer:2", "Later", "alarm:3", "Paused", "alarm:4", "timer:5"]);
    }

    function test_a_rows_words() {
        compare(Keeping.subtitleOf(timer(1, "running", {
            ends: suite.now + 12 * suite.minute
        }), suite.now, suite.formats), "Rings at 14:44");
        compare(Keeping.subtitleOf(timer(1, "ended", {
            rang: suite.now,
            missed: true
        }), suite.now, suite.formats), "Missed at 14:32");
        compare(Keeping.subtitleOf(alarm(1, 7 * 60 + 30, new Date(2026, 11, 10, 7, 30).getTime(), {
            repeat: "Weekdays"
        }), suite.now, suite.formats), "Weekdays · next Thu 10 Dec");
        compare(Keeping.subtitleOf(alarm(1, 16 * 60, suite.now + 88 * suite.minute, {
            name: "Pick up"
        }), suite.now, suite.formats), "Pick up · Today");
        compare(Keeping.titleOf(alarm(1, 7 * 60 + 30, null), suite.now, suite.formats), "7:30");
        compare(Keeping.valueOf(timer(1, "running", {
            ends: suite.now + 12 * suite.minute + 8000
        }), suite.now), "12:08");
        compare(Keeping.valueOf(watch(false, 4 * suite.minute + 12360), suite.now), "4:12.36");
    }

    function test_a_countdowns_days_and_hours() {
        compare(Keeping.countdownWords(countdown("Vacation", new Date(2027, 0, 30).getTime(), false), suite.now), "52 d");
        compare(Keeping.countdownWords(countdown("Gone", suite.now - 1, false), suite.now), "0 d");
        const timed = Object.assign(countdown("Flight", suite.now + 2 * 86400000 + 2 * 3600000, false), {
            timed: true
        });
        compare(Keeping.countdownWords(timed, suite.now), "2 d 2 h");
    }

    function test_the_laps_go_newest_first_the_fastest_and_slowest_marked() {
        const lines = Keeping.lapLines([78770, 86020, 81400]);

        compare(lines.map(line => [line.label, line.mark, line.time]), [["Lap 3", "", "1:21.40"], ["Lap 2", "Slowest", "1:26.02"], ["Lap 1", "Fastest", "1:18.77"]]);
    }

    function test_a_rows_menu_and_its_rename() {
        compare(Keeping.menuEntries(countdown("Vacation", suite.now, true)).map(entry => entry.take ?? "-"), ["rename", "unpin", "-", "remove"]);
        compare(Keeping.menuEntries(timer(1, "paused")).map(entry => entry.take ?? "-"), ["rename", "-", "remove"]);
        compare(Keeping.checkName(timer(1, "paused"), " "), "A name can't be empty.");
        compare(Keeping.checkName(alarm(1, 0, null), ""), "");
    }
}
