import QtQuick
import Quickshell.Hyprland
import KubaOS.Components as K
import qs.services

// The power menu, a card `size.gap` above the middle of the screen's bottom edge: a line saying
// what the action the keyboard is on does, its facts as chips, and five tiles, Lock, Suspend, Log
// out, Restart and Shut down. Lock and Suspend act at once; Log out, Restart and Shut down are held
// for `duration.hold`, and let go early they act not at all.
//
// Keys: ← → or Tab and Shift+Tab move along the tiles, round; L and S act at once, O, R and D are
// held; Enter or Space is the tile's own; Esc closes it. The letters are the actions' own (L is
// Lock), so only the arrows and Tab move. The pointer over a tile puts the keyboard there.
K.Sheet {
    id: root

    readonly property var actions: [
        {
            icon: "lock",
            name: "Lock",
            key: "L",
            held: false,
            lead: "Locks the screen. Everything keeps running behind it.",
            run: () => Session.lock()
        },
        {
            icon: "bedtime",
            name: "Suspend",
            key: "S",
            held: false,
            lead: "Sleeps until you're back. The battery barely notices.",
            run: () => Session.suspend()
        },
        {
            icon: "logout",
            name: "Log out",
            key: "O",
            held: true,
            lead: "Closes everything you have open. KubaOS stays up.",
            holding: "Keep holding to log out.",
            run: () => Session.logout()
        },
        {
            icon: "restart_alt",
            name: "Restart",
            key: "R",
            held: true,
            lead: "Off and back on. The oldest fix there is.",
            holding: "Keep holding. Once the sign's up, it's restarting.",
            run: () => Session.reboot()
        },
        {
            icon: "power_settings_new",
            name: "Shut down",
            key: "D",
            held: true,
            lead: "Closes everything and turns the lights off.",
            holding: "Keep holding. Once the sign's up, it's going down.",
            run: () => Session.poweroff()
        }
    ]
    readonly property int restart: 3
    // The tile the keyboard is on.
    property int current: 0
    // The tile a key holds down, or -1.
    property int keyHeld: -1
    // The tile being held, by the pointer or a key, or -1.
    property int holding: -1
    // Whether the keyboard has moved since the menu opened: its tooltip shows from then.
    property bool keyed: false
    readonly property int windows: Hyprland.toplevels.values.length

    // The tiles side by side, `space.s8` apart.
    readonly property real tilesWidth: (K.Tokens.size.power_tile + K.Tokens.space.s8) * root.actions.length - K.Tokens.space.s8

    edge: "bottom"
    contentWidth: root.tilesWidth + K.Tokens.space.s16 * 2
    contentHeight: card.implicitHeight
    // HAZARD: keep the size unanimated. A layout arranges itself only once it is shown, so the
    // first opening learns the card's height as it starts, and animating it grows the card while
    // it fades in.
    animateSize: false
    onOpened: {
        root.current = 0;
        root.keyHeld = -1;
        root.holding = -1;
        root.keyed = false;
        Session.readUptime();
        keys.forceActiveFocus();
    }

    // "Up 3 d 4 h": days and hours, or hours and minutes under a day, or minutes under an hour.
    function upFor(seconds: real): string {
        const minutes = Math.floor(seconds / 60);
        const hours = Math.floor(minutes / 60);
        const days = Math.floor(hours / 24);
        if (days > 0)
            return `Up ${days} d ${hours % 24} h`;
        if (hours > 0)
            return `Up ${hours} h ${minutes % 60} min`;
        return `Up ${minutes} min`;
    }

    // The facts beside the line for `index`, each `{ icon, text }`.
    function factsFor(index: int): var {
        const up = {
            icon: "schedule",
            text: root.upFor(Session.uptime)
        };
        const battery = Battery.available ? [
            {
                icon: Battery.icon,
                text: `${Math.round(Battery.percentage * 100)}%`
            }
        ] : [];
        const closing = root.windows === 1 ? "1 window closes" : `${root.windows} windows close`;
        const windows = root.windows > 0 ? [
            {
                icon: "desktop_windows",
                text: closing
            }
        ] : [];
        return [[up, ...battery], battery, windows, [up], [up]][index];
    }

    // Moves the keyboard `by` tiles along, round.
    function step(by: int): void {
        if (root.holding >= 0)
            return;
        const n = root.actions.length;
        root.current = (root.current + by + n) % n;
        root.keyed = true;
    }

    function run(index: int): void {
        Panels.close();
        root.actions[index].run();
    }

    // The tile `index` acted on from the keyboard: at once, or held while its key is down.
    function press(index: int): void {
        root.current = index;
        root.keyed = true;
        if (root.actions[index].held)
            root.keyHeld = index;
        else
            root.run(index);
    }

    // What the line says: the action, or while it is held, that it is going.
    readonly property string said: {
        const action = root.actions[root.current];
        return root.holding === root.current && action.held ? action.holding : action.lead;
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
                    model: root.factsFor(root.current)

                    delegate: K.Chip {
                        required property var modelData

                        text: modelData.text
                        icon: modelData.icon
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
                    tip: tile.modelData.held ? `${tile.modelData.name}, held` : tile.modelData.name
                    tipBody: tile.index >= root.restart ? "No undo once the sign shows." : ""
                    tipHeld: tile.index >= root.restart ? "end" : "start"
                    tipShown: tile.pointerOver || (root.keyed && tile.focused)
                    focused: root.current === tile.index
                    keyDown: root.keyHeld === tile.index
                    onActivated: root.run(tile.index)
                    onCommitted: root.run(tile.index)
                    onHoldingChanged: {
                        if (tile.holding)
                            root.holding = tile.index;
                        else if (root.holding === tile.index)
                            root.holding = -1;
                    }
                    onPointerOverChanged: {
                        if (tile.pointerOver && root.holding < 0)
                            root.current = tile.index;
                    }
                }
            }
        }
    }
}
