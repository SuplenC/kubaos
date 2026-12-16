.pragma library

// What a security key's failed attempt means, told by how long after its cue it failed: pam_u2f
// gives the same failure for a wrong finger, a locked sensor and nobody touching the key.

// A blocked sensor fails at once, sooner than a finger is read.
const QUICK_MS = 1500;
// The key gives up waiting for a finger about 28.5 s after its cue.
const TIMED_OUT_MS = 27000;
// One quick failure can be a finger already on the sensor.
const QUICK_FAILS_BLOCKED = 2;

// The key's state after an attempt that failed `waited` milliseconds after its cue, with
// `quickFails` quick failures in a row before it: `state`, the quick failures in a row now, and
// `miss`, which of `Auth`'s misses to show, or empty. A blocked key is told once, as it turns out
// blocked: it goes on failing for as long as it is plugged in, and each miss wakes the lock.
function after(waited, quickFails) {
    if (waited >= TIMED_OUT_MS)
        return {
            state: "timedOut",
            quickFails: 0,
            miss: ""
        };
    const quick = waited < QUICK_MS ? quickFails + 1 : 0;
    if (quick < QUICK_FAILS_BLOCKED)
        return {
            state: "failed",
            quickFails: quick,
            miss: "finger"
        };
    return {
        state: "blocked",
        quickFails: quick,
        miss: quick === QUICK_FAILS_BLOCKED ? "blocked" : ""
    };
}
