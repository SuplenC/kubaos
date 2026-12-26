import QtQuick
import Quickshell.Hyprland
import KubaOS.Components as K
import qs.services
import "facts.js" as Facts

// The power menu, "Leaving the room": a card `size.gap` above the middle of the screen's bottom
// edge, holding a line saying what the action the keyboard is on does, its facts as chips, and
// five tiles, Lock, Suspend, Log out, Restart and Shut down; the action the keyboard is on plays
// out on the desktop behind it first (`room`, `PowerRoom.qml`). Lock and Suspend act at once; Log
// out, Restart and Shut down are held for `duration.hold`, and let go early they act not at all.
// Held to the end while apps won't quit (logind's blocking locks), the card asks first: those apps,
// each with Show, and Quit anyway, held. The action runs once its move has played: the room gone
// dark (the sign going out, for Restart and Shut down), or the lock's look settled for Lock.
//
// Keys: ← → or Tab and Shift+Tab move along the tiles, round; L and S act at once, O, R and D are
// held; Enter or Space is the tile's own; Esc closes it, or in the blocker goes back to the tiles.
// The letters are the actions' own (L is Lock), so only the arrows and Tab move. The pointer over
// a tile puts the keyboard there. Once the room has gone dark and nothing has taken the machine
// down, any key or a press brings the desktop back.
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
    // The tile a key holds down, or -1.
    property int keyHeld: -1
    // The tile being held, by the pointer or a key, or -1.
    property int holding: -1
    // Whether the keyboard has moved since the menu opened: its tooltip shows from then.
    property bool keyed: false
    // The apps that won't quit are up in the card, for the held action at `current`.
    property bool blocked: false
    // An action is under way: its move is playing, or the room has gone dark.
    property bool acting: false
    // The room has gone dark and stays so until the machine goes or a key brings it back.
    property bool dark: false

    readonly property var blocking: Inhibitors.blocking
    // The same, each with its window on the desktop's still where it has one (`address`, or empty):
    // Show brings it forward.
    readonly property var blockers: root.blocking.map(each => Object.assign({}, each, {
                address: root.room.windows.find(window => window.pid === each.pid)?.address ?? ""
            }))
    readonly property var known: ({
            uptime: Session.uptime,
            battery: Battery.available ? {
                percentage: Battery.percentage,
                icon: Battery.icon
            } : null,
            windows: Hyprland.toplevels.values.length,
            waiting: Updates.restartWaits && Updates.release.version ? Updates.release : null,
            blocking: root.blocking
        })

    // The tiles side by side, `space.s8` apart.
    readonly property real tilesWidth: (K.Tokens.size.power_tile + K.Tokens.space.s8) * root.actions.length - K.Tokens.space.s8

    edge: "bottom"
    contentWidth: root.tilesWidth + K.Tokens.space.s16 * 2
    contentHeight: card.implicitHeight
    showing: root.room.n.sheet
    // HAZARD: keep the size unanimated as it opens. A layout arranges itself only once it is shown,
    // so the first opening learns the card's height as it starts, and animating it grows the card
    // while it fades in. Once open, it settles into the blocker's height over `medium`.
    animateSize: root.progress >= 1
    onOpened: {
        root.current = 0;
        root.looked = -1;
        root.keyHeld = -1;
        root.holding = -1;
        root.keyed = false;
        root.blocked = false;
        root.acting = false;
        root.dark = false;
        Session.readUptime();
        Updates.readWaiting();
        Inhibitors.read();
        root.room.blocking = Qt.binding(() => root.blocking);
        root.room.open();
        keys.forceActiveFocus();
    }
    onShownChanged: {
        if (root.shown)
            return;
        lockWait.stop();
        if (root.dark)
            root.room.reveal();
        else if (!Session.locked)
            root.room.close(root.looked);
        root.blocked = false;
        root.dark = false;
    }

    // What the line says: the action, or while it is held, that it is going, or the apps it waits on.
    readonly property string said: {
        if (root.blocked)
            return Facts.waitingOn(root.blocking.length);
        if (root.holding === root.current && root.actions[root.current].held)
            return Facts.holding(root.current);
        return Facts.lead(root.current, root.known.waiting !== null);
    }

    // Plays the action at `index` on the desktop, coming from the one played before.
    function look(index: int): void {
        if (root.looked === index)
            return;
        root.room.look(index, root.looked);
        root.looked = index;
    }

    // Moves the keyboard `by` tiles along, round.
    function step(by: int): void {
        if (root.holding >= 0 || root.acting)
            return;
        const n = root.actions.length;
        root.current = (root.current + by + n) % n;
        root.keyed = true;
    }

    // The tile `index` acted on from the keyboard: at once, or held while its key is down.
    function press(index: int): void {
        if (root.acting)
            return;
        root.current = index;
        root.keyed = true;
        if (root.actions[index].held)
            root.keyHeld = index;
        else
            root.act(index);
    }

    // Lock or Suspend, from a press.
    function act(index: int): void {
        if (root.acting)
            return;
        root.acting = true;
        if (index === root.lockAt) {
            // The lock's look plays first when it isn't already on the desktop.
            if (root.looked !== root.lockAt) {
                root.look(root.lockAt);
                lockWait.start();
            } else {
                root.lockNow();
            }
            return;
        }
        root.dark = true;
        root.room.suspend();
    }

    function lockNow(): void {
        Session.lockFrom(root.room.screen.name, root.room.lockLook());
    }

    // A held action held to the end: the apps that won't quit first, if any.
    function commit(index: int): void {
        if (root.blocking.length > 0) {
            root.blocked = true;
            root.room.block();
            blockerFocus.start();
            return;
        }
        root.proceed(index);
    }

    // Log out, Restart or Shut down, past what holds it: the room goes dark, and the action runs
    // once it has.
    function proceed(index: int): void {
        root.blocked = false;
        root.acting = true;
        root.dark = true;
        if (index === root.logoutAt)
            root.room.logOut();
        else
            root.room.goDown();
    }

    // Back from the blocker to the tiles, the look playing again.
    function unblock(): void {
        root.blocked = false;
        keys.forceActiveFocus();
    }

    // The window at `address` of an app that won't quit, brought forward: the menu closes.
    function show(address: string): void {
        Panels.close();
        Hyprland.dispatch(Hyprland.usingLua ? `hl.dsp.focus({ window = "address:0x${address}" })` : `focuswindow address:0x${address}`);
    }

    // The keyboard onto a tile plays its action; the pointer too.
    onCurrentChanged: {
        if (root.shown && root.keyed && !root.acting)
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
                (root.current === root.restartAt ? Session.reboot : Session.poweroff)();
        }
    }

    Connections {
        target: Session

        // Locked under it (Lock, or the lid shut from the dark after Suspend): the menu goes with
        // the room, unseen, so the desktop is as it was once unlocked.
        function onLockedChanged(): void {
            if (!Session.locked || !root.room.active)
                return;
            root.dark = false;
            if (root.shown)
                Panels.close();
            root.room.standDown();
        }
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
                blocker.first.forceActiveFocus();
        }
    }

    Item {
        id: keys

        anchors.fill: parent
        focus: true

        // Whether `event` is the key of the tile a key holds.
        function releases(event: KeyEvent): bool {
            if (root.keyHeld < 0)
                return false;
            const letter = root.actions[root.keyHeld].key;
            return event.text.toUpperCase() === letter || event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space;
        }

        Keys.onPressed: event => {
            const k = event.key;
            if (root.dark) {
                event.accepted = true;
                Panels.close();
                return;
            }
            if (k === Qt.Key_Escape)
                return;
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
            if (lettered >= 0)
                root.press(lettered);
            else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space)
                root.press(root.current);
            else
                event.accepted = false;
        }
        Keys.onReleased: event => {
            if (event.isAutoRepeat || !keys.releases(event))
                return;
            event.accepted = true;
            root.keyHeld = -1;
        }
        onActiveFocusChanged: root.keyHeld = -1
    }

    K.Stack {
        id: card

        width: parent.width
        fill: true
        gap: K.Tokens.space.s16
        leftPadding: K.Tokens.space.s16
        rightPadding: K.Tokens.space.s16
        topPadding: K.Tokens.space.s16
        bottomPadding: K.Tokens.space.s16

        PowerBlocker {
            id: blocker

            visible: root.blocked
            blocking: root.blockers
            rise: root.room.n.rise
            opacity: root.room.n.blocker
            onShown: address => root.show(address)
            onQuit: root.proceed(root.current)
            onBack: root.unblock()
        }

        K.Stack {
            fill: true
            gap: K.Tokens.space.s8
            leftPadding: K.Tokens.space.s4
            rightPadding: K.Tokens.space.s4

            K.Text {
                text: root.said
                style: K.Tokens.type.body_strong
                color: K.Tokens.color.on_surface
            }

            K.Row {
                gap: K.Tokens.space.s8
                align: "centre"

                Repeater {
                    model: Facts.facts(root.current, root.known)

                    delegate: K.Chip {
                        required property var modelData

                        text: modelData.text
                        icon: modelData.icon
                        kind: modelData.kind
                        tabStop: false
                    }
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s8

            Repeater {
                model: root.actions

                delegate: PowerTile {
                    id: tile

                    required property var modelData
                    required property int index

                    icon: tile.modelData.icon
                    name: tile.modelData.name
                    key: tile.modelData.key
                    held: tile.modelData.held
                    still: root.blocked || root.acting
                    tip: tile.modelData.held ? `${tile.modelData.name}, held` : tile.modelData.name
                    tipBody: tile.index >= root.restartAt ? "No undo once the sign shows." : ""
                    tipHeld: tile.index >= root.restartAt ? "end" : "start"
                    tipShown: tile.pointerOver || (root.keyed && tile.focused && !root.blocked)
                    focused: root.current === tile.index
                    keyDown: root.keyHeld === tile.index
                    onActivated: {
                        if (!tile.still)
                            root.act(tile.index);
                    }
                    onCommitted: root.commit(tile.index)
                    onHoldingChanged: {
                        if (tile.holding) {
                            root.holding = tile.index;
                            root.look(tile.index);
                            root.room.hold(tile.index);
                        } else if (root.holding === tile.index) {
                            root.holding = -1;
                            if (!root.acting && !root.blocked)
                                root.room.letGo(tile.index);
                        }
                    }
                    onPointerOverChanged: {
                        if (tile.pointerOver && root.holding < 0 && !root.acting && !root.blocked) {
                            root.keyed = true;
                            root.current = tile.index;
                        }
                    }
                }
            }
        }
    }
}
