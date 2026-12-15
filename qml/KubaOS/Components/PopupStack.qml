import QtQuick
import KubaOS.Components as K

// New notifications as toasts under the bell, the shell's alone: a column `size.panel` wide, each
// popup on its own glass (its delegate draws it, a `NotificationPopup` or a critical card)
// `space.s4` under the one before, newest first. Where the column stands is its owner's: under the
// bell, or beside a card open at the bell's end.
//
// Each popup sits in a slot whose room opens as it arrives and closes as it goes, so those below
// make and close the gap. Arriving, it drops `space.s8` into place as it fades in. Dismissed or
// acted on, it slides out to the right and then the gap closes; its time up (`leaving(key, "up")`),
// it rises `space.s24` as it fades while the gap closes; gone while `taking` (the Notifications
// card opening), it drops `space.s48` into the card as it fades. A popup keeps its place while its
// app sends more: only new keys come in, at the top.
//
// The pointer anywhere on the column, its gaps included, holds every popup's time (`holding`).
Item {
    id: root

    // The popups, newest first: one object a popup, each with a `key` of its own.
    property var entries: []
    // Draws one popup, given its `entry` and this `stack` as required properties.
    property Component delegate
    // Whether every popup's time is held without a pointer: a sample, a shot.
    property bool held: false
    // Whether the Notifications card is opening: what goes now drops into it.
    property bool taking: false
    // Whether every popup's time stands still.
    readonly property bool holding: hover.hovered || root.held
    // How many popups show, those on their way out apart.
    readonly property int shown: root.staying
    property int staying: 0
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    // The entries by their keys, which a slot reads its own from.
    property var byKey: ({})
    // How a popup about to go leaves, by its key: `side` or `up`.
    property var ways: ({})
    // Whether the first entries are in: those arrive settled, as a page drawn still.
    property bool ready: false

    // Says how the popup of `key` goes once its entry does: `up` when its time is up, `side` when it
    // is dismissed or acted on (what any other going does).
    function leaving(key: string, how: string): void {
        const next = Object.assign({}, root.ways);
        next[key] = how;
        root.ways = next;
    }

    // The entries as slots: new keys come in above the slot of the entry after them, keys gone
    // start leaving, and the rest keep their places and take their new entries.
    function sync(): void {
        const map = {};
        for (const entry of root.entries)
            map[entry.key] = entry;
        root.byKey = map;
        const ways = Object.assign({}, root.ways);
        for (let i = 0; i < slots.count; i++) {
            const slot = slots.get(i);
            if (slot.how !== "" || map[slot.key] !== undefined)
                continue;
            slots.setProperty(i, "how", ways[slot.key] ?? (root.taking ? "taken" : "side"));
            delete ways[slot.key];
        }
        root.ways = ways;
        const remains = index => slots.get(index).how === "";
        const at = key => {
            for (let i = 0; i < slots.count; i++) {
                if (remains(i) && slots.get(i).key === key)
                    return i;
            }
            return -1;
        };
        for (let k = root.entries.length - 1; k >= 0; k--) {
            const key = root.entries[k].key;
            if (at(key) >= 0)
                continue;
            let place = slots.count;
            for (let after = k + 1; after < root.entries.length; after++) {
                const found = at(root.entries[after].key);
                if (found >= 0) {
                    place = found;
                    break;
                }
            }
            slots.insert(place, {
                key: key,
                how: "",
                fresh: root.ready
            });
        }
        root.recount();
    }

    function recount(): void {
        let n = 0;
        for (let i = 0; i < slots.count; i++) {
            if (slots.get(i).how === "")
                n++;
        }
        root.staying = n;
    }

    // Takes the slot of `key` out once it has gone.
    function gone(key: string): void {
        for (let i = 0; i < slots.count; i++) {
            const slot = slots.get(i);
            if (slot.key === key && slot.how !== "") {
                slots.remove(i);
                root.recount();
                return;
            }
        }
    }

    implicitWidth: K.Tokens.size.panel
    implicitHeight: column.height
    onEntriesChanged: {
        // A popup leaving while the card opens is taken by it: `taking` may change in the same
        // turn as the entries, so the slots follow once both have.
        if (root.ready)
            Qt.callLater(root.sync);
    }
    Component.onCompleted: {
        root.sync();
        root.ready = true;
    }

    ListModel {
        id: slots
    }

    HoverHandler {
        id: hover
    }

    Column {
        id: column

        width: root.width

        Repeater {
            model: slots

            delegate: Item {
                id: slot

                required property string key
                required property string how
                required property bool fresh
                // Its entry, kept as it was once the entry goes, so it leaves with its words.
                property var entry: null
                property Item popup: null
                // How much of its room is open, 0 to 1.
                property real room: slot.fresh ? 0 : 1
                // How far it still has to drop into place, 1 at `space.s8` up.
                property real drop: slot.fresh ? 1 : 0
                property real seen: slot.fresh ? 0 : 1
                // Out to the right in `space.s64`s, up in `space.s24`s, into the card in
                // `space.s48`s.
                property real slide: 0
                property real rise: 0
                property real taken: 0

                function leave(): void {
                    if (slot.how === "")
                        return;
                    arriving.stop();
                    if (K.Motion.reduced)
                        fadeOut.start();
                    else if (slot.how === "up")
                        risingOut.start();
                    else if (slot.how === "taken")
                        takenIn.start();
                    else
                        slidingOut.start();
                }

                width: root.width
                height: K.Look.snap(inner.height * slot.room, root.dpr)
                // It cuts only while it arrives: leaving, it rises or slides over the room it
                // gives back, and settled, its shadow shows whole.
                clip: slot.how === "" && slot.room < 1
                onHowChanged: slot.leave()
                Component.onCompleted: {
                    slot.entry = root.byKey[slot.key] ?? null;
                    slot.popup = root.delegate.createObject(inner, {
                        entry: slot.entry,
                        stack: root
                    });
                    slot.popup.width = Qt.binding(() => inner.width);
                    if (slot.fresh)
                        arriving.start();
                }

                Connections {
                    target: root

                    function onByKeyChanged(): void {
                        const next = root.byKey[slot.key];
                        if (slot.how !== "" || next === undefined)
                            return;
                        slot.entry = next;
                        slot.popup.entry = next;
                    }
                }

                Item {
                    id: inner

                    x: K.Look.snap(K.Tokens.space.s64 * slot.slide, root.dpr)
                    y: K.Look.snap(K.Tokens.space.s48 * slot.taken - K.Tokens.space.s24 * slot.rise - K.Tokens.space.s8 * slot.drop, root.dpr)
                    width: slot.width
                    height: (slot.popup?.implicitHeight ?? 0) + K.Tokens.space.s4
                    opacity: slot.seen
                }

                ParallelAnimation {
                    id: arriving

                    Anim {
                        target: slot
                        property: "room"
                        to: 1
                        duration: K.Motion.reduced ? K.Tokens.duration.instant : K.Tokens.duration.medium
                        curve: K.Tokens.easing.standard_decel
                    }

                    Anim {
                        target: slot
                        property: "drop"
                        to: 0
                        duration: K.Motion.reduced ? K.Tokens.duration.instant : K.Tokens.duration.long
                        curve: K.Tokens.easing.emphasized_decel
                    }

                    Anim {
                        target: slot
                        property: "seen"
                        to: 1
                        duration: K.Tokens.duration.short
                        curve: K.Tokens.easing.standard
                    }
                }

                // Dismissed or acted on: out to the right as it fades, then the gap closes.
                SequentialAnimation {
                    id: slidingOut

                    ParallelAnimation {
                        Anim {
                            target: slot
                            property: "slide"
                            to: 2
                            duration: K.Tokens.duration.medium
                            curve: K.Tokens.easing.emphasized_accel
                        }

                        Anim {
                            target: slot
                            property: "seen"
                            to: 0
                            duration: K.Tokens.duration.medium
                            curve: K.Tokens.easing.standard_accel
                        }
                    }

                    Anim {
                        target: slot
                        property: "room"
                        to: 0
                        duration: K.Tokens.duration.medium
                        curve: K.Tokens.easing.standard_decel
                    }

                    ScriptAction {
                        script: root.gone(slot.key)
                    }
                }

                // Its time up: up as it fades, the gap closing at once.
                SequentialAnimation {
                    id: risingOut

                    ParallelAnimation {
                        Anim {
                            target: slot
                            property: "rise"
                            to: 1
                            duration: K.Tokens.duration.medium
                            curve: K.Tokens.easing.emphasized_accel
                        }

                        Anim {
                            target: slot
                            property: "seen"
                            to: 0
                            duration: K.Tokens.duration.medium
                            curve: K.Tokens.easing.standard_accel
                        }

                        Anim {
                            target: slot
                            property: "room"
                            to: 0
                            duration: K.Tokens.duration.medium
                            curve: K.Tokens.easing.standard_decel
                        }
                    }

                    ScriptAction {
                        script: root.gone(slot.key)
                    }
                }

                // Into the opening card as it fades; they all go together, so no gap is left.
                SequentialAnimation {
                    id: takenIn

                    ParallelAnimation {
                        Anim {
                            target: slot
                            property: "taken"
                            to: 1
                            duration: K.Tokens.duration.medium
                            curve: K.Tokens.easing.emphasized_accel
                        }

                        Anim {
                            target: slot
                            property: "seen"
                            to: 0
                            duration: K.Tokens.duration.medium
                            curve: K.Tokens.easing.emphasized_accel
                        }
                    }

                    ScriptAction {
                        script: root.gone(slot.key)
                    }
                }

                // With reduce motion each only fades, and the gap closes at once.
                SequentialAnimation {
                    id: fadeOut

                    Anim {
                        target: slot
                        property: "seen"
                        to: 0
                        duration: K.Tokens.duration.short
                        curve: K.Tokens.easing.standard_accel
                    }

                    ScriptAction {
                        script: root.gone(slot.key)
                    }
                }

            }
        }
    }

    component Anim: NumberAnimation {
        property var curve

        easing.type: Easing.BezierSpline
        easing.bezierCurve: curve
    }
}
