pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Hyprland
import KubaOS.Components as K
import qs.services
import "overview.js" as Model

// The Overview's world, once for every screen: whether it is open, the desk read from Hyprland as
// it opens, what is carried and where, what waits in the delete slot, the keyboard's selection and
// the drags learned. Each screen's frame draws its part (`OverviewSurface.qml`, in
// `modules/frame/Frame.qml`); the rules are `overview.js`'s. What it asks of Hyprland goes through
// the Hypr service, as the bar's and the binds' asks do.
//
// Everything that moves glides from where it is drawn to where the world now puts it: the world
// says how (`moving`), and each part takes its own place and timing from that.
Singleton {
    id: root

    // Asked open: by `qs ipc call overview`, which its bind, its swipe and the Command menu run.
    property bool open: false
    // Drawn: open, or closing until the flight back into the desktop has landed.
    readonly property bool drawn: root.open || root.arriving || leaving.running
    // Nothing of it drawn, its closing played out: the power menu opens only then (`Frame.qml`), so
    // its room pictures the desktop, never the Overview, and the bar is there.
    readonly property bool shut: !root.drawn
    // The power menu asked for and shown only once the Overview is shut: until then it waits, the
    // frame holding the keyboard for it (`PanelKeys.qml`). Each screen's frame shows it where its
    // panel is (`Frame.qml`).
    readonly property bool powerMenuShown: Panels.current === "powermenu" && root.shut
    readonly property bool powerMenuWaits: Panels.current === "powermenu" && !root.shut
    // Drawn closed for a moment as it opens, so every part arrives from its closed look.
    property bool arriving: false
    // The desk a shot gives (`test/shots/drivers/OverviewShot.qml`), in `deskOf`'s input's shape;
    // null reads Hyprland's.
    property var given: null
    // A test's given desk answers as Hyprland would: read again as it changes, as Hyprland's events
    // have it read (`test/qml/tst_overview_live.qml`).
    property bool answers: false
    // A shot's still: every part drawn where its move ends, nothing gliding.
    property bool still: false

    property var desk: null
    // `{ kind, id, from, fromIndex, target, grab, own, scale }`: what is carried, `grab` the share
    // of its box the pointer holds it by, `own` its box away from any place.
    property var carry: null
    // The pointer in the world, while something is carried.
    property point pointer: Qt.point(0, 0)
    // What waits in the delete slot: `{ kind, id, taken, screen, origin, own, scale, covered,
    // started }`, `taken` how it stood (`Model.take`), to put it back or find it as it is deleted.
    property var pending: null
    // Whether a carried thing is in the delete slot's reach.
    property bool binning: false
    // The keyboard's selection, a workspace's key, shown once an arrow is pressed.
    property string selected: ""
    property bool keyed: false
    // The drags made with the pointer, "window" and "space", kept in the shell's state
    // (`ShellState`); a shot gives its own. Both made, the tip leaves for good.
    property var learned: []
    property bool tipGone: root.learned.length === 2
    // The last thing let go, while it glides into its place: its kind and id. Once it has landed
    // it lies as the others do again.
    property var landing: null

    onLandingChanged: {
        if (root.landing) {
            landed.interval = root.glideOf("land").duration;
            landed.restart();
        } else {
            landed.stop();
        }
    }

    Timer {
        id: landed

        onTriggered: root.landing = null
    }

    readonly property bool reduced: K.Motion.reduced
    readonly property var m: ({
            margin: K.Tokens.space.s48,
            gutter: K.Tokens.space.s24,
            apart: K.Tokens.space.s32,
            label: K.Tokens.size.chip + K.Tokens.space.s8,
            bar: K.Tokens.size.bar,
            windowGap: K.Tokens.size.gap,
            snap: K.Tokens.scale.snap,
            snapLeast: K.Tokens.scale.snap_least,
            carried: K.Tokens.scale.carried,
            dropReach: K.Tokens.scale.drop_reach,
            dropSlot: K.Tokens.size.drop_slot,
            slotPad: K.Tokens.space.s16,
            slotInset: K.Tokens.space.s48,
            dpr: 1
        })
    readonly property var views: root.desk ? Model.viewsOf(root.desk, root.carry, root.m) : []
    // Each workspace's windows as they tile now, `{ key: { address: rect } }`.
    readonly property var tiles: {
        const result = {};
        if (!root.desk)
            return result;
        for (const key of Object.keys(root.desk.spaces))
            result[key] = Model.tilesShown(root.desk, key, root.carry, root.m);
        return result;
    }
    // The workspaces' keys and the windows' addresses drawn, for the parts' models.
    readonly property var keys: {
        if (!root.desk)
            return [];
        const all = root.desk.groups.reduce((list, group) => list.concat(group.keys), []);
        for (const key of Object.keys(root.desk.spaces)) {
            if (!all.includes(key) && (root.pending?.id === key || root.binned?.id === key))
                all.push(key);
        }
        return all;
    }
    readonly property var addresses: root.desk ? Object.keys(root.desk.windows) : []
    property var zones: []

    // Something is about to move: every part notes where it is drawn now, and glides from there to
    // its new place as `motion` says: "reflow" (a room opening, a workspace shifting, a window
    // closing up), "lift", "retarget" and "land" (what is carried taken up, turned toward another
    // target, let go). `subject` is what is carried, a window's address or a workspace's key, which
    // glides in the world; every other window glides on its own workspace.
    signal moving(string motion, string subject)

    // How a part glides for `motion`: `{ duration, curve }`, no time at all for a still or reduced
    // motion, where places change at once.
    function glideOf(motion: string): var {
        if (root.still || root.reduced)
            return {
                duration: 0,
                curve: K.Tokens.easing.standard
            };
        return motion === "reflow" ? {
            duration: K.Tokens.duration.medium,
            curve: K.Tokens.easing.standard_decel
        } : {
            duration: K.Tokens.duration.medium,
            curve: K.Tokens.easing.emphasized_decel
        };
    }

    // ── Opening and closing ──

    // The power menu, from its key or the Command menu. Asked for while the Overview is drawn, the
    // Overview closes as its Esc closes it and the menu opens once it is shut; asked again in the
    // meantime it stays asked, so a second press neither drops it nor opens two.
    function togglePowerMenu(): void {
        if (root.powerMenuWaits)
            return;
        Panels.toggle("powermenu");
    }

    // The power menu asked for while open, by any way in: it closes first, as its Esc closes it.
    Connections {
        target: Panels

        function onCurrentChanged(): void {
            if (Panels.current === "powermenu" && root.open)
                root.hide("", "", null);
        }
    }

    function toggle(): void {
        if (root.open)
            root.hide("", "", null);
        else
            root.show();
    }

    function show(): void {
        // Never over the lock, nor under the dark of a restart or shut down under way, where its
        // keys would move windows unseen; a shot's desk is drawn whatever the session.
        if (root.open || root.arriving || Session.locked && root.given === null || Session.going !== "")
            return;
        // It takes the keyboard, as a panel does: one open closes first, as opening another would.
        if (Panels.current !== "")
            Panels.close();
        leaving.stop();
        binning.stop();
        root.binned = null;
        // What the last session left waiting is its own: the focus it closed into, what was asked
        // after the read, and the drops held for it never reach this one, whose keys are numbered
        // afresh. A read still under way ends on this session's desk.
        focusing.stop();
        focusing.asks = [];
        root.afterReads = [];
        root.unheld = null;
        if (root.given === null)
            Stills.takeEverywhere();
        root.press = null;
        root.carry = null;
        root.pending = null;
        root.binning = false;
        root.landing = null;
        root.desk = Model.deskOf(root.input(), root.m, null);
        root.selected = root.desk.shown[root.desk.focused] ?? "";
        root.keyed = false;
        if (root.given === null)
            root.learned = [...ShellState.overviewLearned];
        root.tipGone = root.learned.length === 2;
        root.arriving = true;
        Qt.callLater(() => {
            // Open before it stops arriving, so it never reads as shut between.
            root.open = true;
            root.arriving = false;
            // Hyprland's answer to the read asked for above lands after the desk was built.
            if (root.given === null)
                settle.restart();
            // The power menu asked for as it arrived: it closes again for it.
            if (Panels.current === "powermenu")
                root.hide("", "", null);
        });
    }

    // Closes into workspace `into` (a key, "" for the one each screen shows), its window `focus`
    // focused (an address, "" for none), then `then`, given the desk, if any. What waits in the slot
    // is deleted at once, as its timer would have, since that is what was asked for. The workspace
    // and the window are asked for once the frame has given the keyboard back, as Hyprland focuses
    // nothing under an exclusive layer, and once Hyprland has answered that delete: their ids are
    // read from the desk as it gives it then.
    function hide(into: string, focus: string, then: var): void {
        if (!root.open)
            return;
        root.press = null;
        if (root.carry)
            root.drop(true);
        root.confirmPending();
        const asks = [];
        if (into !== "" && root.desk) {
            const next = Model.copyOf(root.desk);
            const screen = Model.screenOfKey(next, into);
            if (screen) {
                next.shown[screen.name] = into;
                next.focused = screen.name;
                root.desk = next;
                // The desk read after a delete still has the screen showing what it showed: the one
                // closed into is drawn shown, so the flight out keeps its miniature.
                asks.push(desk => {
                    if (!desk)
                        return desk;
                    const id = Model.idOf(desk, into);
                    const on = Model.screenOfKey(desk, into);
                    if (!(id > 0 && on))
                        return desk;
                    Hypr.focusOn(root.monitorOf(on.name), id);
                    const shown = Model.copyOf(desk);
                    shown.shown[on.name] = into;
                    shown.focused = on.name;
                    return shown;
                });
            }
        }
        if (focus !== "")
            asks.push(() => Hypr.focusWindow(focus));
        if (then)
            asks.push(then);
        root.keyed = false;
        // The flight out starts before it stops being open, so it never reads as shut between.
        leaving.restart();
        root.open = false;
        focusing.asks = asks;
        if (asks.length > 0)
            focusing.restart();
    }

    // The focus asked for as the Overview closes, sent once the frame no longer holds the keyboard.
    Timer {
        id: focusing

        property var asks: []

        interval: K.Tokens.duration.swap_lag
        onTriggered: {
            const asks = focusing.asks;
            focusing.asks = [];
            for (const ask of asks)
                root.afterRead(ask);
        }
    }

    // A lock closes it, deleting what waits as closing does; the lock's own stills are its own. A
    // shot's desk stays drawn; a test's that answers as Hyprland closes as Hyprland's would.
    Connections {
        target: Session

        function onLockedChanged(): void {
            if (Session.locked && (root.given === null || root.answers))
                root.hide("", "", null);
        }
    }

    // The flight back into the desktop: `long`, or `short` reduced. Landed, the windows' set is let
    // go, its stills gone with the miniatures.
    Timer {
        id: leaving

        interval: root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long
        onTriggered: root.afterRead(() => {
            if (!root.drawn && root.given === null)
                Stills.forgetEverywhere();
        })
    }

    // ── The desk ──

    // The desk as Hyprland has it, in `deskOf`'s input's shape; a shot's own while it gives one.
    function input(): var {
        if (root.given)
            return root.given;
        const monitors = Hyprland.monitors.values;
        const screens = Quickshell.screens.map(screen => ({
                    name: screen.name,
                    x: screen.x,
                    y: screen.y,
                    width: screen.width,
                    height: screen.height,
                    own: Hypr.blockOfScreen(screen.name, Hypr.monitorOf(screen)),
                    primary: screen === Hypr.focusedScreen,
                    dpr: screen.devicePixelRatio
                }));
        const workspaces = Hyprland.workspaces.values.filter(each => each.id > 0 && !Hypr.isStale(each.id)).map(each => ({
                    id: each.id,
                    screen: Hypr.monitorNameOf(each)
                }));
        const windows = Stills.everywhere.map(each => ({
                    address: each.address,
                    space: each.workspace,
                    x: each.x,
                    y: each.y,
                    w: each.width,
                    h: each.height,
                    floating: each.floating,
                    title: each.title,
                    app: each.app,
                    seen: each.used
                }));
        const shown = {};
        for (const monitor of monitors) {
            if (monitor.activeWorkspace)
                shown[monitor.name] = monitor.activeWorkspace.id;
        }
        return {
            screens,
            workspaces,
            windows,
            shown,
            focused: Hyprland.focusedMonitor?.name ?? "",
            names: Hypr.names
        };
    }

    // Read again once Hyprland's events settle. One asked for while something is carried runs after
    // the drop; one while a delete is under way is the read that ends it (`reading`).
    function resync(): void {
        if (!root.open || root.given && !root.answers)
            return;
        if (root.carry || root.reading) {
            root.stale = true;
            return;
        }
        root.stale = false;
        root.moving("reflow", "");
        root.desk = root.rebuilt();
    }

    // The desk as Hyprland has it now, the keys handed on. What waits in the slot stays out, noted
    // again as it now stands, but what its delete closes stays what was on it when it was let go
    // there: a window that opened on it since is not the person's choice, and one Hyprland has on
    // another workspace was only drawn there by a drop not yet sent. A thing deleted from the slot
    // keeps its key, never handed on, and its windows Hyprland has closed, until it has shrunk out
    // of sight (`binning`).
    function rebuilt(): var {
        // Keys are handed on from the desk as Hyprland last gave it: one a held drop is drawn on
        // already would hand them to windows Hyprland has not moved yet.
        const base = root.unheld ?? {
            desk: root.desk,
            pending: root.pending
        };
        const pending = root.pending;
        const before = base.pending && base.desk ? Model.restore(base.desk, base.pending.taken) : base.desk;
        const binned = root.binned;
        let next = Model.deskOf(root.input(), root.m, before, binned ? [binned.id] : []);
        if (pending) {
            const what = pending.kind === "window" ? {
                window: pending.id
            } : {
                space: pending.id
            };
            if (pending.kind === "window" ? next.windows[pending.id] : next.spaces[pending.id]) {
                const taken = Model.take(next, what, root.m);
                next = taken.desk;
                root.pending = Object.assign({}, pending, {
                    taken: pending.kind === "space" ? Object.assign({}, taken.taken, {
                        windows: pending.taken.windows.filter(address => !next.windows[address] || next.windows[address].space === pending.id)
                    }) : taken.taken
                });
            } else {
                // Gone by itself: nothing is left to delete.
                undo.stop();
                root.pending = null;
            }
        }
        const was = root.desk;
        if (binned && was) {
            if (binned.kind === "space" && !next.spaces[binned.id] && was.spaces[binned.id]) {
                const windows = was.spaces[binned.id].windows.filter(address => !next.windows[address]);
                next.spaces[binned.id] = Object.assign({}, was.spaces[binned.id], {
                    windows
                });
                for (const address of windows)
                    next.windows[address] = was.windows[address];
            } else if (binned.kind === "window" && !next.windows[binned.id] && was.windows[binned.id]) {
                next.windows[binned.id] = was.windows[binned.id];
            }
        }
        return next;
    }

    // A delete or a close sent, and nothing since worked out on a guess of how Hyprland answers it:
    // `{ addresses, until, deleted, sent, last }`, the windows it closes, and for a workspace's
    // delete Hyprland as it stood when it was sent and at the last look (`answerNow`). Once they
    // have gone, or by `until` for an app that keeps one open, the desk is read again and what
    // waited for it runs on that desk (`afterReads`, each given the desk and the desk the read
    // gave, and returning the desk as it leaves it, or nothing).
    property var reading: null
    property var afterReads: []
    // The desk and what waited in the slot as they stood before the first drop held for that read,
    // `{ desk, pending }`; null while none is held.
    property var unheld: null

    // Runs `then` on the desk once no delete is under way: now, or after the read that ends it.
    function afterRead(then: var): void {
        if (root.reading)
            root.afterReads = root.afterReads.concat([then]);
        else
            then(root.desk);
    }

    function readIfDone(): void {
        const was = root.reading;
        if (!was) {
            reader.stop();
            return;
        }
        if (root.carry)
            return;
        if (Date.now() < was.until) {
            if (!Model.gone(was.addresses, root.whereNow()))
                return;
            if (was.deleted) {
                const now = root.answerNow();
                const answered = now !== was.sent && now === was.last;
                was.last = now;
                if (!answered)
                    return;
            }
        }
        reader.stop();
        root.reading = null;
        root.reread();
    }

    // The read that ends a delete, open or closed: the desk as Hyprland has it, then what waited.
    function reread(): void {
        root.stale = false;
        if (root.given === null)
            Stills.takeEverywhere();
        let next = root.desk ? root.rebuilt() : null;
        const read = next;
        root.unheld = null;
        const waited = root.afterReads;
        root.afterReads = [];
        for (const then of waited)
            next = then(next, read) ?? next;
        if (next) {
            root.moving("reflow", "");
            root.desk = next;
        }
        if (root.open && root.given === null)
            settle.restart();
    }

    Timer {
        id: reader

        interval: K.Tokens.duration.micro
        repeat: true
        onTriggered: root.readIfDone()
    }

    // The selection stays on the grid: on a workspace gone into the slot or deleted, it goes back to
    // the one the focused screen shows.
    onDeskChanged: {
        if (root.desk && root.selected !== "" && Model.groupOfKey(root.desk, root.selected) === null)
            root.selected = root.desk.shown[root.desk.focused] ?? "";
    }

    function monitorOf(name: string): var {
        return Hyprland.monitors.values.find(each => each.name === name) ?? null;
    }

    onGivenChanged: {
        if (root.answers && root.open)
            settle.restart();
    }

    // Whether a read of Hyprland waits for the carry to end.
    property bool stale: false

    Timer {
        id: settle

        interval: K.Tokens.duration.micro
        onTriggered: root.resync()
    }

    Connections {
        target: (root.open || root.reading) && !root.given ? Hyprland : null

        function onRawEvent(event: HyprlandEvent): void {
            if (["openwindow", "closewindow", "movewindowv2", "changefloatingmode", "workspacev2", "createworkspacev2", "destroyworkspacev2", "moveworkspacev2", "monitoraddedv2", "monitorremoved"].includes(event.name)) {
                Stills.takeEverywhere();
                settle.restart();
            }
        }
    }

    // The set's windows moved to where Hyprland's answer puts them: the desk read again.
    Connections {
        target: (root.open || root.reading) && !root.given ? Stills : null

        function onEverywhereChanged(): void {
            settle.restart();
        }
    }

    // A screen plugged or unplugged while open: the desk drawn again on the screens there are.
    Connections {
        target: root.open && !root.given ? Quickshell : null

        function onScreensChanged(): void {
            settle.restart();
        }
    }

    // ── Carrying ──

    // What the pointer at `point` (in the world) is over, the thing waiting in the slot first.
    function hitAt(point: point): var {
        if (root.pending) {
            const view = Model.viewOf(root.views, root.pending.screen);
            const box = view ? Model.slotBox(view, root.pendingShape(), Model.onScreen(root.m, view.screen)) : null;
            if (box && Model.inside(point, box))
                return {
                    kind: "waiting"
                };
        }
        return Model.hit(root.desk, root.views, point, root.carry, root.m);
    }

    // Lifts window `address` with the pointer at `point`, holding it where the pointer took it.
    function liftWindow(address: string, point: point): void {
        const window = root.desk.windows[address];
        if (!window)
            return;
        const key = window.space;
        const box = Model.worldBox(root.views, {
            kind: "space",
            space: key
        });
        const rect = root.tiles[key]?.[address] ?? window.rect;
        const group = Model.groupOfKey(root.desk, key);
        const carry = {
            kind: "window",
            id: address,
            from: key,
            fromIndex: group.keys.indexOf(key),
            target: null,
            scale: box.s,
            // Where it was taken, a share of its width and of its height.
            grab: {
                x: Model.shareOf(point.x - box.x - rect.x * box.s, rect.w * box.s),
                y: Model.shareOf(point.y - box.y - rect.y * box.s, rect.h * box.s)
            }
        };
        carry.own = Model.ownOf(root.desk, carry, box.s, root.m);
        root.lift(carry, point);
    }

    // Lifts workspace `key` with the pointer at `point`.
    function liftSpace(key: string, point: point): void {
        const box = Model.worldBox(root.views, {
            kind: "space",
            space: key
        });
        const group = Model.groupOfKey(root.desk, key);
        if (!box || !group)
            return;
        const carry = {
            kind: "space",
            id: key,
            from: group.block,
            fromIndex: group.keys.indexOf(key),
            target: null,
            scale: box.s,
            grab: {
                x: (point.x - box.x) / box.w,
                y: (point.y - box.y) / box.h
            }
        };
        carry.own = Model.ownOf(root.desk, carry, box.s, root.m);
        root.lift(carry, point);
    }

    function lift(carry: var, point: point): void {
        root.moving("lift", carry.id);
        root.landing = null;
        root.pointer = point;
        root.carry = carry;
        if (carry.kind === "space")
            root.zones = Model.zonesOf(root.desk, carry, root.m);
        root.moveTo(point);
    }

    // The pointer at `point` with something carried: its target found again, and when it changes,
    // everything it moves glides there.
    function moveTo(point: point): void {
        const carry = root.carry;
        if (!carry)
            return;
        root.pointer = point;
        const view = Model.viewUnder(root.views, point);
        const inReach = view !== null && Model.overBin(view, point, Model.onScreen(root.m, view.screen));
        let target;
        if (inReach)
            target = {
                kind: "bin",
                screen: view.screen.name
            };
        else if (carry.kind === "window")
            target = Model.windowTarget(root.desk, root.views, point, carry, root.m);
        else
            target = Model.spaceTarget(root.desk, root.views, point, carry, root.zones, root.m);
        if (inReach !== root.binning) {
            root.binning = inReach;
            // What waits in the slot, covered, has its time stand still where it stood; uncovered,
            // it runs again from full.
            if (root.pending) {
                root.pending = Object.assign({}, root.pending, {
                    covered: inReach,
                    left: inReach ? root.pending.left ?? 1 : 1
                });
                if (inReach)
                    undo.stop();
                else
                    undo.restart();
            }
        }
        if (JSON.stringify(target) === JSON.stringify(carry.target))
            return;
        root.moving("retarget", carry.id);
        root.carry = Object.assign({}, carry, {
            target
        });
        if (carry.kind === "space")
            root.zones = Model.zonesOf(root.desk, root.carry, root.m);
    }

    // Lets go of what is carried: onto its target, into the delete slot, or, given up (`cancel`, or
    // no target), back where it was.
    function drop(cancel: bool): void {
        const carry = root.carry;
        if (!carry)
            return;
        root.binning = false;
        if (!cancel && carry.target?.kind === "bin") {
            root.putInSlot(carry);
            return;
        }
        const placed = carry.kind === "window" && carry.target?.kind === "space" ? root.placedRect(carry, root.views, root.pointer, root.desk) : null;
        // A workspace waiting to be deleted still holds its id in Hyprland, so any move is made
        // once it is gone, on the ids Hyprland then gives.
        if (!cancel && root.pending?.kind === "space" && Model.callOf(root.desk, carry, placed, root.m))
            root.confirmPending();
        const call = cancel ? null : Model.callOf(root.desk, carry, placed, root.m);
        if (call && root.reading && !root.unheld)
            root.unheld = {
                desk: root.desk,
                pending: root.pending
            };
        // Held for a delete under way, a drop keeps what it carried, the target that was lit, named
        // by Hyprland's keys alone (a key a held drop drew is only a guess), and where the pointer
        // let go: on the desk Hyprland gives after it, it lands on that target.
        const held = call && root.reading ? {
            kind: carry.kind,
            id: carry.id,
            grab: carry.grab,
            // A copy: the property itself goes on with the pointer.
            point: Qt.point(root.pointer.x, root.pointer.y),
            placed,
            lit: Model.litOf(root.desk, carry, carry.target, root.inSpace(carry, root.views, root.pointer), root.hyprlandHas)
        } : null;
        const next = cancel ? null : Model.applied(root.desk, carry, placed, root.m);
        root.moving("land", carry.id);
        root.landing = {
            kind: carry.kind,
            id: carry.id
        };
        root.carry = null;
        root.zones = [];
        if (next)
            root.desk = next;
        if (root.pending?.covered) {
            root.pending = Object.assign({}, root.pending, {
                covered: false,
                left: 1,
                started: Date.now()
            });
            undo.restart();
        }
        if (held) {
            // Drawn where it lands now, asked for once the delete under way has been answered.
            root.afterReads = root.afterReads.concat([(desk, read) => root.dropOn(desk, held, read)]);
            root.readIfDone();
        } else if (call) {
            root.ask(call, carry, root.desk);
        }
        if (root.stale || call)
            settle.restart();
    }

    // A drop that waited for a delete, on `desk` as it stands after the read (`read`, Hyprland's
    // desk the read gave): onto the target that was lit when Hyprland still has it. A lit
    // workspace Hyprland no longer has, or the thing waiting in the slot, and it glides back where
    // it is and nothing is asked; another target gone, onto what is under the place the pointer
    // let go, by the hit test a drop in hand takes, and with nothing there, home. The desk as it
    // leaves it.
    function dropOn(desk: var, held: var, read: var): var {
        if (!desk)
            return desk;
        const pending = root.pending?.kind === "space" ? root.pending : null;
        // Hyprland's groups still hold what waits in the slot, so a place is counted as it counts.
        const hyprland = pending ? Model.restore(desk, pending.taken) : desk;
        const carry = Model.carryOn(hyprland, held);
        if (!carry)
            return desk;
        // Drawn where the person sees it; null when it rides a workspace that waits in the slot.
        const seen = Model.carryOn(desk, held);
        // A workspace put in the slot since is to be deleted: its earlier move is dropped.
        if (!seen && held.kind === "space")
            return desk;
        let lit = held.lit;
        let placed = held.placed;
        // A workspace Hyprland had, gone since, is not stood in for by whatever moved into its
        // place: the drop goes home. The point stands for the other targets.
        const gone = !Model.litOn(hyprland, carry, lit, root.m);
        if (gone && (lit.kind === "space" && lit.space !== null || !seen)) {
            lit = null;
        } else if (gone) {
            const hit = Model.targetOn(desk, seen, held.point, root.m);
            const views = Model.viewsOf(desk, seen, root.m);
            const again = Object.assign({}, seen, {
                target: hit
            });
            lit = hit ? Model.litOf(desk, seen, hit, root.inSpace(again, views, held.point), key => !!read?.spaces[key]) : null;
            placed = hit?.kind === "space" && seen.kind === "window" ? root.placedRect(again, views, held.point, desk) : null;
        }
        const target = lit ? Model.litOn(hyprland, carry, lit, root.m) : null;
        const aimed = Object.assign({}, carry, {
            target
        });
        const into = target?.kind === "space" && target.space === pending?.id;
        const call = target && !into ? Model.callOf(hyprland, aimed, placed, root.m) : null;
        if (!call) {
            root.moving("land", held.id);
            root.landing = {
                kind: held.kind,
                id: held.id
            };
            return desk;
        }
        root.ask(call, aimed, hyprland);
        // Off the grid, it is drawn where Hyprland puts it at the next read.
        if (!seen)
            return desk;
        const shown = Model.litOn(desk, seen, lit, root.m);
        return shown ? Model.applied(desk, Object.assign({}, seen, {
            target: shown
        }), placed, root.m) ?? desk : desk;
    }

    // Whether Hyprland's own desk, as it stood before the first drop held for the read, has the
    // workspace `key`, or had it waiting in the slot.
    function hyprlandHas(key: string): bool {
        const hyprland = root.unheld;
        return !!hyprland && (Model.groupOfKey(hyprland.desk, key) !== null || hyprland.pending?.kind === "space" && hyprland.pending.id === key);
    }

    // Where `point` lies on the desktop of the workspace `carry` targets in `views`, in its own
    // pixels; null off a workspace.
    function inSpace(carry: var, views: var, point: point): var {
        const box = carry.target?.kind === "space" ? Model.worldBox(views, carry.target) : null;
        return box ? {
            x: (point.x - box.x) / box.s,
            y: (point.y - box.y) / box.s
        } : null;
    }

    // Where a carried floating window let go on a workspace with the pointer at `point` floats:
    // where it was drawn, on that workspace's desktop as `views` draw it; null for a tiled one,
    // which tiles.
    function placedRect(carry: var, views: var, point: point, desk: var): var {
        const window = desk.windows[carry.id];
        if (!window?.floating)
            return null;
        const box = Model.worldBox(views, carry.target);
        if (!box)
            return null;
        const w = window.rect.w;
        const h = window.rect.h;
        const s = box.s;
        return {
            x: Math.round((point.x - box.x) / s - carry.grab.x * w),
            y: Math.round((point.y - box.y) / s - carry.grab.y * h),
            w,
            h
        };
    }

    // What letting go asks of Hyprland on `desk`, by the calls the bar and the binds make.
    function ask(call: var, carry: var, desk: var): void {
        const monitorOf = root.monitorOf;
        const groupScreen = block => Model.groupOfBlock(desk, block)?.on ?? desk.focused;
        if (call.call === "window")
            Hypr.moveWindowTo(call.address, call.id, call.beside ?? "", call.side ?? "", call.x === undefined ? null : Qt.point(call.x, call.y));
        else if (call.call === "windowBetween")
            Hypr.moveWindowBetween(monitorOf(groupScreen(call.block)), call.address, call.block, call.index);
        else if (call.call === "windowAfter")
            Hypr.moveWindowAfter(monitorOf(groupScreen(call.block)), call.address, call.block);
        // A workspace is found among the groups of the screen it is on, as the bar finds one.
        else if (call.call === "carry")
            Hypr.carry(monitorOf(groupScreen(carry.from)), call.id, call.block, call.index);
        else if (call.call === "toGroup")
            Hypr.moveToGroup(monitorOf(groupScreen(carry.from)), call.id, call.block);
    }

    // ── The delete slot ──

    // The shape the slot takes for what waits in it, a width over a height; null empty.
    function pendingShape(): var {
        const own = root.pending?.own ?? null;
        return own ? own.w / own.h : null;
    }

    // What is carried let go in the slot: out of the desk, waiting out `duration.undo` before it is
    // deleted. What waited there before is deleted now.
    function putInSlot(carry: var): void {
        root.confirmPending();
        const what = carry.kind === "window" ? {
            window: carry.id
        } : {
            space: carry.id
        };
        const before = root.desk;
        const taken = Model.take(before, what, root.m);
        // What its delete closes is what Hyprland has on it, never what a held drop drew there: a
        // workspace only such a drop made has no id of Hyprland's to delete by.
        if (carry.kind === "space" && root.unheld) {
            const hyprland = root.unheld.desk;
            taken.taken = Object.assign({}, taken.taken, {
                windows: taken.taken.windows.filter(address => hyprland.windows[address]?.space === carry.id),
                unknown: Model.groupOfKey(hyprland, carry.id) === null || Model.idOf(hyprland, carry.id) !== taken.taken.id
            });
        }
        root.moving("land", carry.id);
        root.pending = {
            kind: carry.kind,
            id: carry.id,
            taken: taken.taken,
            screen: carry.target.screen,
            origin: Model.screenOfKey(before, carry.kind === "window" ? before.windows[carry.id].space : carry.id)?.name ?? carry.target.screen,
            own: carry.own,
            scale: carry.scale,
            covered: false,
            started: Date.now()
        };
        root.carry = null;
        root.zones = [];
        root.landing = {
            kind: carry.kind,
            id: carry.id
        };
        root.desk = taken.desk;
        undo.restart();
        if (root.stale)
            settle.restart();
    }

    // The time up, or the Overview closing: what waits in the slot is deleted.
    function confirmPending(): void {
        const was = root.pending;
        if (!was)
            return;
        undo.stop();
        // Binned before it stops waiting, so it is never neither for a moment and shrinks where it
        // is drawn, in the slot.
        // Covered, it stays out of sight as it goes.
        root.binned = {
            kind: was.kind,
            id: was.id,
            covered: was.covered === true
        };
        root.pending = null;
        binning.restart();
        const call = Model.deleteCall(was.taken, root.whereNow());
        if (!call) {
            settle.restart();
            return;
        }
        const sent = root.answerNow();
        if (call.call === "close") {
            for (const address of call.addresses)
                Hypr.closeWindow(address);
        } else {
            Hypr.deleteWorkspace(root.monitorOf(call.screen), call.id);
        }
        // How Hyprland numbers the workspaces after it, and whether every window closes, is read
        // from it, never worked out: nothing more is asked until then. A workspace's delete is
        // answered once Hyprland's workspaces and windows stand otherwise than when it was sent and
        // have stood still since, which an empty one's needs as much as one with windows.
        root.reading = {
            addresses: call.call === "close" ? call.addresses : was.taken.windows,
            until: Date.now() + K.Tokens.duration.slow,
            deleted: call.call === "delete",
            sent,
            last: sent
        };
        reader.restart();
    }

    // Hyprland's workspaces and where each window is, as one string to tell its answer by.
    function answerNow(): string {
        const ids = root.given ? root.given.workspaces.map(each => each.id) : Hyprland.workspaces.values.filter(each => each.id > 0).map(each => each.id);
        return JSON.stringify([ids.slice().sort((a, b) => a - b), root.whereNow()]);
    }

    // The workspace each window is on now, by its address (`Model.whereOf`): Hyprland's, or a
    // shot's.
    function whereNow(): var {
        if (root.given)
            return Model.whereOf(root.given.windows.map(each => ({
                            address: each.address,
                            workspace: each.space,
                            pinned: each.pinned,
                            hidden: each.hidden
                        })));
        return Model.whereOf(Hyprland.toplevels.values.map(each => ({
                        address: each.address,
                        workspace: each.workspace?.id ?? 0,
                        pinned: each.lastIpcObject?.pinned,
                        hidden: each.lastIpcObject?.hidden,
                        mapped: each.lastIpcObject?.mapped
                    })));
    }

    // A thing deleted from the slot, shrinking out of sight over `medium` before it leaves the
    // desk.
    property var binned: null

    Timer {
        id: binning

        interval: K.Tokens.duration.medium
        // Only what no read has since found alive leaves: a key back in a group stays, and a
        // window still on a workspace; then Hyprland is read again, so one that refused to close
        // comes back.
        onTriggered: {
            const was = root.binned;
            root.binned = null;
            if (!was || !root.desk)
                return;
            const next = Model.copyOf(root.desk);
            if (was.kind === "space") {
                if (Model.groupOfKey(next, was.id) === null && next.spaces[was.id]) {
                    for (const address of next.spaces[was.id].windows) {
                        if (next.windows[address]?.space === was.id)
                            delete next.windows[address];
                    }
                    delete next.spaces[was.id];
                }
            } else if (!Object.keys(next.spaces).some(key => next.spaces[key].windows.includes(was.id))) {
                delete next.windows[was.id];
            }
            root.desk = next;
            settle.restart();
        }
    }

    // The thing waiting taken back out with the pointer at `point`: back in the desk and carried
    // again, its timer gone.
    function pickUp(point: point): void {
        const was = root.pending;
        if (!was)
            return;
        undo.stop();
        root.pending = null;
        root.desk = Model.restore(root.desk, was.taken);
        if (was.kind === "window")
            root.liftWindow(was.id, point);
        else
            root.liftSpace(was.id, point);
        if (root.carry)
            root.carry = Object.assign({}, root.carry, {
                // Held by its middle as it leaves the slot.
                grab: ({ x: 0.5, y: 0.5 }),
                own: was.own
            });
        root.moveTo(point);
    }

    Timer {
        id: undo

        interval: K.Tokens.duration.undo
        onTriggered: root.confirmPending()
    }

    // ── The pointer ──

    // A press not yet a drag: `{ at, on, right }`.
    property var press: null

    // A second button pressed while one is held changes nothing: the first press goes on.
    function pressAt(point: point, right: bool): void {
        if (!root.open || root.carry || root.press)
            return;
        root.press = {
            at: point,
            on: root.hitAt(point),
            right
        };
    }

    function dragTo(point: point): void {
        const press = root.press;
        if (!press)
            return;
        if (!root.carry) {
            if (Math.hypot(point.x - press.at.x, point.y - press.at.y) < K.Tokens.space.s8)
                return;
            const on = press.on;
            if (on.kind === "waiting") {
                root.pickUp(press.at);
            } else if (press.right && (on.kind === "window" || on.kind === "space")) {
                root.liftSpace(on.kind === "window" ? on.space : on.id, press.at);
                root.learn("space");
            } else if (!press.right && on.kind === "window") {
                root.liftWindow(on.id, press.at);
                root.learn("window");
            } else {
                return;
            }
            root.keyed = false;
        }
        root.moveTo(point);
    }

    // The button let go, `right` or not: only the one that pressed ends the press.
    function releaseAt(point: point, right: bool): void {
        const press = root.press;
        if (!press || press.right !== right)
            return;
        root.press = null;
        if (root.carry) {
            root.drop(false);
            root.tipGone = root.learned.length === 2;
            return;
        }
        if (press.right || press.on.kind === "waiting")
            return;
        if (press.on.kind === "window")
            root.hide(press.on.space, press.on.id, null);
        else if (press.on.kind === "space")
            root.hide(press.on.id, "", null);
        else if (press.on.kind === "plus")
            root.newSpace(press.on.group);
        else
            root.hide("", "", null);
    }

    // A press on a group's slot: a new workspace after its last, and the Overview closes into it,
    // its id read once what waited in the slot is deleted.
    function newSpace(block: int): void {
        if (!Model.groupOfBlock(root.desk, block))
            return;
        root.hide("", "", desk => {
            const group = desk ? Model.groupOfBlock(desk, block) : null;
            const id = group ? Model.nextPlace(block, group.places) : 0;
            if (id > 0)
                Hypr.focusOn(root.monitorOf(group.on), id);
        });
    }

    function learn(drag: string): void {
        if (root.learned.includes(drag))
            return;
        root.learned = root.learned.concat([drag]);
        if (root.given === null)
            ShellState.overviewLearned = root.learned;
    }

    // ── The keyboard ──

    // A key pressed while open; true when the Overview took it.
    function key(name: string, shift: bool): bool {
        if (name === "Escape") {
            if (root.carry) {
                root.press = null;
                root.drop(true);
            } else {
                root.hide("", "", null);
            }
            return true;
        }
        if (root.carry)
            return false;
        if (name === "W") {
            root.hide("", "", null);
            return true;
        }
        const arrows = {
            Left: "left",
            Right: "right",
            Up: "up",
            Down: "down"
        };
        if (arrows[name]) {
            if (root.selected === "")
                root.selected = root.desk.shown[root.desk.focused] ?? "";
            if (shift) {
                root.keyed = true;
                root.carryByKey(arrows[name]);
                return true;
            }
            if (root.keyed && root.selected !== "")
                root.selected = Model.neighbour(root.views, root.selected, arrows[name]) ?? root.selected;
            root.keyed = true;
            return true;
        }
        if (name === "Return" && root.selected !== "") {
            root.hide(root.selected, "", null);
            return true;
        }
        return false;
    }

    // Shift and an arrow: the selected workspace's focused window goes to the next workspace that
    // way, flying there as a drop does.
    function carryByKey(direction: string): void {
        const from = root.desk.spaces[root.selected];
        const to = Model.neighbour(root.views, root.selected, direction);
        const address = from?.focused ?? null;
        if (!from || !to || !address)
            return;
        const box = Model.worldBox(root.views, {
            kind: "space",
            space: from.key
        });
        const rect = root.tiles[from.key]?.[address];
        if (!box || !rect)
            return;
        root.liftWindow(address, Qt.point(box.x + (rect.x + rect.w / 2) * box.s, box.y + (rect.y + rect.h / 2) * box.s));
        root.carry = Object.assign({}, root.carry, {
            target: {
                kind: "space",
                space: to
            }
        });
        // Held by its middle over the same place on the workspace it goes to, so a floating one
        // floats there where it floated here.
        const there = Model.worldBox(root.views, root.carry.target);
        if (there)
            root.pointer = Qt.point(there.x + (rect.x + rect.w * root.carry.grab.x) * there.s, there.y + (rect.y + rect.h * root.carry.grab.y) * there.s);
        root.drop(false);
        root.selected = to;
    }

    // ── Poses ──

    // A carried thing's box in the world, `{ x, y, w, h, s }`, `s` the scale its contents are drawn
    // at: sitting in the place its target offers, else held under the pointer at its own size.
    function carriedBox(): var {
        const carry = root.carry;
        if (!carry)
            return null;
        const target = carry.target;
        if (target?.kind === "bin") {
            const view = Model.viewOf(root.views, target.screen);
            const m = Model.onScreen(root.m, view.screen);
            const slot = Model.slotBox(view, carry.own.w / carry.own.h, m);
            const fit = Model.inSlot(slot, carry.own, m);
            return {
                x: fit.x,
                y: fit.y,
                w: carry.own.w * fit.k,
                h: carry.own.h * fit.k,
                s: carry.own.s * fit.k
            };
        }
        if (carry.kind === "window" && !root.desk.windows[carry.id]?.floating) {
            if (target?.kind === "space") {
                const box = Model.worldBox(root.views, target);
                const rect = root.tiles[target.space]?.[carry.id];
                if (box && rect)
                    return {
                        x: box.x + rect.x * box.s,
                        y: box.y + rect.y * box.s,
                        w: rect.w * box.s,
                        h: rect.h * box.s,
                        s: box.s
                    };
            }
            if (target?.kind === "plus") {
                const box = Model.worldBox(root.views, target);
                const screen = Model.screenNamed(root.desk, Model.groupOfBlock(root.desk, target.group)?.on ?? "");
                if (box && screen) {
                    const room = Model.tilingArea(screen.width, screen.height, root.m);
                    return {
                        x: box.x + room.x * box.s,
                        y: box.y + room.y * box.s,
                        w: room.w * box.s,
                        h: room.h * box.s,
                        s: box.s
                    };
                }
            }
        }
        // A workspace snaps into the room it proposes, or the slot of the group it would join,
        // fitted at its own shape and centred there.
        if (carry.kind === "space" && (target?.kind === "between" || target?.kind === "plus")) {
            const box = target.kind === "between" ? Model.roomBox(root.views, target.group) : Model.worldBox(root.views, target);
            if (box) {
                const k = Math.min(box.w / carry.own.w, box.h / carry.own.h);
                const w = carry.own.w * k;
                const h = carry.own.h * k;
                return {
                    x: box.x + (box.w - w) / 2,
                    y: box.y + (box.h - h) / 2,
                    w,
                    h,
                    s: carry.own.s * k
                };
            }
        }
        if (carry.kind === "window" && target?.kind === "space") {
            const box = Model.worldBox(root.views, target);
            const window = root.desk.windows[carry.id];
            if (box && window) {
                const w = window.rect.w * box.s;
                const h = window.rect.h * box.s;
                return {
                    x: root.pointer.x - carry.grab.x * w,
                    y: root.pointer.y - carry.grab.y * h,
                    w,
                    h,
                    s: box.s
                };
            }
        }
        return {
            x: root.pointer.x - carry.grab.x * carry.own.w,
            y: root.pointer.y - carry.grab.y * carry.own.h,
            w: carry.own.w,
            h: carry.own.h,
            s: carry.own.s
        };
    }

    // What waits in the slot, its box in the world.
    function waitingBox(): var {
        const was = root.pending;
        if (!was)
            return null;
        const view = Model.viewOf(root.views, was.screen);
        if (!view)
            return null;
        const m = Model.onScreen(root.m, view.screen);
        const slot = Model.slotBox(view, was.own.w / was.own.h, m);
        const fit = Model.inSlot(slot, was.own, m);
        return {
            x: fit.x,
            y: fit.y,
            w: was.own.w * fit.k,
            h: was.own.h * fit.k,
            s: was.own.s * fit.k
        };
    }

    // The windows on what waits in the slot or is carried, drawn with it.
    function ridesWith(address: string): string {
        const window = root.desk?.windows[address];
        if (!window)
            return "";
        if (root.carry?.kind === "space" && root.carry.id === window.space)
            return "carried";
        if (root.pending?.kind === "space" && root.pending.id === window.space)
            return "waiting";
        return "";
    }
}
