import QtQuick
import QtTest
import "../../config/quickshell/services/sleepdrain.js" as Drain
import "../../config/quickshell/services/session.js" as Start

// What the machine measured of itself for the power menu: the battery's drain asleep, from the
// sleeps noted, and how long the last start took, from systemd's clock, unknown where the disk
// waits for a passphrase.
TestCase {
    name: "SleepDrain"

    // design-allow(size): an hour in milliseconds, a test's fixture.
    readonly property real hour: 3600000

    function test_a_sleep_is_read_from_its_two_readings() {
        const one = Drain.sleep({
            at: 0,
            wh: 40
        }, {
            at: 10 * hour,
            wh: 38
        });
        compare(one.hours, 10);
        compare(one.wh, 2);
    }

    function test_a_short_or_charged_sleep_is_left_out() {
        compare(Drain.sleep({
            at: 0,
            wh: 40
        }, {
            at: hour / 4,
            wh: 39.9
        }), null);
        compare(Drain.sleep({
            at: 0,
            wh: 30
        }, {
            at: 10 * hour,
            wh: 35
        }), null);
        compare(Drain.sleep(null, {
            at: 0,
            wh: 1
        }), null);
    }

    function test_only_the_last_few_are_kept() {
        let sleeps = [];
        for (let i = 0; i < 7; i++)
            sleeps = Drain.kept(sleeps, {
                hours: i + 1,
                wh: 1
            });
        compare(sleeps.length, 5);
        compare(sleeps[0].hours, 3);
    }

    function test_how_long_the_battery_lasts_asleep() {
        const sleeps = [
            {
                hours: 10,
                wh: 1
            },
            {
                hours: 30,
                wh: 3
            }
        ];
        fuzzyCompare(Drain.hoursAsleep(sleeps, 21.6), 216, 1e-6);
        compare(Drain.asleepFor(216), "about 9 days asleep");
        compare(Drain.asleepFor(30), "about 30 hours asleep");
        compare(Drain.hoursAsleep([], 40), -1, "nothing measured, nothing said");
        compare(Drain.asleepFor(-1), "");
    }

    function test_the_last_start_from_systemds_clock() {
        fuzzyCompare(Start.startSeconds('{"type":"t","data":9242217}\n{"type":"t","data":29000000}\n'), 38.242217, 1e-6);
        compare(Start.startSeconds('{"type":"t","data":9242217}\n{"type":"t","data":0}\n'), -1, "not finished");
        compare(Start.startSeconds(""), -1);
    }

    function test_a_disk_that_asks_at_start() {
        verify(Start.asksAtStart("# <target name> <source device> <key file> <options>\ncryptroot UUID=1234 none luks,discard,tries=0\n"));
        verify(!Start.asksAtStart("cryptroot UUID=1234 none luks,tpm2-device=auto\n"));
        verify(!Start.asksAtStart("data UUID=1234 /etc/keys/data.key luks\n"));
        verify(!Start.asksAtStart("# nothing\n"));
    }
}
