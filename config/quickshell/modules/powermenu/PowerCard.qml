pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// What the power menu's card holds, `space.s16` in: the apps that won't quit when they are up
// (`PowerBlocker`), the line saying what the action the keyboard is on does and its facts as chips
// `space.s8` under it, then `space.s16` under them the five tiles, `space.s8` apart. It draws what
// it is given and says what is done to its tiles; `PowerMenu` decides what that does, and the
// specimen draws it with the page's words.
K.Stack {
    id: root

    // Each tile's `{ icon, name, key, held }`, in order.
    property var actions: []
    // The tile the keyboard is on, and the one a key holds down (-1 for none).
    property int current: 0
    property int keyHeld: -1
    // Whether the keyboard has moved since the menu opened: its tile's tooltip shows from then.
    property bool keyed: false
    // The apps that won't quit are up, over the line.
    property bool blocked: false
    // The tiles hold still: an action is under way, or the blocker asks first.
    property bool still: false
    property string said
    // The chips beside the line, each `{ icon, text, kind }`.
    property var facts: []
    // The apps that won't quit, `[{ who, why, address }]`, how far they still have to rise and how
    // far they have faded in.
    property var blocking: []
    property real rise: 0
    property real blockerShown: 1
    // What quitting them anyway loses.
    property alias loses: blocker.loses
    readonly property alias blocker: blocker

    // A tile pressed, for an action that isn't held.
    signal activated(int index)
    // A held tile held to its end.
    signal committed(int index)
    // A tile starting or stopping being held.
    signal holding(int index, bool held)
    // The pointer onto a tile.
    signal pointed(int index)
    // The blocker's Show, Quit anyway and Esc.
    signal shown(string address)
    signal quit
    signal back

    fill: true
    gap: K.Tokens.space.s16
    leftPadding: K.Tokens.space.s16
    rightPadding: K.Tokens.space.s16
    topPadding: K.Tokens.space.s16
    bottomPadding: K.Tokens.space.s16

    PowerBlocker {
        id: blocker

        visible: root.blocked
        blocking: root.blocking
        rise: root.rise
        opacity: root.blockerShown
        onShown: address => root.shown(address)
        onQuit: root.quit()
        onBack: root.back()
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

        // The apps' names are theirs and may be long: their chip gives way to the short facts and
        // cuts its words at the card's edge.
        K.Row {
            id: chips

            gap: K.Tokens.space.s8
            align: "centre"

            Repeater {
                model: root.facts

                delegate: K.Chip {
                    id: chip

                    required property var modelData

                    text: chip.modelData.text
                    icon: chip.modelData.icon
                    kind: chip.modelData.kind
                    tabStop: false
                    Component.onCompleted: {
                        if (chip.modelData.kind === "Warning")
                            chips.yields = chip;
                    }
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
                still: root.still
                tip: tile.modelData.held ? `${tile.modelData.name}, held` : tile.modelData.name
                // Restart and Shut down: the two the sign comes up for.
                tipBody: tile.index >= root.actions.length - 2 ? "No undo once the sign shows." : ""
                tipHeld: tile.index >= root.actions.length - 2 ? "end" : "start"
                tipShown: tile.pointerOver || (root.keyed && tile.focused && !root.blocked)
                focused: root.current === tile.index
                keyDown: root.keyHeld === tile.index
                onActivated: {
                    if (!tile.still)
                        root.activated(tile.index);
                }
                onCommitted: root.committed(tile.index)
                onHoldingChanged: root.holding(tile.index, tile.holding)
                onPointerOverChanged: {
                    if (tile.pointerOver)
                        root.pointed(tile.index);
                }
            }
        }
    }
}
