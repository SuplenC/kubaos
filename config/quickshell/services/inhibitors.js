.pragma library

// What logind's inhibitor locks say, as `services/Inhibitors.qml` reads them.

// The locks in busctl's JSON answer to logind's `ListInhibitors` (`busctl --json=short call
// org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager ListInhibitors`):
// `{ type: "a(ssssuu)", data: [[[what, who, why, mode, uid, pid], …]] }`, each lock `{ what, who,
// why, mode, uid, pid }`, `what` the list of what it inhibits. An answer that can't be read holds
// none.
function parse(text) {
    let answer = null;
    try {
        answer = JSON.parse(text);
    } catch (e) {
        return [];
    }
    const locks = Array.isArray(answer?.data) && Array.isArray(answer.data[0]) ? answer.data[0] : [];
    return locks.filter(lock => Array.isArray(lock) && lock.length >= 6).map(lock => ({
                what: String(lock[0]).split(":").filter(each => each !== ""),
                who: String(lock[1]),
                why: String(lock[2]),
                mode: String(lock[3]),
                uid: Number(lock[4]),
                pid: Number(lock[5])
            }));
}

// The apps that won't let the machine go: the locks that block a shut down (a delay only holds it a
// moment, and idle or a key doesn't stop it), one per app, in the order logind lists them.
function blocking(locks) {
    const seen = {};
    return locks.filter(lock => {
        if (lock.mode !== "block" || !lock.what.includes("shutdown") || seen[lock.who])
            return false;
        seen[lock.who] = true;
        return true;
    });
}
