import QtQuick
import Quickshell
import Quickshell.Hyprland
import KubaOS.Components as K
import qs.services
import qs.modules.overview
import "facts.js" as Facts

// The power menu, "Leaving the room": a card `size.gap` above the middle of the screen's bottom
// edge, holding a line saying what the action the keyboard is on does, its facts as chips, and
// five tiles, Lock, Suspend, Log out, Restart and Shut down; the action the keyboard is on plays
// out on the desktop behind it first (`room`, `PowerRoom.qml`). Lock and Suspend act at once; Log
// out, Restart and Shut down are held for `duration.hold`, and let go early they act not at all.
// The action that runs is always the tile held, once. Held to the end while apps won't quit
// (logind's blocking locks, read again as the hold starts and waited for as it ends), the card asks
// first: those apps, each with Show, and Quit anyway, held, which runs the held action past their
// locks. The action runs once its move has played: the room gone dark (the sign going out, for
// Restart and Shut down), or the lock's look settled for Lock.
//
// Keys: ← → or Tab and Shift+Tab move along the tiles, round; L and S act at once, O, R and D are
// held; Enter or Space is the tile's own; Esc closes it, or in the blocker goes back to the tiles.
// The letters are the actions' own (L is Lock), so only the arrows and Tab move. The pointer over
// a tile puts the keyboard there. Gone dark for a suspend or a log out, a fresh key or a press
// anywhere brings the desktop back; a key still repeating from the hold does not. A restart or shut
// down once sent keeps the dark, whatever is pressed, until it is refused, or until a minute after
// the system took it the machine is still up (`Session.going`); then the desktop comes back by
// itself. However the menu goes, the desktop is left as it was.
K.Sheet {
    id: root

    required property PowerRoom room

    readonly property var actions: [
        {
            icon: "lock",
            name: "Lock",
            key: "L",
            held: false
        },
        {
            icon: "bedtime",
            name: "Suspend",
            key: "S",
            held: false
        },
        {
            icon: "logout",
            name: "Log out",
            key: "O",
            held: true
        },
        {
            icon: "restart_alt",
            name: "Restart",
            key: "R",
            held: true
        },
        {
            icon: "power_settings_new",
            name: "Shut down",
            key: "D",
            held: true
        }
    ]
    readonly property int lockAt: 0
    readonly property int suspendAt: 1
    readonly property int logoutAt: 2
    readonly property int restartAt: 3
    // The tile the keyboard is on.
    property int current: 0
    // The tile whose action plays on the desktop, or -1: none as the menu opens, until the keyboard
    // or the pointer moves.
    property int looked: -1
    // The tile a key holds down, or -1, and that key: its scan code and its key, which a modifier
    // pressed during the hold doesn't change.
    property int keyHeld: -1
    property int heldCode: 0
    property int heldKey: 0
    // The tile being held, by the pointer or a key, or -1.
    property int holding: -1
    // Whether the keyboard has moved since the menu opened: its tooltip shows from then.
    property bool keyed: false
    // The held action held to the end, which is what runs: through the blocker and Quit anyway
    // too, whatever the keyboard does meanwhile. -1 until one is.
    property int chosen: -1
    // Held to the end while the apps that won't quit were still being read: it goes on once they are.
    property bool waiting: false
    // The apps that won't quit are up in the card, for the chosen action.
    property bool blocked: false
    // An action is under way: its move is playing, or the room has gone dark.
    property bool acting: false
    // Nothing more is taken: this menu's action is under way, or a restart or shut down is, from
    // whichever screen's menu, until it is refused.
    readonly property bool busy: root.acting || Session.going !== ""
    // The room has gone dark and stays so until the machine goes or a key brings it back.
    property bool dark: false
    // The chosen action runs past the apps' locks: Quit anyway.
    property bool anyway: false
    // Lock asked for from the menu: the room stands at the look until the lock covers the screen.
    property bool locking: false

    // A held action that met locks that couldn't be read, read again once.
    property bool retried: false
    // The locks couldn't be read for the action held: back on the tiles, the line says so until
    // the person moves on or holds again.
    property bool unchecked: false
    // The apps that won't quit, as read: none while they can't be read, but the blocker keeps the
    // last list through a read that fails.
    readonly property var blocking: Inhibitors.known || root.blocked ? Inhibitors.blocking : []
    // Hyprland's windows, `{ address, pid, focus, app }`, for Show: on every workspace and screen.
    readonly property var everyWindow: Hyprland.toplevels.values.map(each => ({
                address: each.address,
                pid: each.lastIpcObject?.pid ?? 0,
                focus: each.lastIpcObject?.focusHistoryID ?? Infinity,
                app: each.lastIpcObject?.class ?? ""
            }))
    // The apps that won't quit, each with the window Show brings forward where it has one
    // (`address`, or empty) and its icon where its desktop entry names one (`source`).
    readonly property var blockers: root.blocking.map(each => {
        const address = Facts.windowOf(each, root.everyWindow);
        const window = root.everyWindow.find(w => w.address === address);
        return Object.assign({}, each, {
            address: address,
            source: root.iconOf(window?.app || each.who)
        });
    })
    readonly property var known: ({
            uptime: Session.uptime,
            battery: Battery.available ? {
                percentage: Battery.percentage,
                icon: Battery.icon,
                asleep: SleepDrain.said
            } : null,
            windows: Hyprland.toplevels.values.length,
            waiting: Updates.restartWaits,
            start: Session.startSeconds,
            blocking: root.blocking
        })

    // The tiles side by side, `space.s8` apart.
    readonly property real tilesWidth: (K.Tokens.size.power_tile + K.Tokens.space.s8) * root.actions.length - K.Tokens.space.s8

    edge: "bottom"
    contentWidth: root.tilesWidth + K.Tokens.space.s16 * 2
    contentHeight: card.implicitHeight
    showing: root.room.n.sheet
    // The card's glass blurs the room it lies over, drawn in its own window.
    behind: root.room.active ? root.room : null
    // HAZARD: keep the size unanimated as it opens. A layout arranges itself only once it is shown,
    // so the first opening learns the card's height as it starts, and animating it grows the card
    // while it fades in. Once open, it settles into the blocker's height over `medium`.
    // design-allow(size): a progress, the opening done, not a size.
    animateSize: root.progress >= 1
    onOpened: {
        root.current = 0;
        root.looked = -1;
        root.keyHeld = -1;
        root.holding = -1;
        root.keyed = false;
        root.chosen = -1;
        root.waiting = false;
        root.retried = false;
        root.unchecked = false;
        root.blocked = false;
        root.acting = false;
        root.dark = false;
        root.anyway = false;
        root.locking = false;
        // A restart or shut down under way takes no other (`busy`): opened over its dark, the
        // dark stays.
        if (Session.going !== "" && root.room.active && root.room.n.black > 0) {
            root.dark = true;
            keys.forceActiveFocus();
            return;
        }
        Session.readUptime();
        Session.readStart();
        Updates.readWaiting();
        Inhibitors.refresh();
        root.room.blocking = Qt.binding(() => root.blocking);
        root.room.open();
        keys.forceActiveFocus();
    }
    onShownChanged: {
        if (root.shown)
            return;
        lockWait.stop();
        rereading.stop();
        root.waiting = false;
        root.keyHeld = -1;
        root.blocked = false;
        // Closed in the dark of a restart or shut down under way, the dark stays: nothing cancels
        // it. Closed for the lock, the room stands at the look until the lock covers it.
        if (root.dark && Session.going === "")
            root.room.reveal();
        else if (!root.dark && !Session.locked && !root.locking)
            root.room.close(root.looked);
        root.dark = false;
    }

    // The icon of the app named `app` (its window's class, or the name its lock gives), as its
    // desktop entry names it, or empty: its initial stands in. Read again once the entries are
    // scanned, which finishes seconds after the shell starts.
    function iconOf(app: string): string {
        if (DesktopEntries.applications.values.length === 0)
            return "";
        const icon = DesktopEntries.heuristicLookup(app)?.icon ?? "";
        return icon === "" ? "" : icon.startsWith("/") ? `file://${icon}` : Quickshell.iconPath(icon, true);
    }

    // What the line says: the action, or while it is held, that it is going, or the apps it waits on.
    readonly property string said: {
        if (root.blocked)
            return Facts.waitingOn(root.blocking.length);
        if (root.holding === root.current && root.actions[root.current].held)
            return Facts.holding(root.current);
        if (root.unchecked)
            return Facts.unchecked();
        if (Session.going !== "")
            return Facts.underWay(Session.going);
        return Facts.lead(root.current, root.known);
    }

    // Plays the action at `index` on the desktop, coming from the one played before. Closed, the
    // room plays its closing, which nothing replaces.
    function look(index: int): void {
        if (!root.shown || root.looked === index)
            return;
        root.room.look(index, root.looked);
        root.looked = index;
    }

    // Moves the keyboard `by` tiles along, round: the tile it lands on plays its look.
    function step(by: int): void {
        if (root.holding >= 0 || root.busy || root.blocked)
            return;
        const n = root.actions.length;
        root.keyed = true;
        root.current = (root.current + by + n) % n;
    }

    // The tile `index` acted on from the keyboard: at once, or held while its key is down.
    function press(index: int, event: KeyEvent): void {
        if (root.busy || root.blocked)
            return;
        const played = root.looked === index;
        root.keyed = true;
        if (root.actions[index].held) {
            root.current = index;
            root.heldCode = event.nativeScanCode;
            root.heldKey = event.key;
            root.keyHeld = index;
        } else {
            root.act(index, played);
            root.current = index;
        }
    }

    // Lock or Suspend, from a press: Lock's look plays first when it wasn't already on the desktop
    // (`played`).
    function act(index: int, played: bool): void {
        if (root.busy || !root.shown)
            return;
        root.acting = true;
        if (index === root.lockAt) {
            if (played) {
                root.lockNow();
            } else {
                root.look(root.lockAt);
                lockWait.start();
            }
            return;
        }
        root.dark = true;
        root.room.suspend();
    }

    function lockNow(): void {
        root.locking = true;
        Session.lockFrom(root.room.screen.name, root.room.lockLook());
    }

    // A held action held to the end: it is the one that runs. The apps that won't quit first, if
    // any, once they are read.
    function commit(index: int): void {
        if (!root.shown || root.busy || root.blocked || root.waiting)
            return;
        root.chosen = index;
        if (Inhibitors.reading) {
            root.waiting = true;
            return;
        }
        root.decide();
    }

    // The chosen action, now that what holds it is read: asks first, or goes. Locks that couldn't
    // be read are read once more; still not read, nothing goes and the tiles come back.
    // What follows is set before `waiting` clears: a tile pressed during the wait takes no hold
    // in between.
    function decide(): void {
        if (!root.shown || root.chosen < 0) {
            root.waiting = false;
            return;
        }
        if (!Inhibitors.known) {
            if (!root.retried) {
                root.retried = true;
                root.waiting = true;
                Inhibitors.refresh();
                return;
            }
            root.retried = false;
            root.unchecked = true;
            root.holding = -1;
            root.room.letGo(root.chosen);
            root.chosen = -1;
            root.waiting = false;
            return;
        }
        root.retried = false;
        if (root.blocking.length > 0) {
            root.blocked = true;
            root.waiting = false;
            root.room.letGo(root.chosen);
            root.room.block();
            blockerFocus.start();
            rereading.start();
            return;
        }
        root.proceed(false);
        root.waiting = false;
    }

    // The chosen action, past the apps' locks when `anyway`: the room goes dark, and the action runs
    // once it has.
    function proceed(anyway: bool): void {
        if (!root.shown || root.busy || root.chosen < 0)
            return;
        rereading.stop();
        root.blocked = false;
        root.anyway = anyway;
        root.acting = true;
        root.dark = true;
        keys.forceActiveFocus();
        if (root.chosen === root.logoutAt)
            root.room.logOut();
        else
            root.room.goDown();
    }

    // Back from the blocker to the tiles, the look playing again.
    function unblock(): void {
        if (!root.blocked)
            return;
        rereading.stop();
        root.blocked = false;
        root.room.letGo(root.chosen);
        root.chosen = -1;
        keys.forceActiveFocus();
    }

    // The window at `address` of an app that won't quit, brought forward: the menu closes. Over the
    // Overview, which would hide it and under which Hyprland focuses nothing, the Overview closes
    // onto it.
    function show(address: string): void {
        Panels.close();
        if (Overview.open) {
            Overview.hide("", address, null);
            return;
        }
        Hyprland.dispatch(Hyprland.usingLua ? `hl.dsp.focus({ window = "address:0x${address}" })` : `focuswindow address:0x${address}`);
    }

    // The room goes from over the lock, unseen.
    function standDown(): void {
        root.locking = false;
        root.room.standDown();
    }

    // The keyboard onto a tile plays its action; the pointer too.
    onCurrentChanged: {
        root.unchecked = false;
        if (root.shown && root.keyed && !root.busy && !root.blocked)
            root.look(root.current);
    }

    Connections {
        target: root.room

        function onFinished(name: string): void {
            if (!root.shown)
                return;
            if (name === "suspending")
                Session.suspend();
            else if (name === "loggingOut")
                Session.logout();
            else if (name === "goingDown")
                (root.chosen === root.restartAt ? Session.reboot : Session.poweroff)(root.anyway);
        }
    }

    Connections {
        target: Session

        // Locked under it (Lock, or the lid shut from the dark after Suspend): the menu goes, and
        // the room stands where it is until the lock covers the screen, at most a `long`, so the
        // desktop never shows between; then it goes, unseen, and the desktop is as it was once
        // unlocked. Unlocked first, it goes at once.
        function onLockedChanged(): void {
            if (!root.room.active)
                return;
            if (!Session.locked) {
                lockCovers.stop();
                root.standDown();
                return;
            }
            root.locking = true;
            root.dark = false;
            if (root.shown)
                Panels.close();
            if (Session.secure)
                root.standDown();
            else
                lockCovers.restart();
        }

        function onSecureChanged(): void {
            if (Session.secure && lockCovers.running) {
                lockCovers.stop();
                root.standDown();
            }
        }

        // The restart or shut down under way is over without going (refused, or hung past its
        // limit; a refusal empties it before it is heard): the desktop comes back, the menu
        // closing over it, or the dark it left when it closed lifting.
        function onGoingChanged(): void {
            if (Session.going !== "")
                return;
            if (root.shown && root.dark)
                Panels.close();
            else if (!root.shown && root.room.active && root.room.n.black > 0)
                root.room.reveal();
        }
    }

    // The Overview arriving closed the menu: with nothing under way and the session unlocked, the
    // room goes at once, so the Overview's flight in is seen rather than played behind the room's
    // closing.
    Connections {
        target: Overview

        function onArrivingChanged(): void {
            if (Overview.arriving && root.room.active && Session.going === "" && !Session.locked && !root.locking)
                root.standDown();
        }
    }

    Connections {
        target: Inhibitors

        // The apps that won't quit, read: a hold that ended while they were read goes on, and the
        // blocker goes back to the tiles once none is left; a read that fails changes nothing.
        function onRead(): void {
            if (root.waiting)
                root.decide();
            else if (root.blocked && Inhibitors.known && root.blocking.length === 0)
                root.unblock();
        }
    }

    // The room standing over a lock that doesn't yet cover the screen goes after a `long` anyway.
    Timer {
        id: lockCovers

        interval: K.Tokens.duration.long
        onTriggered: root.standDown()
    }

    // Lock pressed before its look had played: the look plays for a `long`, then it locks.
    Timer {
        id: lockWait

        interval: K.Tokens.duration.long
        onTriggered: root.lockNow()
    }

    // The blocker takes the keyboard on its first Show once it has risen into the card.
    Timer {
        id: blockerFocus

        interval: K.Motion.reduced ? 0 : K.Tokens.duration.medium
        onTriggered: {
            if (root.blocked)
                card.blocker.first.forceActiveFocus();
        }
    }

    // While the blocker asks, the apps are read again every `scene`: one that has quit leaves it.
    Timer {
        id: rereading

        interval: K.Tokens.duration.scene
        repeat: true
        onTriggered: Inhibitors.refresh()
    }

    Item {
        id: keys

        anchors.fill: parent
        focus: true

        // Whether `event` lets go of the key that holds a tile: the same key, whatever modifier
        // went down since. A synthesized event has no scan code; its key says.
        function releases(event: KeyEvent): bool {
            if (root.keyHeld < 0)
                return false;
            return root.heldCode !== 0 ? event.nativeScanCode === root.heldCode : event.key === root.heldKey;
        }

        Keys.onPressed: event => {
            const k = event.key;
            if (root.dark) {
                // The key that finished the hold still repeats: only a fresh press brings the
                // desktop back.
                event.accepted = true;
                if (!event.isAutoRepeat && root.keyHeld < 0 && Session.going === "")
                    Panels.close();
                return;
            }
            // The blocker is rising and hasn't the keyboard yet: only Esc, back to the tiles.
            if (root.blocked) {
                event.accepted = true;
                if (k === Qt.Key_Escape)
                    root.unblock();
                return;
            }
            // Esc closes the menu; while a held action waits on the apps' answer, nothing else moves.
            if (k === Qt.Key_Escape)
                return;
            if (root.waiting) {
                event.accepted = true;
                return;
            }
            event.accepted = true;
            if (k === Qt.Key_Right || k === Qt.Key_Tab) {
                root.step(1);
                return;
            }
            if (k === Qt.Key_Left || k === Qt.Key_Backtab) {
                root.step(-1);
                return;
            }
            if (event.isAutoRepeat || root.keyHeld >= 0 || root.holding >= 0)
                return;
            const lettered = root.actions.findIndex(action => action.key === event.text.toUpperCase());
            if (lettered >= 0 && (event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) === 0)
                root.press(lettered, event);
            else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space)
                root.press(root.current, event);
            else
                event.accepted = false;
        }
        Keys.onReleased: event => {
            if (event.isAutoRepeat || !keys.releases(event))
                return;
            event.accepted = true;
            root.keyHeld = -1;
        }
        onActiveFocusChanged: {
            if (!keys.activeFocus)
                root.keyHeld = -1;
        }
    }

    PowerCard {
        id: card

        width: parent.width
        // Gone dark, the card takes no press: one where it lay brings the desktop back.
        enabled: !root.dark
        actions: root.actions
        current: root.current
        keyHeld: root.keyHeld
        keyed: root.keyed
        blocked: root.blocked
        still: root.blocked || root.busy || root.waiting
        said: root.said
        facts: Facts.facts(root.current, root.known)
        blocking: root.blockers
        rise: root.room.n.rise
        blockerShown: root.room.n.blocker
        onActivated: index => root.act(index, root.looked === index)
        onCommitted: index => root.commit(index)
        onHolding: (index, held) => {
            if (held) {
                // The tile held is the action: the keyboard comes onto it, and the apps that won't
                // quit are read again for its end. Closed, nothing starts.
                if (!root.shown)
                    return;
                root.unchecked = false;
                root.keyed = true;
                root.current = index;
                root.holding = index;
                root.look(index);
                root.room.hold(index);
                Inhibitors.refresh();
            } else if (root.holding === index) {
                root.holding = -1;
                if (root.shown && !root.busy && !root.blocked && !root.waiting)
                    root.room.letGo(index);
            }
        }
        onPointed: index => {
            if (root.shown && root.holding < 0 && !root.busy && !root.blocked && !root.waiting) {
                root.keyed = true;
                root.current = index;
                root.look(index);
            }
        }
        onShown: address => root.show(address)
        onQuit: root.proceed(true)
        onBack: root.unblock()
    }
}
