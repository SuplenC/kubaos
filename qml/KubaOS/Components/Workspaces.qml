pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// A screen's workspaces on the bar's glass: a row of cells `size.ws_cell` wide whatever their mark,
// so a switch moves nothing, each holding its workspace's mark, the shown one's lit. Only the shell
// draws a bar, so `kubaos-ui` has none. It knows nothing of the compositor: its owner gives it the
// `groups` and acts on chosen(id) and stepped(steps).
//
// The marks (`marks`) are "numbers" (digits, or `kanji`; `onlyCurrent` shows just the shown one's
// at rest), "dots", "dashes" or "dotdash", a dot the shown one stretches into a dash. A number is
// one weight lit or not, with windows or empty, so nothing moves as it changes.
//
// Groups are parted by the bar's hairline, and a borrowed one has a stronger hairline before and
// after it. A group with room ends in its `+`. The `+`s and a borrowed group's name are there only
// while the pointer is on the workspaces: their room opens over `long` and they fade.
//
// Switching, the leaving mark turns off over `short` and the arriving one turns on
// `duration.swap_lag` later, a dash also widening over `medium`. An urgent workspace's mark is lit in
// `error`. A workspace, a group or a name that comes or goes grows in or shrinks out in place, and
// what follows glides, so the title beside them never jumps: each is one entry of a ListModel kept
// in step with the groups, so its item lives on rather than being made again.
//
// A workspace, empty or not, can be carried to another place; a `+` cannot. Pressed and moved
// `space.s8`, it lifts onto a disc raised to step 1, its number on it whatever the marks, that eases
// onto the pointer over `short`, its place left as a hole a cell wide. The numbers are the places and
// stay; the windows move: while it is carried the row is drawn as it stood, the workspace taken out
// and its one hole put where it would land, so one group gives up a place as another takes one and
// the row keeps its width. Each place is caught by the magnet on where its hole would stand
// (`scale.snap` of it): in one, the hole moves there, the cells between slide over and the disc
// snaps onto it, each over `medium` on `standard_decel`, the disc's number rolling to the one it
// would get; between magnets the hole stays and the disc follows the hand; off the part the hole
// goes home. A group taking it from another is outlined in `primary`; over a group's `+` the hole is
// its last place; over a group holding ten, the disc dims to `opacity.locked` and the hole is home.
// Let go, the disc flies into the hole over `medium` on `emphasized_decel` and `carried` says where;
// Esc, a pointer taken away or a drop where nothing takes it flies it home and says nothing.
//
// A right click asks its owner for a menu (`menuAsked`), on a workspace or on a group's name or
// `+`; the workspace whose menu is open (`marked`) takes a circle of `primary` at `opacity.tint`
// behind its mark, fading over `short`. A borrowed group's name is typed over in place while
// `renaming` is its block, all of it selected as a field's text is: Enter keeps a name that isn't
// blank (`renamed`), Esc or the keyboard leaving puts the old one back; either ends it
// (`renameEnded`).
Item {
    id: root

    // `[{ block, borrowed, name, spaces: [{ id, number, occupied, urgent }], plus }]`, in the bar's
    // order: `number` 1 to 10, and `plus` the id its `+` opens, 0 for a group with no room.
    property var groups: []
    // The shown workspace's id.
    property int active: 0
    property string marks: "dotdash"
    property bool kanji: false
    property bool onlyCurrent: false
    // Whether a borrowed group's name may show: a narrow bar sheds it.
    property bool named: true
    // A state shown whatever the pointer does, `hovered` or `pressed`, the pointer on workspace
    // `pointed`: the specimen's view of them.
    property string preview: ""
    property int pointed: 0
    // Its name, in a hint under it while the pointer is on it, or above it whatever the room.
    property string tooltip: ""
    property bool hintAbove: false
    // The workspace whose menu is open, 0 for none; and whether any of its menus is, which opens the
    // extras as the pointer does.
    property int marked: 0
    property bool menuOpen: false
    // The block of the borrowed group whose name is typed over, -1 for none.
    property int renaming: -1
    // A carry held still, the specimen's view of one: `{ id, to: { block, index }, loose, over }`,
    // workspace `id` lifted, its hole at `to` (home without), the disc on it or `loose` beside it, or
    // held over the full group of block `over`, which refuses it.
    property var carryStill: null

    // The carried workspace's id, 0 while none is carried; the groups as they stood at the lift; its
    // home and where its hole stands now, as a group's block and a place in it, 0 the first,
    // counted with it in its new place.
    property int carriedId: 0
    property var lifted: []
    property var home: ({
            block: -1,
            index: 0
        })
    property var landing: ({
            block: -1,
            index: 0
        })
    // The disc is on the hole rather than at the hand; held where it is refused; flying to the hole.
    property bool snapped: false
    property bool refused: false
    property bool flying: false
    // The row as the drop left it, shown from the landing until the groups catch up with it, and the
    // shown workspace's place in it: the windows have moved, the numbers stood still.
    property var landed: null
    property int landedActive: 0
    // The places of a carry, worked out once at the lift: `{ landing, x, y, w, h }`, or `landing`
    // "refused" for a group holding ten.
    property var zones: []
    // The key of the entry whose press carries the workspace: kept, shrunk to nothing, while the
    // hole is in another group, as the press goes on in it.
    property string grabbed: ""
    // A name kept, shown until the groups carry it: `{ block, name }`, or null.
    property var keptName: null

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property int cell: K.Tokens.size.ws_cell
    readonly property bool numbered: root.marks === "numbers"
    readonly property QtObject numeral: root.kanji ? K.Tokens.type.accent : K.Tokens.type.workspace_digit
    readonly property var numerals: ["一", "二", "三", "四", "五", "六", "七", "八", "九", "十"]
    // The most workspaces a group holds: a block's ten.
    readonly property int most: 10
    // The name as typed, while a group's name is typed over.
    property string typed: ""
    readonly property bool carrying: root.carriedId > 0
    readonly property bool hovered: over.hovered || root.preview !== "" || root.carrying || root.menuOpen || root.renaming >= 0
    // How far the extras' room has opened, and how far they have faded in, 0 to 1.
    property real extras: root.hovered ? 1 : 0
    property real extrasShown: root.hovered ? 1 : 0
    // How long a change of shape takes, and on what curve: quicker while a workspace is carried.
    readonly property int glide: root.carrying ? K.Tokens.duration.medium : K.Tokens.duration.long
    readonly property var glideCurve: root.carrying ? K.Tokens.easing.standard_decel : K.Tokens.easing.emphasized_decel
    // The groups drawn: as carried, as landed, or as they are.
    readonly property var bands: root.carrying ? root.carriedBands(root.lifted, root.carriedId, root.landing) : root.landed ?? root.groups
    // The workspace whose mark is lit: the shown one, or where its windows landed.
    readonly property int shownId: root.landed ? root.landedActive : root.active
    // The widest a group's name draws before it elides: a short word.
    readonly property real nameMost: K.Tokens.space.s48 * 2
    // How far inside its cell the first workspace's mark starts: the bar spaces its start from the
    // ink, not the cell's edge.
    readonly property real ink: root.numbered ? root.numberRoom(1) : (root.cell - (root.marks === "dashes" ? K.Tokens.size.ws_dash : K.Tokens.size.ws_dot)) / 2
    // Whether the row ends in a borrowed group's own hairline, so the bar draws none after it.
    readonly property bool ruled: root.groups.length > 0 && root.groups[root.groups.length - 1].borrowed === true
    // How wide the row is at rest once every change has settled: what the bar fits it by.
    readonly property real restWidth: root.entries.reduce((sum, entry) => sum + (root.extra(entry.kind, entry.workspace) ? 0 : K.Look.snap(root.widthOf(entry.kind, entry.label, entry.number), root.dpr)), 0)
    readonly property var probe: ({
            role: "component",
            name: "Workspaces",
            variant: root.numbered && root.kanji ? "kanji" : "",
            fixed: {
                width: false,
                height: true
            }
        })

    // What the row draws, in order: `{ key, kind, block, workspace, number, strong, label, occupied,
    // urgent, taking, head, tail }`, `kind` "cell", "hole" (the carried workspace's place), "plus",
    // "gap" (a hairline, `strong` beside a borrowed group), "end" (the one after a borrowed group
    // that ends the row) or "label" (a borrowed group's name). `taking` marks the group taking the
    // carried workspace from another, `head` and `tail` its outline's ends.
    readonly property var entries: root.entriesOf(root.bands, root.carrying && root.landing.block !== root.home.block ? root.landing.block : -1, root.named)
    // `entries` as text, one line per entry, which `shapes` follows: `entries` is a new array on
    // every evaluation, and the text signals only when what the row draws changes.
    readonly property var roles: ["kind", "block", "workspace", "number", "strong", "label", "occupied", "urgent", "taking", "head", "tail"]
    readonly property string entriesText: root.entries.map(entry => [entry.key, ...root.roles.map(role => entry[role])].join("\t")).join("\n")
    // The keys of the entries that have shrunk out, removed together at the end of the turn.
    property var gone: []
    property bool ready: false

    signal chosen(int id)
    // The wheel: 1 to the next workspace, -1 to the previous, per notch.
    signal stepped(int steps)
    // Workspace `id` let go on place `index` (1 the first) of the group of `block`.
    signal carried(int id, int block, int index)
    // A right click: on workspace `workspace` of the group of `block`, or on the group's name or `+`
    // with `workspace` 0. `under` is the entry it is for, the menu's anchor.
    signal menuAsked(int workspace, int block, Item under)
    signal renamed(int block, string name)
    signal renameEnded

    // What `bands` draw, in order, group `taking` outlined (-1 for none), a borrowed group's name
    // only when `named`; see `entries`.
    function entriesOf(bands: var, taking: int, named: bool): var {
        const result = [];
        const entry = (key, kind, more) => result.push(Object.assign({
                key,
                kind,
                block: -1,
                workspace: 0,
                number: 0,
                strong: false,
                label: "",
                occupied: false,
                urgent: false,
                taking: false,
                head: false,
                tail: false
            }, more));
        bands.forEach((group, index) => {
            const borrowed = group.borrowed === true;
            const first = group.spaces[0];
            const takes = group.block === taking;
            const block = group.block;
            const name = borrowed && named ? root.nameOf(group) : "";
            if (index > 0)
                entry(`gap${block}`, "gap", {
                    block,
                    strong: borrowed || bands[index - 1].borrowed === true
                });
            if (name !== "" && first)
                entry(`label${block}`, "label", {
                    block,
                    workspace: first.id,
                    number: first.number,
                    label: name,
                    taking: takes,
                    head: true
                });
            group.spaces.forEach((space, at) => {
                const hole = space.id === root.carriedId;
                // In its own group the hole keeps its cell's key, so the entry the press lifted it
                // from lives on, and with it the press.
                entry(hole && block !== root.home.block ? `hole@${block}` : `${space.id}`, hole ? "hole" : "cell", {
                    block,
                    workspace: space.id,
                    number: space.number,
                    occupied: space.occupied === true,
                    urgent: space.urgent === true,
                    taking: takes,
                    head: at === 0 && name === "",
                    tail: at === group.spaces.length - 1 && !(group.plus > 0)
                });
            });
            if (group.plus > 0)
                entry(`plus${block}`, "plus", {
                    block,
                    workspace: group.plus,
                    taking: takes,
                    head: group.spaces.length === 0 && name === "",
                    tail: true
                });
            if (borrowed && index === bands.length - 1)
                entry(`end${block}`, "end", {
                    block,
                    strong: true
                });
        });
        return result;
    }

    // A group's name as drawn: as typed while it is typed over, and a name just kept until the groups
    // carry it.
    function nameOf(group: var): string {
        if (root.renaming === group.block)
            return root.typed;
        if (root.keptName && root.keptName.block === group.block)
            return root.keptName.name;
        return group.name ?? "";
    }

    // The numbers of a group's places, in order: as at the lift, one fewer from the end when it
    // gives a place up, and one more after its last when it takes one.
    function placesOf(group: var, count: int): var {
        const places = group.spaces.map(space => space.number).sort((a, b) => a - b);
        while (places.length > count)
            places.pop();
        while (places.length < count) {
            const last = places.length > 0 ? places[places.length - 1] : 0;
            let next = last < root.most ? last + 1 : 1;
            while (places.includes(next))
                next++;
            places.push(next);
            places.sort((a, b) => a - b);
        }
        return places;
    }

    // Every workspace of `groups`, in order. QML's script has no `flatMap`.
    function spacesOf(groups: var): var {
        return groups.reduce((all, group) => all.concat(Array.from(group.spaces)), []);
    }

    // The groups `from` with workspace `id` taken out and put at `to`, the ones after it in its group
    // shifting down and those after its place in the other up; each workspace keeps its id, the
    // windows', and takes its place's number.
    function carriedBands(from: var, id: int, to: var): var {
        const moving = root.spacesOf(from).find(space => space.id === id);
        if (!moving)
            return from;
        return from.map(group => {
            const list = group.spaces.filter(space => space.id !== id);
            if (group.block === to.block)
                list.splice(Math.min(to.index, list.length), 0, moving);
            if (list.length === group.spaces.length && group.block !== to.block)
                return group;
            const places = root.placesOf(group, list.length);
            return Object.assign({}, group, {
                spaces: list.map((space, at) => Object.assign({}, space, {
                            number: places[at]
                        }))
            });
        });
    }

    // The groups as the carry leaves them: each workspace at its place's id.
    function placedBands(from: var, id: int, to: var): var {
        return root.carriedBands(from, id, to).map(group => Object.assign({}, group, {
                spaces: group.spaces.map(space => Object.assign({}, space, {
                            id: group.block * root.most + space.number
                        }))
            }));
    }

    // The id workspace `id`'s windows stand at once carried to `to`.
    function placeOf(from: var, id: int, to: var): int {
        const carried = root.carriedBands(from, id, to);
        for (const group of carried) {
            const space = group.spaces.find(each => each.id === id);
            if (space)
                return group.block * root.most + space.number;
        }
        return id;
    }

    // Where `entries` stand once laid out, in the row's pixels: `{ entry, x, w }` each.
    function layoutOf(entries: var): var {
        let x = 0;
        return entries.map(entry => {
            const w = root.widthOf(entry.kind, entry.label, entry.number);
            const placed = {
                entry,
                x,
                w
            };
            x += w;
            return placed;
        });
    }

    // The zone of `box`, `scale.snap` of its sides centred in it, proposing `landing`.
    function zoneOf(box: var, landing: var): var {
        const share = Math.min(1, K.Tokens.scale.snap);
        const aside = (box.w - box.w * share) / 2;
        return {
            landing,
            x: box.x + aside,
            y: (root.cell - root.cell * share) / 2,
            w: box.w * share,
            h: root.cell * share
        };
    }

    // Every place the carried workspace can land in, hit-tested where its hole would stand there: the
    // row laid out with the hole at that place, so the hole opens exactly where the pointer found it.
    // A group's `+` is its last place too. A group holding ten offers none to a workspace from another:
    // anywhere over it, the workspace is refused.
    function zonesOf(from: var, id: int, home: var): var {
        const result = [];
        const rest = root.layoutOf(root.entriesOf(root.carriedBands(from, id, home), -1, root.named));
        for (const group of from) {
            const room = group.spaces.filter(space => space.id !== id).length;
            if (group.block !== home.block && room >= root.most) {
                const span = rest.filter(placed => placed.entry.block === group.block && placed.entry.kind !== "gap" && placed.entry.kind !== "end");
                if (span.length > 0) {
                    const last = span[span.length - 1];
                    result.push({
                        landing: "refused",
                        x: span[0].x,
                        y: 0,
                        w: last.x + last.w - span[0].x,
                        h: root.cell
                    });
                }
                continue;
            }
            for (let index = 0; index <= room; index++) {
                const landing = {
                    block: group.block,
                    index
                };
                const laid = root.layoutOf(root.entriesOf(root.carriedBands(from, id, landing), -1, root.named));
                const hole = laid.find(placed => placed.entry.kind === "hole");
                result.push(root.zoneOf(hole, landing));
                const plus = index === room ? laid.find(placed => placed.entry.kind === "plus" && placed.entry.block === group.block) : null;
                if (plus)
                    result.push(root.zoneOf(plus, landing));
            }
        }
        return result;
    }

    // What the zone `point` is in proposes, the nearest middle's where zones meet; null in none.
    function caught(point: point): var {
        let best = null;
        for (const zone of root.zones) {
            if (point.x < zone.x || point.x >= zone.x + zone.w || point.y < zone.y || point.y >= zone.y + zone.h)
                continue;
            const off = Math.hypot(point.x - zone.x - zone.w / 2, point.y - zone.y - zone.h / 2);
            if (!best || off < best.off)
                best = {
                    landing: zone.landing,
                    off
                };
        }
        return best ? best.landing : null;
    }

    function same(a: var, b: var): bool {
        return a.block === b.block && a.index === b.index;
    }

    // The middle of the carried workspace's hole once laid out, in this item's pixels.
    function holeCentre(): point {
        const hole = root.layoutOf(root.entries).find(placed => placed.entry.kind === "hole");
        return hole ? Qt.point(row.x + hole.x + hole.w / 2, row.y + root.cell / 2) : Qt.point(0, 0);
    }

    // Lifts workspace `id` onto its disc, its place left as its hole, nothing else moving. Under
    // `pointer`, the disc comes up over `short` on `standard`, onto the hole if the pointer is in its
    // magnet, else to the hand. A still is drawn with its hole at `to`.
    function lift(id: int, pointer: var, to: var): void {
        const from = root.groups;
        const group = from.find(each => each.spaces.some(space => space.id === id));
        if (!group)
            return;
        root.lifted = from;
        root.home = {
            block: group.block,
            index: group.spaces.findIndex(space => space.id === id)
        };
        root.landing = to ?? root.home;
        root.landed = null;
        root.flying = false;
        root.refused = false;
        root.carriedId = id;
        disc.number = root.spacesOf(root.carriedBands(from, id, root.landing)).find(space => space.id === id).number;
        root.zones = root.zonesOf(from, id, root.home);
        disc.put(root.holeCentre());
        if (!pointer)
            return;
        root.forceActiveFocus();
        const aimed = root.caught(pointer);
        root.snapped = aimed !== null && aimed !== "refused" && root.same(aimed, root.home);
        disc.glideTo(root.snapped ? root.holeCentre() : pointer, K.Tokens.duration.short, K.Tokens.easing.standard);
    }

    // The hole moved to `to`: the cells between slide over, a place given up by one group as another
    // takes it, and the disc's number rolls to the one it would get there.
    function propose(to: var): void {
        root.landing = to;
        disc.number = root.spacesOf(root.carriedBands(root.lifted, root.carriedId, to)).find(space => space.id === root.carriedId).number;
    }

    // The pointer at `point` while carrying: in a place's magnet it proposes that place and the disc
    // snaps onto the hole there; between magnets on the part, the hole stays where it was last
    // proposed and the disc follows the hand; off the part, the hole goes home.
    function carryTo(point: point): void {
        if (!root.carrying || root.flying)
            return;
        const aimed = root.caught(point);
        root.refused = aimed === "refused";
        const magnet = root.refused ? null : aimed;
        const on = point.x >= 0 && point.y >= 0 && point.x < root.width && point.y < root.height;
        const to = root.refused ? root.home : magnet ?? (on ? root.landing : root.home);
        const moved = !root.same(to, root.landing);
        if (moved)
            root.propose(to);
        const snapped = magnet !== null;
        const glide = moved || snapped !== root.snapped;
        root.snapped = snapped;
        const at = snapped ? root.holeCentre() : point;
        if (glide)
            disc.glideTo(at, K.Tokens.duration.medium, K.Tokens.easing.standard_decel);
        else
            disc.put(at);
    }

    // Let go: the disc flies into the hole over `medium` on `emphasized_decel`, and a workspace that
    // has moved is `carried` there at once, so the windows move while it flies.
    function drop(): void {
        if (!root.carrying || root.flying)
            return;
        root.flying = true;
        root.refused = false;
        disc.glideTo(root.holeCentre(), K.Tokens.duration.medium, K.Tokens.easing.emphasized_decel);
        if (!root.same(root.landing, root.home))
            root.carried(root.carriedId, root.landing.block, root.landing.index + 1);
    }

    // Given up: Esc, or the pointer taken away. The hole goes home and the disc flies there.
    function giveUp(): void {
        if (!root.carrying || root.flying)
            return;
        root.propose(root.home);
        root.drop();
    }

    // The disc has landed: the row shows where everything went until the groups catch up.
    function land(): void {
        const moved = !root.same(root.landing, root.home);
        root.landed = moved ? root.placedBands(root.lifted, root.carriedId, root.landing) : null;
        root.landedActive = moved ? root.placeOf(root.lifted, root.active, root.landing) : 0;
        if (moved)
            catchUp.restart();
        root.carriedId = 0;
        root.flying = false;
        root.snapped = false;
        root.zones = [];
        root.grabbed = "";
        Qt.callLater(root.dropGone);
    }

    // Which workspaces hold windows, to tell the landed row from the groups once they catch up: the
    // empty ones kept round them may settle a moment later, and they grow in or out as any do.
    function signature(groups: var): string {
        return groups.map(group => `${group.block}:${group.spaces.filter(space => space.occupied).map(space => space.id).join(",")}`).join(" ");
    }

    // The groups have caught up with the landed row, or never will.
    function caughtUp(): void {
        if (!root.landed)
            return;
        catchUp.stop();
        root.landed = null;
        root.landedActive = 0;
    }

    function holdStill(): void {
        const still = root.carryStill;
        if (!still || !root.ready)
            return;
        root.lift(still.id, null, still.to ?? null);
        if (still.over !== undefined) {
            root.refused = true;
            const span = root.zones.find(zone => zone.landing === "refused");
            if (span)
                disc.put(Qt.point(row.x + span.x + span.w / 2, row.y + root.cell / 2));
        } else if (still.loose) {
            const at = root.holeCentre();
            disc.put(Qt.point(at.x + K.Tokens.space.s12, at.y + K.Tokens.space.s12));
        }
    }

    // How much more than at rest the row takes while the pointer is on it, the `+`s opened and, when
    // `named`, a borrowed group's name: what the bar keeps clear of the clock for them, whether its
    // name shows or not.
    function reachOf(named: bool): real {
        return root.entriesOf(root.groups, -1, named).reduce((sum, entry) => sum + (root.extra(entry.kind, entry.workspace) ? K.Look.snap(root.widthOf(entry.kind, entry.label, entry.number), root.dpr) : 0), 0);
    }

    // The room a cell leaves before its number, which it centres.
    function numberRoom(number: int): real {
        const words = root.kanji ? root.numerals[number - 1] : `${number}`;
        return (root.cell - K.Advances.of(root.numeral, root.kanji, words)) / 2;
    }

    function labelWidth(label: string): real {
        return Math.min(K.Advances.of(K.Tokens.type.label, /[^\x00-\x7f]/.test(label), label), root.nameMost);
    }

    // An entry's width. A name's is its inset, the name, and the inset again less the room its first
    // cell leaves before the number, so the name sits as far from the number after it as from the
    // hairline.
    function widthOf(kind: string, label: string, number: int): real {
        if (kind === "label") {
            const room = root.numberRoom(number);
            return Math.round(2 * Math.round(room) + root.labelWidth(label) - room);
        }
        return kind === "gap" || kind === "end" ? K.Tokens.space.s20 : root.cell;
    }

    // Whether an entry is there only while the pointer is on the workspaces. The hairline that ends
    // the row always stays: it parts them from what the bar draws next.
    function extra(kind: string, workspace: int): bool {
        if (root.numbered && root.onlyCurrent)
            return kind !== "end" && !(kind === "cell" && workspace === root.active);
        return kind === "plus" || kind === "label";
    }

    // The row of `key` in `shapes`, from row `from` on.
    function indexOfKey(key: string, from: int): int {
        for (let i = from; i < shapes.count; i++) {
            if (shapes.get(i).key === key)
                return i;
        }
        return -1;
    }

    // Brings `shapes` in line with `entries`. An entry that is no longer wanted stays in place,
    // marked leaving, until it has shrunk out. The rows before `at` are placed or leaving, so an
    // entry's row is at `at` or after. While a workspace is carried, a cell that changes place
    // slides there from where it stood.
    function sync(): void {
        const stood = root.carrying ? root.standing() : null;
        root.reorder();
        if (stood)
            root.slideFrom(stood);
    }

    // Where each drawn cell stands now, by key.
    function standing(): var {
        const result = {};
        for (let i = 0; i < cells.count; i++) {
            const item = cells.itemAt(i);
            if (item && !item.leaving)
                result[item.key] = item.x + item.slid;
        }
        return result;
    }

    // Each kept cell that has moved by half a cell or more slides from where it stood, by whole
    // places: a group's name and a hairline move with the widths round them.
    function slideFrom(stood: var): void {
        row.forceLayout();
        for (let i = 0; i < cells.count; i++) {
            const item = cells.itemAt(i);
            if (!item || item.leaving || stood[item.key] === undefined || item.kind === "label" || item.kind === "gap" || item.kind === "end")
                continue;
            const from = stood[item.key] - item.x;
            if (Math.abs(from) >= root.cell / 2)
                item.slide(Math.round(from / root.cell));
        }
    }

    function reorder(): void {
        const wanted = new Set(root.entries.map(entry => entry.key));
        for (let i = 0; i < shapes.count; i++) {
            if (!wanted.has(shapes.get(i).key))
                shapes.setProperty(i, "leaving", true);
        }
        let at = 0;
        for (const entry of root.entries) {
            while (at < shapes.count && !wanted.has(shapes.get(at).key))
                at++;
            const found = root.indexOfKey(entry.key, at);
            if (found < 0) {
                shapes.insert(at, Object.assign({
                    leaving: false
                }, entry));
            } else {
                if (found !== at)
                    shapes.move(found, at, 1);
                const row = shapes.get(at);
                for (const role of root.roles) {
                    if (row[role] !== entry[role])
                        shapes.setProperty(at, role, entry[role]);
                }
                if (row.leaving)
                    shapes.setProperty(at, "leaving", false);
            }
            at++;
        }
    }

    // Removes the entry of `key` once the turn ends, with every other entry that shrank out in it.
    // Its Timer would be deleted inside its own handler, and `Qt.callLater` calls a function asked
    // for several times in a turn only once, with the last arguments.
    function dropLater(key: string): void {
        root.gone.push(key);
        Qt.callLater(root.dropGone);
    }

    function dropGone(): void {
        const keys = root.gone.filter(key => !root.carrying || key !== root.grabbed);
        root.gone = root.gone.filter(key => !keys.includes(key));
        for (const key of keys) {
            const index = root.indexOfKey(key, 0);
            if (index >= 0 && shapes.get(index).leaving)
                shapes.remove(index);
        }
    }

    implicitWidth: row.implicitWidth
    implicitHeight: K.Tokens.size.bar_row
    onEntriesTextChanged: root.sync()
    onGroupsChanged: {
        if (root.landed && root.signature(root.groups) === root.signature(root.landed))
            root.caughtUp();
        if (root.keptName && root.groups.some(group => group.block === root.keptName.block && group.name === root.keptName.name))
            root.keptName = null;
    }
    onCarryStillChanged: root.holdStill()
    Component.onCompleted: {
        root.sync();
        root.ready = true;
        root.holdStill();
    }
    Keys.onEscapePressed: root.giveUp()

    Behavior on extras {
        NumberAnimation {
            duration: K.Motion.reduced ? 0 : root.glide
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_decel
        }
    }

    Behavior on extrasShown {
        NumberAnimation {
            duration: K.Motion.reduced ? 0 : root.glide
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    ListModel {
        id: shapes
    }

    // The landed row stands until the groups carry the move; one the compositor never makes stands
    // no longer than a whole scene.
    Timer {
        id: catchUp

        interval: K.Tokens.duration.scene
        onTriggered: root.caughtUp()
    }

    HoverHandler {
        id: over
    }

    WheelHandler {
        onWheel: event => root.stepped(event.angleDelta.y > 0 ? -1 : 1)
    }

    // A positioner, not `K.Row`: the entries glide their widths every frame, and a positioner
    // follows them without running script.
    Row {
        id: row

        y: K.Look.centre(root.height - root.cell, root.dpr)

        Repeater {
            id: cells

            model: shapes

            Entry {}
        }
    }

    // The disc the carried workspace rides on, its number the one it would get where its hole
    // stands, rolling as the place changes: its middle at `toX`, `toY`, plus what is still easing
    // out, the offset it started from times how much of it is left, so it can follow the hand while
    // it eases.
    K.Raised {
        id: disc

        property int number: 0
        property real toX: 0
        property real toY: 0
        property real offX: 0
        property real offY: 0
        property real remaining: 0

        // Its middle at `at` at once, what is still easing out easing on.
        function put(at: point): void {
            disc.toX = at.x;
            disc.toY = at.y;
        }

        // Eases its middle from where it is drawn to `at`. A flight to the hole lands as it ends.
        function glideTo(at: point, duration: int, curve: var): void {
            flight.stop();
            disc.offX = disc.toX + disc.offX * disc.remaining - at.x;
            disc.offY = disc.toY + disc.offY * disc.remaining - at.y;
            disc.put(at);
            if (K.Motion.reduced) {
                disc.remaining = 0;
                if (root.flying)
                    Qt.callLater(root.land);
                return;
            }
            flight.duration = duration;
            flight.easing.bezierCurve = curve;
            disc.remaining = 1;
            flight.start();
        }

        x: K.Look.snap(disc.toX + disc.offX * disc.remaining - width / 2, root.dpr)
        y: K.Look.snap(disc.toY + disc.offY * disc.remaining - height / 2, root.dpr)
        z: 1
        width: root.cell
        height: root.cell
        visible: root.carrying
        step: 1
        fill: "surface_container_high"
        radius: K.Tokens.radius.full
        opacity: root.refused ? K.Tokens.opacity.locked : 1

        NumberAnimation {
            id: flight

            target: disc
            property: "remaining"
            to: 0
            easing.type: Easing.BezierSpline
            onFinished: {
                if (root.flying)
                    root.land();
            }
        }

        K.RollingNumber {
            id: discNumber

            x: K.Look.centre(root.cell - width, root.dpr)
            y: K.Look.centre(root.cell - height, root.dpr)
            value: disc.number
            widest: root.kanji ? root.numerals[0] : "0"
            style: root.numeral
            color: K.Tokens.color.on_surface
            format: root.kanji ? value => root.numerals[value - 1] ?? "" : null
            figures: root.kanji ? root.numerals.join("") : discNumber.digits
        }
    }

    Loader {
        anchors.fill: parent
        active: root.tooltip !== ""

        sourceComponent: K.Hint {
            text: root.tooltip
            // Not while a workspace is carried, a menu is open or a name is typed over: the hint
            // would stand over what they show.
            shown: (over.hovered || root.preview !== "") && !root.carrying && !root.menuOpen && root.renaming < 0
            above: root.hintAbove
        }
    }

    component Glide: NumberAnimation {
        duration: K.Motion.reduced ? 0 : root.glide
        easing.type: Easing.BezierSpline
        easing.bezierCurve: root.glideCurve
    }

    // One entry's place in the row, growing in when it appears and shrinking out when it leaves:
    // its content fades as it does, its piece of a group's outline doesn't. One growing rounds its
    // width up and one shrinking rounds it down, so two on one clock, one coming as the other goes,
    // always add up to a whole place and the row holds its width to the pixel.
    component Entry: Item {
        id: entry

        required property string key
        required property string kind
        required property string label
        required property int block
        required property int workspace
        required property int number
        required property bool strong
        required property bool occupied
        required property bool urgent
        required property bool taking
        required property bool head
        required property bool tail
        required property bool leaving

        // False until the item exists, so a new one grows from nothing rather than appearing whole.
        property bool appeared: false
        readonly property bool there: entry.appeared && !entry.leaving
        // How far it has grown, and how much of it shows without the pointer.
        property real present: entry.there ? 1 : 0
        property real shown: entry.there ? 1 : 0
        property real stays: root.extra(entry.kind, entry.workspace) ? 0 : 1
        // How much of its room it takes: all of it, or the share the pointer has opened.
        readonly property real room: entry.stays + (1 - entry.stays) * root.extras
        readonly property real wide: root.widthOf(entry.kind, entry.label, entry.number) * entry.present * entry.room
        readonly property bool growing: entry.present < 1
        // How far its content stands from its place, in places, while it slides there.
        property real slid: 0
        readonly property bool sliding: entry.slid !== 0
        // The pointer on it, and its left button down on it.
        readonly property bool hovering: pointer.containsMouse
        readonly property bool pressing: pointer.pressed && pointer.pressedButtons === Qt.LeftButton

        // Slides its content here from `places` places away, over `medium` on `standard_decel`.
        function slide(places: int): void {
            if (K.Motion.reduced)
                return;
            slider.stop();
            entry.slid = places;
            slider.start();
        }

        width: entry.leaving ? Math.floor(entry.wide * root.dpr) / root.dpr : entry.growing ? K.Look.snapUp(entry.wide, root.dpr) : K.Look.snap(entry.wide, root.dpr)
        height: root.cell
        // Its content slides out of its box, which shows it while it does.
        clip: !entry.sliding
        Component.onCompleted: entry.appeared = true

        Behavior on present {
            enabled: root.ready

            Glide {}
        }

        Behavior on stays {
            enabled: root.ready

            Glide {}
        }

        Behavior on shown {
            enabled: root.ready

            Glide {
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        NumberAnimation {
            id: slider

            target: entry
            property: "slid"
            to: 0
            duration: K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_decel
        }

        Timer {
            running: entry.leaving
            interval: root.glide
            onTriggered: root.dropLater(entry.key)
        }

        // Its piece of the outline of a group taking the carried workspace: exactly its own box, so
        // pieces never overlap, and only the group's two ends round off. A whole capsule is drawn
        // wider than the box on each side that runs on, and the box cuts it.
        Item {
            anchors.fill: parent
            visible: entry.taking
            clip: true

            Rectangle {
                readonly property real before: entry.head ? 0 : root.cell
                readonly property real after: entry.tail ? 0 : root.cell

                x: -before
                width: entry.width + before + after
                height: root.cell
                radius: K.Tokens.radius.full
                color: "transparent"
                border.width: K.Look.thin(root.dpr)
                border.color: K.Tokens.color.primary
            }
        }

        Item {
            x: entry.slid * root.cell
            width: entry.width
            height: root.cell
            opacity: entry.shown * (entry.stays + (1 - entry.stays) * root.extrasShown)

            Loader {
                sourceComponent: entry.kind === "gap" || entry.kind === "end" ? rule : entry.kind === "label" ? (root.renaming === entry.block ? typing : name) : entry.kind === "plus" ? plus : entry.kind === "hole" ? null : cell
            }
        }

        // The press target of a cell, a hole or a `+`: the entry's own, not its content's, so the
        // press that lifts a workspace keeps its pointer while its cell turns into the hole and the
        // hole crosses to another group. A press moved `space.s8` lifts the workspace; a release
        // that drops one is no click on what lies under it. A right click asks for its menu: a
        // workspace's, or a `+`'s group's.
        MouseArea {
            id: pointer

            // Where the press was, in the part's pixels; null when no press can lift.
            property var pressedAt: null
            // This press lifted a workspace, so its release is no click.
            property bool lifting: false

            function at(mouse: var): point {
                return pointer.mapToItem(root, mouse.x, mouse.y);
            }

            anchors.fill: parent
            enabled: entry.kind === "cell" || entry.kind === "plus" || entry.kind === "hole"
            hoverEnabled: true
            preventStealing: true
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            cursorShape: root.carrying ? Qt.ClosedHandCursor : Qt.PointingHandCursor
            onPressed: mouse => {
                pointer.lifting = false;
                pointer.pressedAt = mouse.button === Qt.LeftButton && entry.kind === "cell" && !root.carrying && root.renaming < 0 ? pointer.at(mouse) : null;
            }
            onPositionChanged: mouse => {
                const point = pointer.at(mouse);
                if (pointer.lifting) {
                    root.carryTo(point);
                    return;
                }
                if (!pointer.pressedAt || Math.hypot(point.x - pointer.pressedAt.x, point.y - pointer.pressedAt.y) < K.Tokens.space.s8)
                    return;
                pointer.pressedAt = null;
                pointer.lifting = true;
                root.grabbed = entry.key;
                root.lift(entry.workspace, point, null);
            }
            onReleased: mouse => {
                pointer.pressedAt = null;
                if (pointer.lifting && mouse.button === Qt.LeftButton)
                    root.drop();
            }
            onCanceled: {
                pointer.pressedAt = null;
                if (pointer.lifting)
                    root.giveUp();
                pointer.lifting = false;
            }
            onClicked: mouse => {
                if (pointer.lifting) {
                    pointer.lifting = false;
                    return;
                }
                if (root.carrying || entry.kind === "hole")
                    return;
                if (mouse.button === Qt.RightButton)
                    root.menuAsked(entry.kind === "cell" ? entry.workspace : 0, entry.block, entry);
                else
                    root.chosen(entry.workspace);
            }
        }

        Component {
            id: rule

            Item {
                width: K.Tokens.space.s20
                height: root.cell

                Rectangle {
                    x: K.Look.centre(parent.width - width, root.dpr)
                    y: K.Look.centre(parent.height - height, root.dpr)
                    width: K.Look.hairline(root.dpr)
                    height: K.Tokens.size.bar_divider
                    color: K.Look.alpha(K.Tokens.color.on_surface, entry.strong ? K.Tokens.opacity.bar_divider_strong : K.Tokens.opacity.bar_divider)
                }
            }
        }

        // The name goes to its group's first workspace, as its first cell does; a right click asks
        // for the group's menu.
        Component {
            id: name

            MouseArea {
                width: root.widthOf(entry.kind, entry.label, entry.number)
                height: root.cell
                cursorShape: Qt.PointingHandCursor
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                onClicked: mouse => {
                    if (root.carrying)
                        return;
                    if (mouse.button === Qt.RightButton)
                        root.menuAsked(0, entry.block, entry);
                    else
                        root.chosen(entry.workspace);
                }

                K.Text {
                    x: K.Look.snap(Math.round(root.numberRoom(entry.number)), root.dpr)
                    y: K.Look.centre(root.cell - height, root.dpr)
                    width: Math.min(implicitWidth, K.Look.snapUp(root.nameMost, root.dpr))
                    text: entry.label
                    style: K.Tokens.type.label
                    color: K.Tokens.color.secondary
                    maximumLines: 1
                }
            }
        }

        // The name typed over, in place, in its own words' style: Enter keeps a name that isn't
        // blank, Esc or the keyboard leaving puts the old one back. Selected whole as it starts, as
        // a field's value is to be replaced.
        Component {
            id: typing

            Item {
                width: root.widthOf(entry.kind, entry.label, entry.number)
                height: root.cell

                Rectangle {
                    x: input.x + input.positionToRectangle(input.selectionStart).x
                    y: input.y
                    width: input.positionToRectangle(input.selectionEnd).x - input.positionToRectangle(input.selectionStart).x
                    height: input.height
                    radius: K.Tokens.radius.small
                    color: K.Look.alpha(K.Tokens.color.primary, K.Tokens.opacity.selection)
                }

                TextInput {
                    id: input

                    // Ended once: Enter, Esc and the focus leaving can each end it.
                    property bool ended: false

                    function finish(keep: bool): void {
                        if (input.ended)
                            return;
                        input.ended = true;
                        const typed = input.text.trim();
                        if (keep && typed !== "" && typed !== root.groups.find(group => group.block === entry.block)?.name) {
                            root.keptName = {
                                block: entry.block,
                                name: typed
                            };
                            root.renamed(entry.block, typed);
                        }
                        root.renameEnded();
                    }

                    x: K.Look.snap(Math.round(root.numberRoom(entry.number)), root.dpr)
                    y: K.Look.centre(root.cell - height, root.dpr)
                    width: Math.max(input.contentWidth, K.Look.hairline(root.dpr))
                    height: K.Tokens.type.label.line
                    verticalAlignment: TextInput.AlignVCenter
                    color: K.Tokens.color.secondary
                    selectionColor: "transparent"
                    // HAZARD: Qt draws a selected word over the same word unselected. Any colour
                    // here sets it twice, so it reads bold; the unselected one shows through.
                    selectedTextColor: "transparent"
                    selectByMouse: true
                    font.family: K.Tokens.type.label.family
                    font.weight: K.Tokens.type.label.weight
                    font.pixelSize: K.Tokens.type.label.size
                    font.hintingPreference: Font.PreferNoHinting
                    renderType: TextInput.NativeRendering
                    text: entry.label
                    onTextChanged: root.typed = input.text
                    onAccepted: input.finish(true)
                    onActiveFocusChanged: {
                        if (!input.activeFocus)
                            input.finish(false);
                    }
                    Keys.onEscapePressed: input.finish(false)
                    Component.onCompleted: {
                        root.typed = input.text;
                        input.forceActiveFocus();
                        input.selectAll();
                    }
                }
            }
        }

        Component {
            id: plus

            Cell {
                entry: entry
                probe: ({
                        role: "box"
                    })

                K.Icon {
                    x: K.Look.centre(root.cell - width, root.dpr)
                    y: K.Look.centre(root.cell - height, root.dpr)
                    name: "add"
                    size: K.Tokens.icon.s16
                    color: K.Tokens.color.outline
                    opacity: K.Tokens.opacity.placeholder
                }
            }
        }

        Component {
            id: cell

            Cell {
                id: space

                entry: entry

                Mark {
                    entry: entry
                    cell: space
                }
            }
        }
    }

    // A cell: the circle behind its mark under the pointer. The shown workspace's takes none: it is
    // where you are. While its menu is open, the circle is the menu's mark instead, `primary` at
    // `opacity.tint`: the mark wins over the pointer's.
    component Cell: Item {
        id: cellItem

        required property Entry entry
        property var probe: null
        default property alias content: held.data
        readonly property bool shown: cellItem.entry.kind === "cell" && cellItem.entry.workspace === root.shownId
        readonly property bool pinned: root.preview !== "" && cellItem.entry.workspace === root.pointed
        readonly property bool down: cellItem.entry.pressing && !root.carrying || root.preview === "pressed" && cellItem.pinned
        property real hover: !cellItem.shown && !root.carrying && (cellItem.entry.hovering || cellItem.pinned) ? 1 : 0
        property real press: !cellItem.shown && cellItem.down ? 1 : 0
        property real mark: cellItem.entry.kind === "cell" && !cellItem.shown && root.marked === cellItem.entry.workspace ? 1 : 0

        width: root.cell
        height: root.cell

        Behavior on hover {
            NumberAnimation {
                duration: K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        Behavior on press {
            NumberAnimation {
                duration: K.Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        Behavior on mark {
            enabled: root.ready

            NumberAnimation {
                duration: K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        Rectangle {
            anchors.fill: parent
            visible: cellItem.hover > 0 || cellItem.press > 0 || cellItem.mark > 0
            radius: K.Tokens.radius.full
            color: K.Look.mix(K.Look.mix(K.Look.alpha(K.Tokens.color.surface_container_high, cellItem.hover), K.Tokens.color.surface_container_highest, cellItem.press), K.Look.alpha(K.Tokens.color.primary, K.Tokens.opacity.tint), cellItem.mark)
        }

        Item {
            id: held

            // How far it is dipped: what a geometry dump lays it out without.
            readonly property real drawnScale: held.scale

            anchors.fill: parent
            scale: cellItem.down ? K.Tokens.scale.press_dip : 1

            Behavior on scale {
                NumberAnimation {
                    duration: K.Tokens.duration.micro
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }
    }

    // A workspace's mark, lit as far as `lit` and, for a dash, stretched as far as `shape`. Lit it
    // burns the core of its tone with the content glow by night, and is its tone by day.
    component Mark: Item {
        id: mark

        required property Entry entry
        required property Cell cell
        readonly property bool urgent: mark.entry.urgent && !mark.cell.shown
        readonly property color tone: mark.urgent ? K.Tokens.color.error : K.Tokens.color.primary
        readonly property color burning: K.Look.mix(mark.tone, mark.urgent ? K.Tokens.color.error_core : K.Tokens.color.primary_core, K.Tokens.mode === "dark" ? 1 : 0)
        property real lit: mark.cell.shown || mark.urgent ? 1 : 0
        property real shape: mark.cell.shown || mark.urgent && root.marks === "dashes" ? 1 : 0

        anchors.fill: parent

        // HAZARD: pick the timing from where it is going, not from `cell.shown`: the animation
        // starts before bindings on it update. An urgent mark lights with no wait, but it is never
        // on its way from another workspace's, so the wait shows as nothing.
        Behavior on lit {
            id: lighting

            SequentialAnimation {
                PauseAnimation {
                    duration: lighting.targetValue > 0 ? K.Tokens.duration.swap_lag : 0
                }

                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        Behavior on shape {
            id: stretching

            enabled: !K.Motion.reduced

            SequentialAnimation {
                PauseAnimation {
                    duration: stretching.targetValue > 0 ? K.Tokens.duration.swap_lag : 0
                }

                NumberAnimation {
                    duration: stretching.targetValue > 0 ? K.Tokens.duration.medium : K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: stretching.targetValue > 0 ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.standard
                }
            }
        }

        Loader {
            id: drawn

            x: K.Look.centre(root.cell - width, root.dpr)
            y: K.Look.centre(root.cell - height, root.dpr)
            sourceComponent: root.numbered ? numberMark : pipMark
        }

        Component {
            id: pipMark

            Pip {
                mark: mark
            }
        }

        Component {
            id: numberMark

            Number {
                mark: mark
            }
        }
    }

    // A dot or a dash. An empty workspace's dot is a ring, and its dash is faint.
    component Pip: Rectangle {
        id: pip

        required property Mark mark
        readonly property bool dashes: root.marks === "dashes"
        readonly property bool hollow: !pip.dashes && !pip.mark.entry.occupied
        readonly property real restWide: pip.dashes ? K.Tokens.size.ws_dash : K.Tokens.size.ws_dot
        readonly property real restTall: pip.dashes ? K.Tokens.size.ws_dash_thick : K.Tokens.size.ws_dot
        readonly property real litWide: root.marks === "dots" ? K.Tokens.size.ws_dot : K.Tokens.size.ws_dash_lit
        readonly property real litTall: root.marks === "dotdash" ? K.Tokens.size.ws_dotdash_thick : pip.restTall
        readonly property color plain: pip.hollow ? K.Look.alpha(pip.mark.burning, 0) : K.Look.alpha(K.Tokens.color.on_surface_variant, pip.dashes && !pip.mark.entry.occupied ? K.Tokens.opacity.placeholder : 1)

        implicitWidth: K.Look.snap(pip.restWide + (pip.litWide - pip.restWide) * pip.mark.shape, root.dpr)
        implicitHeight: K.Look.snap(pip.restTall + (pip.litTall - pip.restTall) * pip.mark.shape, root.dpr)
        radius: K.Tokens.radius.full
        color: K.Look.mix(pip.plain, pip.mark.burning, pip.mark.lit)
        border.width: pip.hollow ? K.Look.thin(root.dpr) : 0
        border.color: K.Look.mix(K.Tokens.color.outline, pip.mark.burning, pip.mark.lit)

        Loader {
            z: -1
            anchors.fill: parent
            active: pip.mark.lit > 0 && K.Look.signs > 0

            sourceComponent: BoxShadow {
                corner: pip.height / 2
                opacity: pip.mark.lit * K.Look.signs
                color: pip.mark.tone
                nearBlur: K.Tokens.focus.content_near
                nearOpacity: K.Tokens.focus.near_opacity
            }
        }
    }

    // A number, and the same one lit over it. The numbers all centre on the same figures, so they
    // stand on one baseline.
    component Number: Item {
        id: number

        required property Mark mark

        implicitWidth: plain.implicitWidth
        implicitHeight: plain.implicitHeight

        K.RollingNumber {
            id: plain

            value: number.mark.entry.number
            widest: root.kanji ? root.numerals[0] : "0"
            style: root.numeral
            color: number.mark.entry.occupied ? K.Tokens.color.on_surface_variant : K.Tokens.color.outline
            opacity: 1 - number.mark.lit
            format: root.kanji ? value => root.numerals[value - 1] ?? "" : null
            figures: root.kanji ? root.numerals.join("") : plain.digits
        }

        Item {
            anchors.fill: parent
            visible: number.mark.lit > 0
            opacity: number.mark.lit

            Figure {
                number: number
                color: number.mark.tone

                LitContent {
                    shown: true
                    tone: number.mark.urgent ? "error" : "accent"
                    copy: Figure {
                        number: number
                    }
                }
            }
        }
    }

    // The figure of a number, alone in its middle.
    component Figure: K.Text {
        id: figure

        required property Number number
        readonly property int value: figure.number.mark.entry.number

        x: K.Look.centre(figure.number.width - width, root.dpr)
        text: root.kanji ? root.numerals[figure.value - 1] ?? "" : `${figure.value}`
        style: root.numeral
        centredFor: root.kanji ? root.numerals.join("") : "0123456789"
    }
}
