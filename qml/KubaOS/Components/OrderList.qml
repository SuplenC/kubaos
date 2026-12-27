import QtQuick
import KubaOS.Components as K

// Things in an order that matters, each offered or not: `kubaos-ui`'s `order_list::order_list`. A
// row each, `size.control_md` tall at the least, its sides `space.s16` in as a list row's are: a
// grab handle (`swap_vert`, `type.body`'s symbol) in `on_surface_variant`, `space.s12`, the thing's
// name in `body`, filling, `space.s12`, a Switch. Rows stand back to back with a hairline in
// `outline_variant` at the top of each after the first.
//
// A row is dragged by its handle a place at a time as the pointer passes a row's height, lifted
// meanwhile onto `surface_container_highest` with the raised shadow, over the others; Alt with ↑ or
// ↓ moves the row the keyboard is on a place, and it keeps the keyboard there. A row moved glides
// to its new place and the row it passed to its own over `medium` on `standard_decel`, at once with
// reduce motion. The list keeps the order itself and tells it (`moved`, `toggled`); each row keeps
// its own delegate, so its switch and its focus go with it. `items` holding the same things, by
// their names, keep their rows, gliding to the places and taking the switches it gives them, so an
// owner handing back the move it was told keeps the rows as they are; `items` with other things is
// laid out afresh, in its own order. Disabled, the whole list recedes over `short` to
// `opacity.disabled_content` and takes no pointer, its rows kept where they are. A row the keyboard
// is on takes the cold tube round it; Tab goes on to its switch, which lights as a switch does, the
// row then taking no tube.
Item {
    id: root

    // The things, each `{ name, on }`.
    property var items: []
    property bool disabled: false
    // The thing, by its place in `items` as the list took them, drawn lifted whatever the pointer
    // does: a sample of a drag.
    property int lifted: -1
    // The row, by its place, drawn with the keyboard on it whatever the focus is, and whether on
    // its switch: a sample of the keyboard on either part.
    property int keyboardRow: -1
    property bool keyboardOnSwitch: false

    // A row moved from one place to another.
    signal moved(int from, int to)
    // The switch of the row now at `place` turned.
    signal toggled(int place, bool on)

    // The things the rows show, `items` as the list last took them; each thing's place now, and
    // whether it is on, by its place among them.
    property var things: []
    property var places: []
    property var ons: []
    // The thing being dragged, by its place among `things`, or -1.
    property int dragging: -1
    // Whether rows glide to their places: only while the order changes, never as the list is
    // laid out.
    property bool gliding: false

    readonly property bool fillWidth: true
    property real room: Infinity
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "OrderList",
            variant: "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    // The things in their order now, each `{ name, on }`.
    function ordered(): var {
        const now = [];
        root.things.forEach((thing, i) => {
            now[root.places[i]] = {
                name: thing.name,
                on: root.ons[i]
            };
        });
        return now;
    }

    // Takes `items`: the things as they stand already change nothing; the same things, by their
    // names, keep their rows, gliding to the places and taking the switches `items` gives them, so
    // the keyboard and a drag stay with their thing; any other things are laid out afresh, in their
    // own order.
    function adopt(): void {
        const now = root.ordered();
        if (root.items.length === now.length && root.items.every((item, place) => item.name === now[place].name && item.on === now[place].on))
            return;
        const at = new Map(root.items.map((item, place) => [item.name, place]));
        const same = at.size === root.items.length && root.items.length === root.things.length && root.things.every(thing => at.has(thing.name));
        if (same) {
            const places = root.things.map(thing => at.get(thing.name));
            const moved = places.some((place, i) => place !== root.places[i]);
            root.places = places;
            root.ons = places.map(place => root.items[place].on);
            if (moved) {
                root.gliding = !K.Motion.reduced;
                root.relayout();
                root.gliding = false;
            }
            return;
        }
        root.things = root.items.map(item => ({
                    name: item.name,
                    on: item.on
                }));
        root.places = root.things.map((_, i) => i);
        root.ons = root.things.map(thing => thing.on);
        root.dragging = -1;
        Qt.callLater(root.relayout);
    }

    // Moves thing `item` `by` places, the others between closing up behind it.
    function move(item: int, by: int): void {
        const from = root.places[item];
        const to = Math.max(0, Math.min(root.things.length - 1, from + by));
        if (from === to)
            return;
        root.places = root.places.map((place, i) => {
            if (i === item)
                return to;
            if (from < to && place > from && place <= to)
                return place - 1;
            if (from > to && place >= to && place < from)
                return place + 1;
            return place;
        });
        root.gliding = !K.Motion.reduced;
        root.relayout();
        root.gliding = false;
        root.moved(from, to);
    }

    // The row now at `place`.
    function rowAt(place: int): Item {
        for (let i = 0; i < rowsRepeater.count; i++) {
            if (root.places[i] === place)
                return rowsRepeater.itemAt(i);
        }
        return null;
    }

    // Moves the keyboard on from the row at `place`, or from its switch, top to bottom by place:
    // each row, then its switch; past either end, out of the list, to what comes before or after
    // it. The rows and switches are no stops of the focus chain: Tab comes in through `entry` and
    // Shift+Tab through `exit`, so the list is entered at its ends by place.
    function tab(place: int, fromSwitch: bool, forward: bool): void {
        const reason = forward ? Qt.TabFocusReason : Qt.BacktabFocusReason;
        const at = place * 2 + (fromSwitch ? 1 : 0) + (forward ? 1 : -1);
        if (at >= 0 && at < rowsRepeater.count * 2) {
            const row = root.rowAt(Math.floor(at / 2));
            (at % 2 === 0 ? row : row.toggle).forceActiveFocus(reason);
            return;
        }
        // Out of the list past the stop that takes Tab in at that end.
        const out = (forward ? exit : entry).nextItemInFocusChain(forward);
        if (out)
            out.forceActiveFocus(reason);
    }

    // Lays the rows out top to bottom in their order, each after the first with its hairline.
    function relayout(): void {
        const rows = [];
        for (let i = 0; i < rowsRepeater.count; i++) {
            const row = rowsRepeater.itemAt(i);
            if (row)
                rows[root.places[i]] = row;
        }
        let y = 0;
        for (const row of rows) {
            if (!row)
                continue;
            row.lay(root.width);
            row.y = y;
            y += row.height;
        }
        root.implicitHeight = y;
    }

    implicitWidth: Tokens.size.dialog
    onWidthChanged: root.relayout()
    onDprChanged: root.relayout()
    onItemsChanged: root.adopt()
    Component.onCompleted: root.adopt()
    opacity: root.disabled ? Tokens.opacity.disabled_content : 1

    // It recedes over `short` with reduce motion too: a fade, not a move.
    Behavior on opacity {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    // Where Tab comes into the list from before it: on to the top row, whichever was made first.
    Item {
        id: entry

        activeFocusOnTab: rowsRepeater.count > 0
        onActiveFocusChanged: {
            if (entry.activeFocus)
                root.rowAt(0).forceActiveFocus(Qt.TabFocusReason);
        }
    }

    Repeater {
        id: rowsRepeater

        model: root.things.length

        delegate: Item {
            id: rowBox

            required property int index
            readonly property int place: root.places[rowBox.index] ?? rowBox.index
            readonly property bool isLifted: root.dragging === rowBox.index || root.dragging < 0 && root.lifted === rowBox.index
            readonly property real edgeTop: rowBox.place > 0 ? K.Look.hairline(root.dpr) : 0
            readonly property Item toggle: rowSwitch

            // Sizes the row to `width`, its hairline at its top.
            function lay(width: real): void {
                rowBox.width = width;
                line.topPadding = rowBox.edgeTop;
                line.room = width;
                line.width = width;
                line.relayout();
                rowBox.height = line.implicitHeight;
            }

            z: rowBox.isLifted ? 1 : 0
            Keys.onPressed: event => {
                if (root.disabled || !(event.modifiers & Qt.AltModifier) || (event.key !== Qt.Key_Up && event.key !== Qt.Key_Down))
                    return;
                event.accepted = true;
                root.move(rowBox.index, event.key === Qt.Key_Up ? -1 : 1);
            }
            Keys.onTabPressed: root.tab(rowBox.place, false, true)
            Keys.onBacktabPressed: root.tab(rowBox.place, false, false)
            Component.onCompleted: Qt.callLater(root.relayout)

            Behavior on y {
                enabled: root.gliding

                NumberAnimation {
                    duration: Tokens.duration.medium
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.standard_decel
                }
            }

            // Lifted, the row's fill with the raised shadow under it.
            Item {
                anchors.fill: parent
                visible: rowBox.isLifted

                K.BoxShadow {
                    corner: Tokens.radius.small
                    opaque: true
                    color: Tokens.color.surface_container_lowest
                    nearY: Tokens.space.s8
                    nearBlur: Tokens.space.s24
                    nearOpacity: Tokens.opacity.scrim
                }

                Rectangle {
                    anchors.fill: parent
                    radius: Tokens.radius.small
                    color: Tokens.color.surface_container_highest
                }
            }

            Rectangle {
                visible: rowBox.place > 0
                width: parent.width
                height: rowBox.edgeTop
                color: Tokens.color.outline_variant
            }

            K.Row {
                id: line

                fill: true
                gap: Tokens.space.s12
                align: "centre"
                leftPadding: Tokens.space.s16
                rightPadding: Tokens.space.s16
                leastHeight: Tokens.size.control_md

                K.Icon {
                    id: handle

                    name: "swap_vert"
                    size: Tokens.type.body.icon
                    color: Tokens.color.on_surface_variant

                    MouseArea {
                        // The handle's own box, grown to the row's height, takes the grab.
                        anchors.fill: parent
                        anchors.topMargin: -handle.y
                        anchors.bottomMargin: -(rowBox.height - handle.y - handle.height)
                        enabled: !root.disabled
                        preventStealing: true
                        property real from: 0

                        cursorShape: root.dragging === rowBox.index ? Qt.ClosedHandCursor : Qt.OpenHandCursor

                        onPressed: mouse => {
                            root.dragging = rowBox.index;
                            from = mapToItem(root, mouse.x, mouse.y).y;
                        }
                        onPositionChanged: mouse => {
                            if (root.dragging !== rowBox.index)
                                return;
                            const pitch = rowBox.height;
                            const by = Math.round((mapToItem(root, mouse.x, mouse.y).y - from) / pitch);
                            if (by === 0)
                                return;
                            const at = rowBox.place;
                            root.move(rowBox.index, by);
                            from += (rowBox.place - at) * pitch;
                        }
                        onReleased: root.dragging = -1
                        onCanceled: root.dragging = -1
                    }
                }

                K.Text {
                    readonly property bool fillWidth: true

                    text: root.things[rowBox.index]?.name ?? ""
                    style: Tokens.type.body
                    color: Tokens.color.on_surface
                }

                K.Switch {
                    id: rowSwitch

                    checked: root.ons[rowBox.index] ?? false
                    activeFocusOnTab: false
                    focused: activeFocus || root.keyboardOnSwitch && root.keyboardRow === rowBox.place
                    Keys.onTabPressed: root.tab(rowBox.place, true, true)
                    Keys.onBacktabPressed: root.tab(rowBox.place, true, false)
                    onToggled: {
                        const on = !root.ons[rowBox.index];
                        root.ons = root.ons.map((was, i) => i === rowBox.index ? on : was);
                        root.toggled(rowBox.place, on);
                    }
                }
            }

            // The keyboard's cold tube round the row, outside its edge, with its near glow.
            Item {
                readonly property real tube: K.Look.stroke(Tokens.focus.tube, root.dpr)

                x: -tube
                y: -tube
                width: rowBox.width + tube * 2
                height: rowBox.height + tube * 2
                visible: rowBox.activeFocus || !root.keyboardOnSwitch && root.keyboardRow === rowBox.place

                Repeater {
                    model: Math.ceil(Tokens.focus.near * root.dpr - 1e-3)

                    Rectangle {
                        required property int index
                        readonly property real out: (index + 1) / root.dpr

                        x: -out
                        y: -out
                        width: parent.width + out * 2
                        height: parent.height + out * 2
                        radius: K.Look.outset(Tokens.radius.small, parent.tube + out)
                        color: "transparent"
                        border.width: out
                        border.color: K.Look.alpha(Tokens.color.cold, K.Look.nearBand(index, root.dpr))
                    }
                }

                Rectangle {
                    anchors.fill: parent
                    radius: K.Look.outset(Tokens.radius.small, parent.tube)
                    color: "transparent"
                    border.width: parent.tube
                    border.color: Tokens.color.cold
                }
            }
        }
    }

    // Where Shift+Tab comes into the list from after it: back to the bottom row's switch.
    Item {
        id: exit

        activeFocusOnTab: rowsRepeater.count > 0
        onActiveFocusChanged: {
            if (exit.activeFocus)
                root.rowAt(rowsRepeater.count - 1).toggle.forceActiveFocus(Qt.BacktabFocusReason);
        }
    }

    // Disabled, it takes no pointer: this lies over it and keeps every press and hover.
    MouseArea {
        anchors.fill: parent
        z: 2
        enabled: root.disabled
        hoverEnabled: true
        acceptedButtons: Qt.AllButtons
    }
}
