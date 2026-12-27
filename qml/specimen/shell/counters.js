// The counters the "Shell only" page draws, as their mockup's (`design/mockups/src/pages/shell/counters-parts.ts`):
// the shots' day, Thursday 12 November 2026 at 14:32, each counter's log made the same way on
// every machine, and its history's rows as the counters' sheet reads them.
.pragma library

// The minutes of the shots' moment: 14:32.
const NOW = 14 * 60 + 32;

// A log of `count` changes ending at `value`, a few hours apart, newest first: each `{ at, kind,
// value }`, `at` in minutes from 0:00 on the shots' day, `value` the value after it.
function logOf(count, value, cap) {
    const changes = [];
    let seed = 7;
    const next = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
    let at = NOW - 10;
    let after = value;
    for (let i = 0; i < count; i++) {
        const draw = next();
        const kind = i === 0 ? "set" : draw < 0.74 ? "+1" : draw < 0.88 ? "−1" : draw < 0.95 ? "reset" : "auto reset";
        changes.push({
            at: at,
            kind: kind,
            value: after
        });
        // The value before this change, walking back.
        if (kind === "+1")
            after = Math.max(0, after - 1);
        else if (kind === "−1")
            after += 1;
        else
            after = Math.min(cap ?? 99, Math.floor(next() * 9) + 1);
        at -= Math.floor(next() * 300) + 40;
    }
    return changes;
}

const COUNTERS = [
    {
        name: "Coffee",
        value: 3,
        rule: "every day at 9:00",
        log: logOf(64, 3)
    },
    {
        name: "Glasses of water",
        value: 7,
        cap: 8,
        log: logOf(40, 7, 8)
    },
    {
        name: "Push-ups",
        value: 120,
        rule: "every Monday at 0:00",
        log: logOf(90, 120)
    },
    {
        name: "Counter",
        value: 0,
        log: []
    }
];

// Twelve counters: more than the sheet shows at once.
const MANY = COUNTERS.concat(["Steps upstairs", "Pomodoros", "Books this year", "Bugs fixed", "Walks", "Calls home", "Stretches", "Plants watered"].map((name, index) => ({
                name: name,
                value: (index * 7) % 23,
                log: []
            })));

// The second line of a counter's row: its rule, or where it stops; "" for neither.
function ruleLine(counter) {
    if (counter.cap !== undefined)
        return `Resets at ${counter.cap}`;
    return counter.rule ? `Resets ${counter.rule}` : "";
}

// The rows' value box: as wide as the widest value or stop any of them shows, every figure a 0.
function widest(counters) {
    let most = 1;
    for (const counter of counters)
        most = Math.max(most, String(counter.value).length, String(counter.cap ?? 0).length);
    return "0".repeat(most);
}

const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const KINDS = {
    "+1": "+1",
    "−1": "−1",
    "set": "Set",
    "reset": "Reset",
    "auto reset": "Auto reset"
};

// The shots' day `offset` days on, as the rows say it: "Wed 11 Nov".
function day(offset) {
    const date = new Date(2026, 10, 12 + offset);
    return `${DAYS[date.getDay()].slice(0, 3)} ${date.getDate()} ${MONTHS[date.getMonth()].slice(0, 3)}`;
}

// `log` as the history lists it, grouped ("change", "day", "week" or "month") and sorted
// ("newest", "oldest" or "most"): each `{ title, what, value, sign }`, as the sheet's rows read.
function historyLines(log, group, sort) {
    let lines;
    if (group === "change") {
        lines = log.map(change => {
            const offset = Math.floor(change.at / 1440);
            const minutes = change.at - offset * 1440;
            const time = `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
            return {
                title: `${offset === 0 ? "Today" : day(offset)} · ${time}`,
                what: KINDS[change.kind],
                value: change.value,
                sign: "",
                at: change.at,
                amount: change.value
            };
        });
    } else {
        const keyOf = at => {
            const offset = Math.floor(at / 1440);
            const date = new Date(2026, 10, 12 + offset);
            if (group === "day")
                return offset === 0 ? "Today" : day(offset);
            if (group === "week") {
                const monday = new Date(date);
                monday.setDate(date.getDate() - ((date.getDay() + 6) % 7));
                return `Week of ${monday.getDate()} ${MONTHS[monday.getMonth()].slice(0, 3)}`;
            }
            return `${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
        };
        const groups = new Map();
        for (const change of log) {
            const key = keyOf(change.at);
            const sum = groups.get(key) ?? {
                at: change.at,
                added: 0,
                changes: 0
            };
            sum.changes += 1;
            if (change.kind === "+1")
                sum.added += 1;
            if (change.kind === "−1")
                sum.added -= 1;
            groups.set(key, sum);
        }
        lines = Array.from(groups.entries()).map(([title, sum]) => ({
                    title: title,
                    what: `${sum.changes} ${sum.changes === 1 ? "change" : "changes"}`,
                    value: Math.max(0, sum.added),
                    sign: "+",
                    at: sum.at,
                    amount: sum.added
                }));
    }
    const order = sort === "newest" ? (a, b) => b.at - a.at : sort === "oldest" ? (a, b) => a.at - b.at : (a, b) => b.amount - a.amount;
    const sorted = lines.sort(order);
    const most = Math.max(1, ...sorted.map(line => String(line.value).length));
    return sorted.map(line => Object.assign(line, {
                widest: (sorted[0]?.sign ?? "") + "0".repeat(most)
            }));
}

// A counter's menu, as the sheet's: Rename, Reset now (not at 0), Auto reset, History, then Hold
// to remove.
function menuEntries(counter) {
    return [
        {
            text: "Rename",
            icon: "draw"
        },
        {
            text: "Reset now",
            icon: "restart_alt",
            enabled: counter.value > 0
        },
        {
            text: "Auto reset",
            icon: "repeat",
            submenu: true
        },
        {
            text: "History",
            icon: "history"
        },
        {
            separator: true
        },
        {
            text: "Hold to remove",
            icon: "delete",
            held: true
        }
    ];
}

// Auto reset's choices after its type box: Never, and When it reaches with its stop, or 10, the
// counter's ticked.
function autoEntries(counter) {
    return [
        {
            text: "Never",
            checkable: true,
            checked: !counter.rule && counter.cap === undefined
        },
        {
            text: "When it reaches",
            value: String(counter.cap ?? 10),
            checkable: true,
            checked: counter.cap !== undefined
        }
    ];
}
