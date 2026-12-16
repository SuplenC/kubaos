import QtQuick
import QtTest
import "../../config/quickshell/modules/lock/keymiss.js" as KeyMiss

TestCase {
    name: "KeyMiss"

    function test_a_finger_the_key_does_not_know_is_a_miss() {
        compare(KeyMiss.after(6000, 1), {
            state: "failed",
            quickFails: 0,
            miss: "finger"
        });
    }

    function test_a_key_left_plugged_in_and_untouched_never_misses() {
        for (const waited of [28400, 28500, 29500])
            compare(KeyMiss.after(waited, 1), {
                state: "timedOut",
                quickFails: 0,
                miss: ""
            });
    }

    function test_a_blocked_key_is_told_once_however_long_it_stays_plugged_in() {
        const misses = [];
        let quickFails = 0;
        for (let attempt = 0; attempt < 5; attempt++) {
            const now = KeyMiss.after(200, quickFails);
            quickFails = now.quickFails;
            misses.push(now.miss);
        }

        compare(misses, ["finger", "blocked", "", "", ""]);
    }
}
