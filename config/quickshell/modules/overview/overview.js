.pragma library

// The Overview's world and its rules: the screens, the workspace groups each holds and the windows
// on each workspace, read from Hyprland as the Overview opens; how a screen's grid is laid out;
// where a carried window or workspace would land under the pointer, and what letting it go there
// asks of Hyprland; what refuses. The mockup's rules
// (`design/mockups/src/pages/shell/overview-model.ts` and `overview-parts.ts`), on Hyprland's
// workspaces: each group's places are workspace ids, which stay, and what moves is the windows on
// them, as the bar's carry moves them (`config/hypr/workspace_blocks.lua`). It knows nothing of
// QML: `Overview.qml` reads Hyprland into the plain data `deskOf` takes and draws what this works
// out, and `test/qml/tst_overview.qml` holds every rule to the mockup's cases.
//
// A workspace is known here by a key of its own, which stays with its windows while the Overview is
// open, so its miniature is one item for its whole life: carried within its group, it keeps its key
// and takes another place's id. Every length is in logical pixels; a point or a box "in the world"
// is in the desk's own, every screen at the place Hyprland's layout gives it.
//
// The measures every function takes are the design tokens, as `m` in `Overview.qml` hands them
// on: `margin` (`space.s48`), `gutter` (`space.s24`), `apart` (`space.s32`), `label`
// (`size.chip` and `space.s8`), `bar` (`size.bar`), `windowGap` (`size.gap`), `snap`, `snapLeast`,
// `carried`, `dropReach` (the `scale` tokens of those names), `dropSlot` (`size.drop_slot`),
// `slotPad` (`space.s16`), `slotInset` (`space.s48`) and `dpr`, the screen's device pixel ratio.

// The most workspaces a group holds: the bar's 1-10.
var MOST = 10;

// A place in a section held open for a workspace carried there.
var ROOM = "\u0000room";

// ── Geometry ──────────────────────────────────────────────────────────────────────────────────

// Whether `point` is in `box`: its start edges in, its end edges out, so boxes that touch never
// share a point.
function inside(point, box) {
    return point.x >= box.x && point.x < box.x + box.w && point.y >= box.y && point.y < box.y + box.h;
}

function device(value, dpr) {
    return Math.round(value * dpr) / dpr;
}

function blockOf(id) {
    return Math.floor((id - 1) / MOST);
}

// A screen's desktop, as its miniature draws it: the screen less the bar's band, which the Overview
// has slid away, so a miniature starts where its windows' room does.
function desktopOf(width, height, m) {
    return {
        w: width,
        h: height - m.bar
    };
}

// The room a screen's windows tile on its desktop: `size.gap` in from every edge.
function tilingArea(width, height, m) {
    const room = desktopOf(width, height, m);
    return {
        x: m.windowGap,
        y: m.windowGap,
        w: room.w - 2 * m.windowGap,
        h: room.h - 2 * m.windowGap
    };
}

// The half of `rect` `point` is in along the rect's longer side, the half dwindle splits it in: the
// side a window dropped there takes.
function sideOf(rect, point) {
    if (rect.w >= rect.h)
        return point.x < rect.x + rect.w / 2 ? "left" : "right";
    return point.y < rect.y + rect.h / 2 ? "top" : "bottom";
}

// `rect` split in two along its longer side as dwindle splits a window's box, `gap` between the
// halves, the first rounded: `{ first, second }`, left and right or top and bottom.
function halves(rect, gap) {
    if (rect.w >= rect.h) {
        const first = Math.round((rect.w - gap) / 2);
        return {
            first: { x: rect.x, y: rect.y, w: first, h: rect.h },
            second: { x: rect.x + first + gap, y: rect.y, w: rect.w - first - gap, h: rect.h }
        };
    }
    const first = Math.round((rect.h - gap) / 2);
    return {
        first: { x: rect.x, y: rect.y, w: rect.w, h: first },
        second: { x: rect.x, y: rect.y + first + gap, w: rect.w, h: rect.h - first - gap }
    };
}

function boundsOf(rects) {
    const left = Math.min(...rects.map(r => r.x));
    const top = Math.min(...rects.map(r => r.y));
    const right = Math.max(...rects.map(r => r.x + r.w));
    const bottom = Math.max(...rects.map(r => r.y + r.h));
    return { x: left, y: top, w: right - left, h: bottom - top };
}

// Within a pixel: Hyprland rounds a window's box to whole pixels, so two edges that meet may differ
// by one.
function near(a, b) {
    return Math.abs(a - b) <= 1;
}

// Where `keys` part in two as dwindle split them: the edge between two sides, each window wholly on
// one, `{ first, second }`; the cut along the bounds' longer side first, as dwindle splits a box;
// null where no edge parts them.
function cutOf(rects, keys) {
    const bounds = boundsOf(keys.map(key => rects[key]));
    const axes = bounds.w >= bounds.h ? [["x", "w"], ["y", "h"]] : [["y", "h"], ["x", "w"]];
    for (const [at, size] of axes) {
        const ends = keys.map(key => rects[key][at] + rects[key][size]).sort((a, b) => a - b);
        for (const end of ends) {
            const first = keys.filter(key => rects[key][at] + rects[key][size] <= end + 1);
            const second = keys.filter(key => rects[key][at] >= end - 1 && !first.includes(key));
            if (first.length > 0 && second.length > 0 && first.length + second.length === keys.length)
                return { first, second };
        }
    }
    return null;
}

// The windows that took the other half of `removed`'s box when dwindle split it, found by cutting
// the workspace's tiles in two as dwindle split them, from the outside in, until `removed` stands
// alone on its side: the windows on the other side are its sibling. None, when its box was never
// split with a neighbour (it floats, or tiles alone).
function siblingsOf(rects, removed, gap) {
    let keys = Object.keys(rects);
    if (!keys.includes(removed.key))
        keys = keys.concat([removed.key]);
    const all = Object.assign({}, rects, { [removed.key]: removed });
    while (keys.length > 1) {
        const cut = cutOf(all, keys);
        if (!cut)
            return [];
        const mine = cut.first.includes(removed.key) ? cut.first : cut.second;
        const other = mine === cut.first ? cut.second : cut.first;
        if (mine.length === 1)
            return other;
        keys = mine;
    }
    return [];
}

// `rects` (window -> box) once window `key` has left: its sibling's windows (`siblingsOf`)
// stretched over the box the two halves made, as dwindle gives a closed window's room to its
// neighbour.
function closeUp(rects, key, gap) {
    const removed = rects[key];
    const next = {};
    for (const each of Object.keys(rects)) {
        if (each !== key)
            next[each] = rects[each];
    }
    if (!removed)
        return next;
    const siblings = siblingsOf(rects, Object.assign({ key }, removed), gap);
    if (siblings.length === 0)
        return next;
    const from = boundsOf(siblings.map(each => rects[each]));
    const to = boundsOf([removed, from]);
    for (const each of siblings) {
        const r = rects[each];
        const x = to.x + (r.x - from.x) * to.w / from.w;
        const y = to.y + (r.y - from.y) * to.h / from.h;
        next[each] = {
            x: Math.round(x),
            y: Math.round(y),
            w: Math.round(to.x + (r.x + r.w - from.x) * to.w / from.w) - Math.round(x),
            h: Math.round(to.y + (r.y + r.h - from.y) * to.h / from.h) - Math.round(y)
        };
    }
    return next;
}

// ── The desk ──────────────────────────────────────────────────────────────────────────────────

// The desk as Hyprland has it, from `input`:
//   screens     [{ name, x, y, width, height, own, primary }]: logical, `own` the block of the
//               position it stands at (-1 for none yet)
//   workspaces  [{ id, screen }]: the regular workspaces, each with the connector it is on
//   windows     [{ address, space, x, y, w, h, floating, title, app, pinned?, hidden? }]: the
//               global logical box, in the order Hyprland last focused them, the latest first; a
//               pinned window and a group's hidden tab are on no workspace here, as in the stills
//               and the Lua (`whereOf`)
//   shown       { connector: id }, the workspace each screen shows
//   focused     the connector the keyboard is on
//   names       { block: name }, the names the user gave the groups
// A screen holds its own group and the groups whose workspaces it shows, as its bar draws them, in
// block order. A group's places are its workspaces less the empty one it keeps after its last,
// which its new-workspace slot stands for while another is shown. `before`, the desk as it was,
// hands its keys on: a workspace keeps the key of the one most of its windows were on, but never
// a key in `reserved` (a thing deleted from the slot, still shrinking out of sight).
function deskOf(input, m, before, reserved) {
    const screens = input.screens.map(s => ({
                name: s.name,
                x: s.x,
                y: s.y,
                width: s.width,
                height: s.height,
                own: s.own,
                primary: s.primary === true,
                dpr: s.dpr
            }));
    const listed = input.windows.filter(w => w.pinned !== true && w.hidden !== true);
    const occupied = {};
    for (const w of listed)
        occupied[w.space] = true;
    const bySpace = {};
    for (const w of listed) {
        bySpace[w.space] = bySpace[w.space] ?? [];
        bySpace[w.space].push(w);
    }
    const sets = {};
    for (const screen of screens) {
        if (screen.own >= 0)
            sets[`${screen.own}`] = { block: screen.own, on: screen.name, ids: [screen.own * MOST + 1] };
    }
    for (const space of input.workspaces) {
        const block = blockOf(space.id);
        const screen = screens.find(s => s.name === space.screen);
        const owner = screens.find(s => s.own === block);
        if (!screen && !owner)
            continue;
        const entry = sets[`${block}`] ?? { block, on: owner ? owner.name : screen.name, ids: [] };
        if (!entry.ids.includes(space.id))
            entry.ids.push(space.id);
        sets[`${block}`] = entry;
    }
    const groups = Object.keys(sets).map(key => sets[key]).sort((a, b) => a.block - b.block).map(entry => {
        const ids = entry.ids.slice().sort((a, b) => a - b);
        const last = ids[ids.length - 1];
        const shown = input.shown[entry.on];
        const room = ids.length > 1 && last !== shown && !occupied[last];
        const own = screens.find(s => s.name === entry.on)?.own === entry.block;
        return {
            block: entry.block,
            on: entry.on,
            waits: !own,
            name: input.names?.[entry.block] ?? "",
            places: room ? ids.slice(0, -1) : ids,
            keys: []
        };
    });

    const desk = {
        screens,
        groups,
        spaces: {},
        windows: {},
        shown: {},
        focused: input.focused,
        made: before?.made ?? 0
    };
    const screenOfName = name => screens.find(s => s.name === name);
    const used = {};
    for (const key of reserved ?? [])
        used[key] = true;
    // Keys go first to the workspaces whose windows name one, then to an empty one by its id, then
    // to the empty ones left in each group by order, from its empty ones before; only then a fresh
    // one. A delete that shifts an empty workspace's id, or a group's stand-in that Hyprland keeps
    // at its first id, keeps its key so.
    for (const group of groups)
        group.keys = group.places.map(id => {
            const key = keyFor(before, id, bySpace[id] ?? [], used);
            if (key !== null)
                used[key] = true;
            return key;
        });
    for (const group of groups) {
        const was = before ? groupOfBlock(before, group.block) : null;
        const spare = (was?.keys ?? []).filter(key => !used[key] && before.spaces[key]?.windows.length === 0);
        group.keys = group.keys.map((key, at) => {
            if (key !== null)
                return key;
            const handed = (bySpace[group.places[at]] ?? []).length === 0 ? spare.shift() : undefined;
            if (handed !== undefined) {
                used[handed] = true;
                return handed;
            }
            desk.made += 1;
            return `s${desk.made}`;
        });
    }
    for (const group of groups) {
        const screen = screenOfName(group.on);
        for (const [at, id] of group.places.entries()) {
            const list = (bySpace[id] ?? []).slice();
            const key = group.keys[at];
            // Tiled in the order dwindle reads them, the floating ones over them; the first listed
            // was focused last.
            const ordered = list.slice().sort((a, b) => (a.floating ? 1 : 0) - (b.floating ? 1 : 0) || a.y - b.y || a.x - b.x);
            desk.spaces[key] = {
                key,
                windows: ordered.map(w => w.address),
                focused: list.find(w => !w.floating)?.address ?? list[0]?.address ?? null
            };
            for (const w of list) {
                desk.windows[w.address] = {
                    address: w.address,
                    space: key,
                    rect: {
                        x: w.x - screen.x,
                        y: w.y - screen.y - m.bar,
                        w: w.w,
                        h: w.h
                    },
                    floating: w.floating === true,
                    title: w.title ?? "",
                    app: w.app ?? ""
                };
            }
        }
    }
    for (const screen of screens) {
        const id = input.shown[screen.name];
        const key = keyOfId(desk, id);
        if (key !== null)
            desk.shown[screen.name] = key;
    }
    return desk;
}

// The key workspace `id` with `list` on it takes: the earlier desk's key that most of its windows
// were under, else the key that had its id with no window carried off; null for none.
function keyFor(before, id, list, used) {
    if (before) {
        const counts = {};
        for (const w of list) {
            const was = before.windows[w.address]?.space;
            if (was !== undefined && !used[was])
                counts[was] = (counts[was] ?? 0) + 1;
        }
        const best = Object.keys(counts).sort((a, b) => counts[b] - counts[a])[0];
        if (best !== undefined)
            return best;
        const same = keyOfId(before, id);
        if (same !== null && !used[same] && before.spaces[same].windows.length === 0)
            return same;
    }
    return null;
}

function screenNamed(desk, name) {
    return desk.screens.find(s => s.name === name) ?? null;
}

function primaryOf(desk) {
    return desk.screens.find(s => s.primary) ?? desk.screens[0] ?? null;
}

function groupOfKey(desk, key) {
    return desk.groups.find(g => g.keys.includes(key)) ?? null;
}

function groupOfBlock(desk, block) {
    return desk.groups.find(g => g.block === block) ?? null;
}

// The groups screen `name` shows: its own first, then the ones waiting there in block order, as the
// Overview stacks them, its own in the middle and the waiting ones under it.
function groupsOn(desk, name) {
    const on = desk.groups.filter(g => g.on === name);
    return on.filter(g => !g.waits).concat(on.filter(g => g.waits));
}

function screenOfKey(desk, key) {
    const group = groupOfKey(desk, key);
    return group ? screenNamed(desk, group.on) : null;
}

// The workspace id of `key`: its place in its group.
function idOf(desk, key) {
    const group = groupOfKey(desk, key);
    return group ? group.places[group.keys.indexOf(key)] : 0;
}

function keyOfId(desk, id) {
    for (const group of desk.groups) {
        const at = group.places.indexOf(id);
        if (at >= 0)
            return group.keys[at];
    }
    return null;
}

// The id a group grows into after its last place: the one after it, else the lowest free one; 0
// when all ten are its places. As `next_place` in `config/hypr/workspace_blocks.lua`.
function nextPlace(block, places) {
    const highest = Math.max(...places, block * MOST);
    if (highest < (block + 1) * MOST)
        return highest + 1;
    for (let id = block * MOST + 1; id <= (block + 1) * MOST; id++) {
        if (!places.includes(id))
            return id;
    }
    return 0;
}

// The places a group of `count` workspaces stands on: its first `count` of `places`, grown by
// `nextPlace` as it gains more.
function placesFor(block, places, count) {
    const result = places.slice(0, count);
    while (result.length < count)
        result.push(nextPlace(block, result));
    return result.sort((a, b) => a - b);
}

function isFull(group) {
    return group.keys.length >= MOST;
}

// ── The grid ──────────────────────────────────────────────────────────────────────────────────

// Lays out a screen `width` by `height` from its sections `specs`, each `{ group, items, plus,
// waiting }`: its own group's miniatures as large as they fit, never larger than a three by three
// grid of the screen would draw them, a waiting group's at half their size, every row centred and
// the whole centred on the screen. Each place is `{ x, y, w, h, s }`, `s` its scale from the
// screen's own size, in the screen's own pixels.
function arrange(width, height, specs, m) {
    const margin = m.margin;
    const gap = m.gutter;
    const apart = m.apart;
    const label = m.label;
    const aspect = desktopOf(width, height, m).h / width;
    const roomW = width - 2 * margin;
    const roomH = height - 2 * margin;
    const counts = specs.map(spec => spec.items.length + (spec.plus ? 1 : 0));

    const plan = w => specs.map((spec, i) => {
            const tile = spec.waiting ? w / 2 : w;
            const most = Math.max(1, Math.floor((roomW + gap) / (tile + gap)));
            const rows = Math.max(1, Math.ceil(counts[i] / most));
            return {
                tile,
                rows,
                cols: Math.max(1, Math.ceil(counts[i] / rows))
            };
        });
    const tall = plans => plans.reduce((sum, each, i) => sum + (specs[i].waiting ? label : 0) + each.rows * each.tile * aspect + (each.rows - 1) * gap, 0) + (plans.length - 1) * apart;

    const cap = Math.min((roomW - 2 * gap) / 3, (roomH - 2 * gap) / 3 / aspect);
    let low = 1;
    let high = Math.max(low, cap);
    if (tall(plan(high)) > roomH) {
        for (let step = 0; step < 32; step++) {
            const middle = (low + high) / 2;
            if (tall(plan(middle)) <= roomH)
                low = middle;
            else
                high = middle;
        }
        high = low;
    }
    const plans = plan(Math.floor(high));
    let y = margin + (roomH - tall(plans)) / 2;
    const spaces = {};
    const rooms = {};
    const sections = specs.map((spec, i) => {
        const tile = plans[i].tile;
        const cols = plans[i].cols;
        const th = device(tile * aspect, m.dpr);
        const tw = device(tile, m.dpr);
        const top = y;
        let at = null;
        if (spec.waiting) {
            at = device(y, m.dpr);
            y += label;
        }
        const places = [];
        const rows = [];
        let left = Number.POSITIVE_INFINITY;
        for (let start = 0, row = 0; start < counts[i]; start += cols, row++) {
            const inRow = Math.min(cols, counts[i] - start);
            const x0 = margin + (roomW - inRow * tw - (inRow - 1) * gap) / 2;
            left = Math.min(left, x0);
            for (let k = 0; k < inRow; k++) {
                places.push({
                    x: device(x0 + k * (tw + gap), m.dpr),
                    y: device(y, m.dpr),
                    w: tw,
                    h: th,
                    s: tw / width
                });
                rows.push(row);
            }
            y += th + gap;
        }
        y += apart - gap;
        spec.items.forEach((id, k) => {
            if (id === ROOM)
                rooms[`${spec.group}`] = places[k];
            else
                spaces[id] = places[k];
        });
        return {
            group: spec.group,
            waiting: spec.waiting,
            places,
            items: spec.items,
            plus: spec.plus ? places[places.length - 1] : null,
            rows,
            label: at !== null ? { x: device(left, m.dpr), y: at } : null,
            box: { x: margin, y: top, w: roomW, h: y - apart - top }
        };
    });
    return {
        sections,
        spaces,
        rooms,
        scale: (plans[0]?.tile ?? 0) / width
    };
}

// ── Carrying ──────────────────────────────────────────────────────────────────────────────────

// A carry is `{ kind: "window" | "space", id, from, fromIndex, target }`: a window's address or a
// workspace's key, where it was lifted from (a window's workspace key, a workspace's block and
// place), and where the pointer has it now, a target:
//   { kind: "space", space, at?: { window, side } }  onto a workspace, beside a window there
//   { kind: "between", group, index }               a new workspace there (a window); that place
//                                                   (a workspace)
//   { kind: "plus", group }                         onto a group's new-workspace slot
//   { kind: "refused", group }                      over a group that has no room
//   { kind: "bin" }                                 the delete slot's reach

// The rooms a carried workspace holds open: at its own place all the while, so its group stands
// still, and at the place proposed in another group; a place proposed in its own group moves its
// one room there. Another group's new-workspace slot opens none: it takes the workspace itself.
function roomsNow(carry) {
    if (!carry || carry.kind !== "space")
        return [];
    const home = { group: carry.from, index: carry.fromIndex };
    const target = carry.target;
    if (!target || target.kind !== "between")
        return [home];
    const there = { group: target.group, index: target.index };
    return target.group === home.group ? [there] : [home, there];
}

// The sections screen `name` shows: a carried workspace taken out, a room held at each of `rooms`.
function specsOf(desk, name, carry, rooms) {
    return groupsOn(desk, name).map(group => {
        let items = group.keys.filter(key => !(carry && carry.kind === "space" && carry.id === key));
        const room = (rooms ?? []).find(each => each.group === group.block);
        if (room)
            items = [...items.slice(0, room.index), ROOM, ...items.slice(room.index)];
        return {
            group: group.block,
            items,
            plus: items.length < MOST,
            waiting: group.waits
        };
    });
}

// Every screen drawn: `{ screen, at, size, layout }`, `at` its place in the world.
function viewsOf(desk, carry, m) {
    const rooms = roomsNow(carry);
    return desk.screens.map(screen => ({
                screen,
                at: { x: screen.x, y: screen.y },
                size: { w: screen.width, h: screen.height },
                layout: arrange(screen.width, screen.height, specsOf(desk, screen.name, carry, rooms), onScreen(m, screen))
            }));
}

// The measures on `screen`, rounded to its own device pixels.
function onScreen(m, screen) {
    return screen.dpr === undefined ? m : Object.assign({}, m, { dpr: screen.dpr });
}

// What is under `point` in the world: `{ kind: "window", id, space }` (the topmost window there),
// `{ kind: "space", id }`, `{ kind: "plus", group }`, or `{ kind: "wallpaper" }`.
function hit(desk, views, point, carry, m) {
    for (const v of views) {
        const local = { x: point.x - v.at.x, y: point.y - v.at.y };
        for (const section of v.layout.sections) {
            for (let k = 0; k < section.items.length; k++) {
                const key = section.items[k];
                const slot = section.places[k];
                if (key === ROOM || !inside(local, slot))
                    continue;
                const at = { x: (local.x - slot.x) / slot.s, y: (local.y - slot.y) / slot.s };
                const tiles = tilesShown(desk, key, carry, m);
                const order = (desk.spaces[key]?.windows ?? []).slice().reverse();
                const top = order.find(address => tiles[address] && inside(at, tiles[address]));
                return top !== undefined ? { kind: "window", id: top, space: key } : { kind: "space", id: key };
            }
            if (section.plus && inside(local, section.plus))
                return { kind: "plus", group: section.group };
        }
    }
    return { kind: "wallpaper" };
}

function viewOf(views, name) {
    return views.find(v => v.screen.name === name) ?? null;
}

function viewUnder(views, point) {
    return views.find(v => inside(point, { x: v.at.x, y: v.at.y, w: v.size.w, h: v.size.h })) ?? null;
}

// A workspace's miniature or a group's new-workspace slot, in the world.
function worldBox(views, target) {
    for (const v of views) {
        for (const section of v.layout.sections) {
            if (target.kind === "space") {
                const k = section.items.indexOf(target.space);
                if (k >= 0) {
                    const slot = section.places[k];
                    return { x: v.at.x + slot.x, y: v.at.y + slot.y, w: slot.w, h: slot.h, s: slot.s };
                }
            } else if (target.kind === "plus" && section.group === target.group && section.plus) {
                const slot = section.plus;
                return { x: v.at.x + slot.x, y: v.at.y + slot.y, w: slot.w, h: slot.h, s: slot.s };
            }
        }
    }
    return null;
}

// The room held open in group `block`, in the world.
function roomBox(views, block) {
    for (const v of views) {
        const slot = v.layout.rooms[`${block}`];
        if (slot)
            return { x: v.at.x + slot.x, y: v.at.y + slot.y, w: slot.w, h: slot.h, s: slot.s };
    }
    return null;
}

// The tiled windows of workspace `key` as Hyprland has them, `{ address: rect }` on its desktop.
function tiledOf(desk, key) {
    const result = {};
    for (const address of desk.spaces[key]?.windows ?? []) {
        const w = desk.windows[address];
        if (w && !w.floating)
            result[address] = w.rect;
    }
    return result;
}

// How workspace `key` tiles now, `{ address: rect }` on its desktop: a carried tiled window out of
// the one it came from, its neighbour taking its room, and in the one it is over, in the half the
// pointer proposes, or the whole room where nothing else tiles. Floating windows stand over the
// tiles where they are; a carried floating one floats wherever it is let go.
function tilesShown(desk, key, carry, m) {
    const carried = carry && carry.kind === "window" ? carry.id : null;
    const floating = carried !== null && desk.windows[carried]?.floating === true;
    let tiles = tiledOf(desk, key);
    if (carried && !floating) {
        if (tiles[carried])
            tiles = closeUp(tiles, carried, m.windowGap);
        const target = carry.target;
        if (target && target.kind === "space" && target.space === key)
            tiles = withPlaced(tiles, carried, target.at, desk, key, m);
    }
    const result = Object.assign({}, tiles);
    for (const address of desk.spaces[key]?.windows ?? []) {
        const w = desk.windows[address];
        if (w && w.floating && address !== carried)
            result[address] = w.rect;
    }
    return result;
}

// `tiles` with `window` tiled beside `at.window`, on the `at.side` half of its box. With no `at`
// (a window sent by the keys), in the second half of the one focused there, as dwindle opens a
// window beside the focused one, else of the last; where nothing else tiles, the whole room.
function withPlaced(tiles, window, at, desk, key, m) {
    const next = Object.assign({}, tiles);
    const others = Object.keys(next).filter(address => address !== window);
    if (!at && others.length > 0) {
        const focused = desk.spaces[key]?.focused;
        const last = others.includes(focused) ? focused : others[others.length - 1];
        at = { window: last, side: next[last].w >= next[last].h ? "right" : "bottom" };
    }
    const beside = at ? next[at.window] : undefined;
    if (!beside) {
        const screen = screenOfKey(desk, key);
        next[window] = tilingArea(screen.width, screen.height, m);
        return next;
    }
    const split = halves(beside, m.windowGap);
    const first = at.side === "left" || at.side === "top";
    next[window] = first ? split.first : split.second;
    next[at.window] = first ? split.second : split.first;
    return next;
}

// Where a carried window would tile on workspace `key`, the pointer at `point` on its desktop:
// beside the window under it, or the nearest, on the side it is nearest. Nothing where no other
// window tiles there, nor for a floating window: it floats where it is let go.
function placeAt(desk, key, point, carry, m) {
    if (!carry || carry.kind !== "window" || desk.windows[carry.id]?.floating)
        return null;
    let base = tiledOf(desk, key);
    if (base[carry.id])
        base = closeUp(base, carry.id, m.windowGap);
    let best = null;
    for (const address of Object.keys(base)) {
        const rect = base[address];
        const far = Math.max(rect.x - point.x, point.x - rect.x - rect.w, 0) + Math.max(rect.y - point.y, point.y - rect.y - rect.h, 0);
        if (!best || far < best.far)
            best = { window: address, rect, far };
    }
    return best ? { window: best.window, side: sideOf(best.rect, point) } : null;
}

// Where a carried window would land with the pointer at `point`: a gutter, with a reach into the
// miniatures either side, makes a new workspace there; a miniature takes it beside one of its
// windows; a group's slot after its last; a full group refuses a new workspace. The delete slot's
// reach is the caller's to try first (`overBin`).
function windowTarget(desk, views, point, carry, m) {
    const gap = m.gutter;
    for (const v of views) {
        const local = { x: point.x - v.at.x, y: point.y - v.at.y };
        for (const section of v.layout.sections) {
            const full = isFull(groupOfBlock(desk, section.group));
            const count = section.items.length;
            for (let k = 0; k < count; k++) {
                const slot = section.places[k];
                if (!(local.y >= slot.y && local.y < slot.y + slot.h))
                    continue;
                const key = section.items[k];
                const before = local.x >= slot.x - gap && local.x < slot.x + gap / 2 && (k === 0 || section.rows[k - 1] !== section.rows[k] || local.x >= slot.x - gap / 2);
                if (before)
                    return full ? { kind: "refused", group: section.group } : { kind: "between", group: section.group, index: k };
                const lastInRow = k === count - 1 || section.rows[k + 1] !== section.rows[k];
                if (lastInRow && local.x >= slot.x + slot.w - gap / 2 && local.x < slot.x + slot.w + gap && !(section.plus && k + 1 === count))
                    return full ? { kind: "refused", group: section.group } : { kind: "between", group: section.group, index: k + 1 };
                if (inside(local, slot)) {
                    const at = placeAt(desk, key, { x: (local.x - slot.x) / slot.s, y: (local.y - slot.y) / slot.s }, carry, m);
                    return at ? { kind: "space", space: key, at } : { kind: "space", space: key };
                }
            }
            if (section.plus && inside(local, section.plus))
                return { kind: "plus", group: section.group };
        }
    }
    return null;
}

// A place's zone: a rectangle of its shape centred in it, `scale.snap` of its sides, its shorter
// side never under `least`, and never past the place.
function zoneOf(place, target, least, m) {
    const share = Math.min(1, Math.max(m.snap, least / Math.min(place.w, place.h)));
    return {
        x: place.x + place.w * (1 - share) / 2,
        y: place.y + place.h * (1 - share) / 2,
        w: place.w * share,
        h: place.h * share,
        place,
        target
    };
}

// Every zone a carried workspace snaps by. A group's places stand where the grid draws them with
// its room open, and, for a group it is not from, also where they stand at rest, before that room
// opens: a place is caught from either, so the pointer over a workspace at rest proposes its
// place and stays proposed as the room opening moves the places under it. Another group's
// new-workspace slot likewise; its own group's has no zone. A full group's places refuse.
function zonesOf(desk, carry, m) {
    const zones = [];
    const home = { group: carry.from, index: carry.fromIndex };
    for (const screen of desk.screens) {
        const least = m.snapLeast * Math.min(screen.width, screen.height);
        const here = onScreen(m, screen);
        const rest = arrange(screen.width, screen.height, specsOf(desk, screen.name, carry, [home]), here);
        const add = (slot, target) => zones.push(zoneOf({ x: screen.x + slot.x, y: screen.y + slot.y, w: slot.w, h: slot.h }, target, least, m));
        for (const group of groupsOn(desk, screen.name)) {
            const atRest = rest.sections.find(section => section.group === group.block);
            if (!atRest)
                continue;
            if (isFull(group) && !group.keys.includes(carry.id)) {
                atRest.places.forEach(slot => add(slot, { kind: "refused", group: group.block }));
                continue;
            }
            const opened = group.block === home.group ? atRest : arrange(screen.width, screen.height, specsOf(desk, screen.name, carry, [home, { group: group.block, index: 0 }]), here).sections.find(section => section.group === group.block);
            const sections = opened === atRest ? [atRest] : [opened, atRest];
            for (const section of sections) {
                section.items.forEach((_, k) => add(section.places[k], { kind: "between", group: group.block, index: k }));
                if (section.plus && group.block !== home.group)
                    add(section.plus, { kind: "plus", group: group.block });
            }
        }
    }
    return zones;
}

// What the zone `point` is in proposes, the nearest middle's where zones meet; null in none.
function caught(point, zones) {
    let best = null;
    for (const zone of zones) {
        if (!inside(point, zone))
            continue;
        const off = Math.hypot(point.x - (zone.x + zone.w / 2), point.y - (zone.y + zone.h / 2));
        if (!best || off < best.off)
            best = { target: zone.target, off };
    }
    return best ? best.target : null;
}

// Where a carried workspace would go with the pointer at `point`: the place whose zone it is in,
// wherever the workspace is held; in none, nowhere; over a full group anywhere, refused.
function spaceTarget(desk, views, point, carry, zones, m) {
    const best = caught(point, zones);
    if (best)
        return best;
    const gap = m.gutter;
    for (const v of views) {
        const local = { x: point.x - v.at.x, y: point.y - v.at.y };
        for (const section of v.layout.sections) {
            const group = groupOfBlock(desk, section.group);
            if (!isFull(group) || group.keys.includes(carry.id))
                continue;
            if (inside(local, { x: section.box.x - gap, y: section.box.y - gap, w: section.box.w + 2 * gap, h: section.box.h + 2 * gap }))
                return { kind: "refused", group: group.block };
        }
    }
    return null;
}

// ── The delete slot ───────────────────────────────────────────────────────────────────────────

// A thing's box away from any place, `{ w, h, s }`: a workspace as lifted, its miniature; a tiled
// window at `scale.carried` of its miniature's size in a lone window's shape, its screen's room; a
// floating one in its own.
function ownOf(desk, carry, scale, m) {
    if (carry.kind === "space") {
        const screen = screenOfKey(desk, carry.id);
        return { w: screen.width * scale, h: desktopOf(screen.width, screen.height, m).h * scale, s: scale };
    }
    const w = desk.windows[carry.id];
    if (w.floating)
        return { w: w.rect.w * m.carried * scale, h: w.rect.h * m.carried * scale, s: m.carried * scale };
    const screen = screenOfKey(desk, w.space);
    const room = tilingArea(screen.width, screen.height, m);
    return { w: room.w * m.carried * scale, h: room.h * m.carried * scale, s: m.carried * scale };
}

// The delete slot on screen `view`, in the world: `space.s48` in from its bottom right corner, the
// room inside its line `size.drop_slot` tall and `space.s16` from it all round, as wide as
// `shape` (a width over a height) makes it; empty, a workspace of the screen's shape.
function slotBox(view, shape, m) {
    const desk = desktopOf(view.size.w, view.size.h, m);
    const wide = shape ?? desk.w / desk.h;
    const h = 2 * m.slotPad + m.dropSlot;
    const w = 2 * m.slotPad + device(m.dropSlot * wide, m.dpr);
    return {
        x: view.at.x + view.size.w - m.slotInset - w,
        y: view.at.y + view.size.h - m.slotInset - h,
        w,
        h
    };
}

// Whether `point` is in the delete slot's reach on `view`: on that screen, within
// `scale.drop_reach` of its shorter side from the empty slot's middle.
function overBin(view, point, m) {
    if (!view || !inside(point, { x: view.at.x, y: view.at.y, w: view.size.w, h: view.size.h }))
        return false;
    const box = slotBox(view, null, m);
    const centre = { x: box.x + box.w / 2, y: box.y + box.h / 2 };
    return Math.hypot(point.x - centre.x, point.y - centre.y) <= m.dropReach * Math.min(view.size.w, view.size.h);
}

// A thing in the slot, `{ x, y, k }`: its box of `own` fitted into the room inside the slot's line,
// keeping its shape, centred; `k` how far it is shrunk.
function inSlot(slot, own, m) {
    const room = { x: slot.x + m.slotPad, y: slot.y + m.slotPad, w: slot.w - 2 * m.slotPad, h: slot.h - 2 * m.slotPad };
    const k = Math.min(room.w / own.w, room.h / own.h);
    return {
        x: room.x + (room.w - own.w * k) / 2,
        y: room.y + (room.h - own.h * k) / 2,
        k
    };
}

// Where the pointer stands to propose `target` for `carry`: the middle of the zone that proposes
// it for a workspace; for a window, the middle of the half it would take beside a window, a
// miniature's middle, a quarter of the gutter into the gap a new workspace would open, a slot's
// middle; the delete slot's middle on screen `name`. Null where nothing proposes it. What a
// keyboard's carry and a shot's pose stand the pointer at.
function pointOf(desk, views, carry, target, m, name) {
    const middle = box => ({ x: box.x + box.w / 2, y: box.y + box.h / 2 });
    if (target.kind === "bin") {
        const view = viewOf(views, name) ?? views[0];
        return middle(slotBox(view, null, onScreen(m, view.screen)));
    }
    if (carry.kind === "space") {
        const zone = zonesOf(desk, carry, m).find(each => JSON.stringify(each.target) === JSON.stringify(target));
        return zone ? middle(zone.place) : null;
    }
    if (target.kind === "space") {
        const box = worldBox(views, target);
        if (!box)
            return null;
        if (!target.at)
            return middle(box);
        let base = tiledOf(desk, target.space);
        if (base[carry.id])
            base = closeUp(base, carry.id, m.windowGap);
        const rect = base[target.at.window];
        if (!rect)
            return middle(box);
        const split = halves(rect, m.windowGap);
        const half = target.at.side === "left" || target.at.side === "top" ? split.first : split.second;
        const at = middle(half);
        return { x: box.x + at.x * box.s, y: box.y + at.y * box.s };
    }
    if (target.kind === "plus")
        return middle(worldBox(views, target) ?? { x: 0, y: 0, w: 0, h: 0 });
    for (const v of views) {
        const section = v.layout.sections.find(each => each.group === target.group);
        if (!section)
            continue;
        const count = section.items.length;
        const last = section.places[count - 1];
        const slot = target.index < count ? section.places[target.index] : last;
        const x = target.index < count ? slot.x - m.gutter / 4 : last.x + last.w + m.gutter / 4;
        return { x: v.at.x + x, y: v.at.y + slot.y + slot.h / 2 };
    }
    return null;
}

// The name a group goes by: the one the user gave it, else its number, as the bar names it.
function nameOf(group) {
    return group.name !== "" ? group.name : `Group ${group.block + 1}`;
}

// ── Letting go ────────────────────────────────────────────────────────────────────────────────

// What letting go of `carry` at its target asks of Hyprland, as the bar's and the binds' calls
// take it (`Hypr`, `config/hypr/workspaces.lua`), or null for nothing: a refusal, no target, a
// move that changes nothing (a tiled window let go where it tiles already, a floating one where it
// floats), the delete slot (which waits first). `placed` is where a floating window was let go,
// on its workspace's desktop (`Overview.placedRect`).
//   { call: "window", address, id, beside?, side?, x?, y? }  onto workspace `id`, beside a window,
//                                                    or floating at `x`, `y` in the layout
//   { call: "windowBetween", address, block, index } a new workspace at place `index` (1 the first)
//   { call: "windowAfter", address, block }          a new workspace after the group's last
//   { call: "carry", id, block, index }              the workspace to place `index` (1 the first)
//   { call: "toGroup", id, block }                   the workspace after another group's last
function callOf(desk, carry, placed, m) {
    const target = carry.target;
    if (!target || target.kind === "refused" || target.kind === "bin")
        return null;
    if (carry.kind === "window") {
        const window = desk.windows[carry.id];
        if (!window)
            return null;
        const from = window.space;
        if (target.kind === "space") {
            const call = { call: "window", address: carry.id, id: idOf(desk, target.space) };
            if (window.floating) {
                if (!placed || target.space === from && placed.x === window.rect.x && placed.y === window.rect.y)
                    return null;
                const screen = screenOfKey(desk, target.space);
                call.x = screen.x + placed.x;
                call.y = screen.y + m.bar + placed.y;
                return call;
            }
            if (target.space === from) {
                if (!target.at || target.at.window === carry.id)
                    return null;
                const shown = tilesShown(desk, target.space, carry, m)[carry.id];
                const r = window.rect;
                if (shown && near(shown.x, r.x) && near(shown.y, r.y) && near(shown.w, r.w) && near(shown.h, r.h))
                    return null;
            }
            if (target.at && target.at.window !== carry.id) {
                call.beside = target.at.window;
                call.side = target.at.side;
            }
            return call;
        }
        if (target.kind === "between")
            return { call: "windowBetween", address: carry.id, block: target.group, index: target.index + 1 };
        if (target.kind === "plus")
            return { call: "windowAfter", address: carry.id, block: target.group };
        return null;
    }
    const group = groupOfKey(desk, carry.id);
    const id = idOf(desk, carry.id);
    if (target.kind === "between") {
        if (target.group === group.block && target.index === carry.fromIndex)
            return null;
        return { call: "carry", id, block: target.group, index: target.index + 1 };
    }
    if (target.kind === "plus" && target.group !== group.block)
        return { call: "toGroup", id, block: target.group };
    return null;
}

// The desk as letting go of `carry` leaves it, until Hyprland says how it is: a window on its new
// workspace (a new one made at its place), a workspace at its new place, each group's places
// grown or shrunk to its count. A window's box on its new workspace is the one it was shown in,
// `placed`, on that workspace's desktop. Null when nothing changes.
function applied(desk, carry, placed, m) {
    const call = callOf(desk, carry, placed, m);
    if (!call)
        return null;
    const next = copyOf(desk);
    if (carry.kind === "window") {
        const target = carry.target;
        let key;
        if (target.kind === "space") {
            key = target.space;
        } else {
            const group = groupOfBlock(next, target.group);
            next.made += 1;
            key = `s${next.made}`;
            const at = target.kind === "between" ? target.index : group.keys.length;
            group.keys.splice(at, 0, key);
            group.places = placesFor(group.block, group.places, group.keys.length);
            next.spaces[key] = { key, windows: [], focused: null };
        }
        const window = next.windows[carry.id];
        const from = next.spaces[window.space];
        from.windows = from.windows.filter(each => each !== carry.id);
        if (from.focused === carry.id)
            from.focused = from.windows[0] ?? null;
        let rect = placed;
        if (!window.floating) {
            const left = closeUp(tiledOf(desk, window.space), carry.id, m.windowGap);
            for (const address of Object.keys(left))
                next.windows[address] = Object.assign({}, next.windows[address], { rect: left[address] });
            if (target.kind === "space") {
                // The halves it was shown taking, its neighbour in the other.
                const shown = tilesShown(desk, key, carry, m);
                for (const address of Object.keys(shown)) {
                    if (address !== carry.id && !desk.windows[address].floating)
                        next.windows[address] = Object.assign({}, next.windows[address], { rect: shown[address] });
                }
                rect = shown[carry.id] ?? null;
            } else {
                const screen = screenNamed(next, groupOfBlock(next, target.group).on);
                rect = tilingArea(screen.width, screen.height, m);
            }
        }
        next.windows[carry.id] = Object.assign({}, window, { space: key }, rect ? { rect } : {});
        const to = next.spaces[key];
        to.windows = [...to.windows, carry.id];
        to.focused = carry.id;
        return next;
    }
    const from = groupOfKey(next, carry.id);
    const to = carry.target.kind === "plus" ? groupOfBlock(next, carry.target.group) : groupOfBlock(next, carry.target.group);
    from.keys = from.keys.filter(key => key !== carry.id);
    const at = carry.target.kind === "plus" ? to.keys.length : Math.min(carry.target.index, to.keys.length);
    to.keys.splice(at, 0, carry.id);
    from.places = placesFor(from.block, from.places, from.keys.length);
    to.places = placesFor(to.block, to.places, to.keys.length);
    return next;
}

function copiedSpaces(spaces) {
    const result = {};
    for (const key of Object.keys(spaces))
        result[key] = Object.assign({}, spaces[key], { windows: spaces[key].windows.slice() });
    return result;
}

function copyOf(desk) {
    return {
        screens: desk.screens,
        groups: desk.groups.map(g => Object.assign({}, g, { keys: g.keys.slice(), places: g.places.slice() })),
        spaces: copiedSpaces(desk.spaces),
        windows: Object.assign({}, desk.windows),
        shown: Object.assign({}, desk.shown),
        focused: desk.focused,
        made: desk.made
    };
}

// ── The delete slot's wait ────────────────────────────────────────────────────────────────────

// `what` (`{ window }` or `{ space }`) taken out of the desk into the delete slot until its time is
// up, so taking it back out never reopens an app: `{ desk, taken }`. Hyprland still holds it all
// the while, so every other workspace keeps its id: a workspace's own id is only left out of its
// group's places. Once it is deleted the desk is read again from Hyprland, never worked out. A
// window's room goes to its neighbour, and the focus on to the last window left. A screen left showing a taken workspace
// shows its first group's first.
//   taken  { window, space, index, rect, rects, focused } or
//          { space, block, index, id, windows, screen, standIn, shown, unknown }: how it stood, to
//          put it back, `shown` the screens that showed it, `unknown` when `id` is only drawn, not
//          yet Hyprland's
function take(desk, what, m) {
    const next = copyOf(desk);
    if (what.window !== undefined) {
        const window = next.windows[what.window];
        const space = next.spaces[window.space];
        const taken = {
            window: what.window,
            space: window.space,
            index: space.windows.indexOf(what.window),
            rect: window.rect,
            rects: tiledOf(desk, window.space),
            focused: space.focused === what.window
        };
        space.windows = space.windows.filter(each => each !== what.window);
        if (!window.floating) {
            const left = closeUp(taken.rects, what.window, m.windowGap);
            for (const address of Object.keys(left))
                next.windows[address] = Object.assign({}, next.windows[address], { rect: left[address] });
        }
        if (taken.focused)
            space.focused = space.windows.filter(each => !next.windows[each]?.floating).slice(-1)[0] ?? space.windows[0] ?? null;
        return { desk: next, taken };
    }
    const group = groupOfKey(next, what.space);
    const id = idOf(desk, what.space);
    const taken = {
        space: what.space,
        block: group.block,
        index: group.keys.indexOf(what.space),
        id,
        windows: (desk.spaces[what.space]?.windows ?? []).slice(),
        screen: group.on,
        standIn: "",
        shown: Object.keys(next.shown).filter(name => next.shown[name] === what.space)
    };
    group.keys = group.keys.filter(key => key !== what.space);
    group.places = group.places.filter(place => place !== id);
    if (group.keys.length === 0) {
        // A group's only workspace stays, emptied: the slot stands for it meanwhile.
        next.made += 1;
        taken.standIn = `s${next.made}`;
        group.keys.push(taken.standIn);
        group.places = [nextPlace(group.block, [id])];
        next.spaces[taken.standIn] = { key: taken.standIn, windows: [], focused: null };
    }
    for (const name of Object.keys(next.shown)) {
        if (next.shown[name] === what.space)
            next.shown[name] = groupsOn(next, name)[0]?.keys[0] ?? next.shown[name];
    }
    return { desk: next, taken };
}

// `desk` with what `taken` took put back as it stood, and nothing else changed: a window back in
// its workspace where that workspace still is, its neighbours given their old boxes back while
// they are the ones it left; a workspace back at its place in its group, its id with it.
function restore(desk, taken) {
    const next = copyOf(desk);
    if (taken.window !== undefined) {
        const space = next.spaces[taken.space];
        const window = next.windows[taken.window];
        if (!space || !window)
            return next;
        space.windows.splice(Math.min(taken.index, space.windows.length), 0, taken.window);
        next.windows[taken.window] = Object.assign({}, window, { space: taken.space, rect: taken.rect });
        const now = Object.keys(tiledOf(next, taken.space)).sort();
        if (JSON.stringify(now) === JSON.stringify(Object.keys(taken.rects).sort())) {
            for (const address of now)
                next.windows[address] = Object.assign({}, next.windows[address], { rect: taken.rects[address] });
        }
        if (taken.focused)
            space.focused = taken.window;
        return next;
    }
    const group = groupOfBlock(next, taken.block);
    if (!group || !next.spaces[taken.space])
        return next;
    if (taken.standIn !== "" && group.keys.length === 1 && group.keys[0] === taken.standIn) {
        group.keys = [];
        group.places = [];
        delete next.spaces[taken.standIn];
    }
    group.keys.splice(Math.min(taken.index, group.keys.length), 0, taken.space);
    group.places = group.places.concat([taken.id]).sort((a, b) => a - b);
    for (const name of taken.shown ?? [])
        next.shown[name] = taken.space;
    return next;
}

// What deleting a taken thing asks of Hyprland once its time is up, or the Overview closes first,
// `where` the workspace each window is on now (`{ address: id }`), so nothing is deleted by an id
// that has since come to hold something else:
//   { call: "close", addresses }  the windows alone, the taken window, or a taken workspace's
//                                 where its workspace now holds others too
//   { call: "delete", id, screen } the workspace, as the bar's menu deletes one, its windows
//                                 closing and those after it shifting down
// Null when nothing it took is left, or when an empty workspace's id is only drawn (`unknown`).
function deleteCall(taken, where) {
    if (taken.window !== undefined)
        return where[taken.window] !== undefined ? { call: "close", addresses: [taken.window] } : null;
    const left = taken.windows.filter(address => where[address] !== undefined);
    let id = taken.id;
    if (left.length > 0) {
        const counts = {};
        for (const address of left)
            counts[where[address]] = (counts[where[address]] ?? 0) + 1;
        id = Number(Object.keys(counts).sort((a, b) => counts[b] - counts[a])[0]);
    } else if (taken.windows.length > 0 || taken.unknown === true) {
        return null;
    }
    const others = Object.keys(where).filter(address => where[address] === id && !taken.windows.includes(address));
    if (others.length > 0)
        return left.length > 0 ? { call: "close", addresses: left } : null;
    return { call: "delete", id, screen: taken.screen };
}

// The workspace each window is on, `{ address: id }`, from Hyprland's clients
// (`{ address, workspace, pinned, hidden, mapped }`): a pinned window, a group's hidden tab and an
// unmapped window are on no workspace, as the desk and the Lua's `windows_on` count them, so a
// workspace holding one is still deleted whole, its tabs with it.
function whereOf(clients) {
    const where = {};
    for (const each of clients) {
        if (each.workspace > 0 && each.pinned !== true && each.hidden !== true && each.mapped !== false)
            where[each.address] = each.workspace;
    }
    return where;
}

// Whether none of `addresses` is on a workspace in `where` any more.
function gone(addresses, where) {
    return addresses.every(address => where[address] === undefined);
}

// What `held` carried (`{ kind, id }`), as it stands on `desk`, read again from Hyprland: where it
// is from there, with no target yet; null when it is gone.
function carryOn(desk, held) {
    if (held.kind === "window") {
        const window = desk.windows[held.id];
        const group = window ? groupOfKey(desk, window.space) : null;
        return group ? Object.assign({}, held, { from: window.space, fromIndex: group.keys.indexOf(window.space), target: null }) : null;
    }
    const group = groupOfKey(desk, held.id);
    return group ? Object.assign({}, held, { from: group.block, fromIndex: group.keys.indexOf(held.id), target: null }) : null;
}

// Where `carry` let go with the pointer at `point` lands on `desk`, by the same hit test a carry
// in hand takes: null over nothing, the delete slot's reach or a group that refuses it.
function targetOn(desk, carry, point, m) {
    const views = viewsOf(desk, carry, m);
    const view = viewUnder(views, point);
    if (!view || overBin(view, point, onScreen(m, view.screen)))
        return null;
    const target = carry.kind === "window" ? windowTarget(desk, views, point, carry, m) : spaceTarget(desk, views, point, carry, zonesOf(desk, carry, m), m);
    return target && target.kind !== "refused" ? target : null;
}

// The keys of a group a place lies between for `carry`: the carried workspace's own left out, so
// a place counts where it ends up.
function othersOf(group, carry) {
    return carry.kind === "space" ? group.keys.filter(key => key !== carry.id) : group.keys;
}

// The target `carry` has lit on `desk`, named by what stays the same on another desk: a
// workspace's key, with the window beside and the half it was over and, for that half, the point
// on its desktop (`inSpace`), so a drop that lit no half (a key's, or onto an empty workspace)
// gets none; a gap's group and the keys either side of it; a "+"'s group. A key `trusted` says
// no to is left out, so it is never found again.
function litOf(desk, carry, target, inSpace, trusted) {
    const kept = key => key !== undefined && trusted(key) ? key : null;
    if (target.kind === "space")
        return { kind: "space", space: kept(target.space), at: target.at ?? null, inSpace: target.at ? inSpace : null };
    if (target.kind === "between") {
        const others = othersOf(groupOfBlock(desk, target.group), carry);
        return { kind: "between", group: target.group, before: kept(others[target.index - 1]), after: kept(others[target.index]) };
    }
    return { kind: "plus", group: target.group };
}

// The target `lit` names, found on `desk` for `carry`: null when what it names is gone from it, or
// its group has no room any more.
function litOn(desk, carry, lit, m) {
    if (lit.kind === "space") {
        const space = lit.space !== null ? desk.spaces[lit.space] : undefined;
        if (!space || !groupOfKey(desk, lit.space))
            return null;
        const at = lit.at && space.windows.includes(lit.at.window) ? lit.at : lit.inSpace ? placeAt(desk, lit.space, lit.inSpace, carry, m) : null;
        return at ? { kind: "space", space: lit.space, at } : { kind: "space", space: lit.space };
    }
    const group = groupOfBlock(desk, lit.group);
    if (!group)
        return null;
    if (lit.kind === "plus")
        return { kind: "plus", group: lit.group };
    if (isFull(group) && !group.keys.includes(carry.id))
        return null;
    const others = othersOf(group, carry);
    if (lit.before !== null && others.includes(lit.before))
        return { kind: "between", group: lit.group, index: others.indexOf(lit.before) + 1 };
    if (lit.after !== null && others.includes(lit.after))
        return { kind: "between", group: lit.group, index: others.indexOf(lit.after) };
    return null;
}

// ── The keyboard ──────────────────────────────────────────────────────────────────────────────

// The workspace nearest `from` in direction `key` ("left", "right", "up", "down"), across screens:
// ahead of it that way, the least off its line; null at the desk's edge.
function neighbour(views, from, key) {
    const box = worldBox(views, { kind: "space", space: from });
    if (!box)
        return null;
    const centre = { x: box.x + box.w / 2, y: box.y + box.h / 2 };
    const dx = key === "left" ? -1 : key === "right" ? 1 : 0;
    const dy = key === "up" ? -1 : key === "down" ? 1 : 0;
    let best = null;
    let bestScore = Number.POSITIVE_INFINITY;
    for (const v of views) {
        for (const id of Object.keys(v.layout.spaces)) {
            if (id === from)
                continue;
            const slot = v.layout.spaces[id];
            const x = v.at.x + slot.x + slot.w / 2 - centre.x;
            const y = v.at.y + slot.y + slot.h / 2 - centre.y;
            const along = x * dx + y * dy;
            if (along <= 0)
                continue;
            const score = along + 2 * (Math.abs(x * dy) + Math.abs(y * dx));
            if (score < bestScore) {
                bestScore = score;
                best = id;
            }
        }
    }
    return best;
}

// ── Opening and closing ───────────────────────────────────────────────────────────────────────

// How far workspace `key` stands from its screen's shown one, for the arrival's stagger: 0 the
// shown one (`home`), 1 and 2 one and two places away, 3 the rest and the waiting groups'.
function rankOf(desk, key) {
    const group = groupOfKey(desk, key);
    const shown = desk.shown[group.on];
    if (key === shown)
        return 0;
    if (group.waits || shown === undefined || !group.keys.includes(shown))
        return 3;
    return Math.min(3, Math.abs(group.keys.indexOf(key) - group.keys.indexOf(shown)));
}

// How far `at` lies along `length`, from 0 at its start to 1 at its end, held within them.
function shareOf(at, length) {
    return length > 0 ? Math.min(1, Math.max(0, at / length)) : 0;
}
