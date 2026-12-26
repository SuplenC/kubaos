import QtQuick
import KubaOS.Components as K

// A few actions or choices, one under the other: `kubaos-ui`'s `menu::menu`, on a `Popover`.
// `entries` are `{ text, description, icon, trailing, picture, initial, value, shortcut, checkable,
// checked, submenu, danger, held, enabled }`, every key but `text` optional, `{ separator: true }` between groups and
// `{ heading }`, a group's name over its items; a sample may pin one `preview`: "hovered" or
// "pressed". The keyboard moves with ↑ ↓ (and j k, Ctrl+J/K/N/P), Home and End
// over the items that can be taken, the pointer moving onto one puts it there quietly, Enter takes one (`activated`, once per press) or, kept down,
// holds a held one until it is taken, and Esc leaves it (`dismissed`). A held entry's `reach` pins
// its sweep part of the way: a sample.
Item {
    id: root

    property var entries: []
    // The item the keyboard is on, or -1.
    property int currentIndex: -1
    // Enter is down on a held item: it holds the item the keyboard is on, and lets go when the
    // keyboard moves off it.
    property bool keyHeld: false
    // The pointer put the keyboard where it is, so its item shows quiet.
    property bool pointed: false
    // A select's options: the one picked, and the one just taken, shown pressed; or -1.
    property int picked: -1
    property int taken: -1
    // How far in its items are from its top, foot and sides, scrolling with them.
    property real inset: 0
    // How many items are in view before the rest scroll; 0 for all of them.
    property int most: 0
    // Whether an item the pointer reaches scrolls into view, as one the keys reach does; off, what is
    // under the pointer stays under it.
    property bool pointerScrolls: true
    // How far its items are scrolled, and how tall they are, which may be more than it is.
    property alias contentY: scroller.contentY
    readonly property real contentHeight: column.implicitHeight
    // Whether its items are its owner's own parts, and not a menu's, to the geometry check.
    property bool bare: false

    signal activated(int index)
    signal dismissed

    // The item drawn for entry `index`, as a prompt finds the value it opens under; null before it
    // is laid out. HAZARD: not `itemAt`: a layout takes an item with `itemAt` for a Repeater and
    // lays the menu out as one.
    function entryItem(index: int): K.MenuItem {
        return items.itemAt(index);
    }

    function takes(index: int): bool {
        const entry = root.entries[index];
        return !!entry && !entry.separator && !entry.heading && entry.enabled !== false;
    }

    // To the next item that can be taken `delta` away, wrapping round.
    function step(delta: int): void {
        const count = root.entries.length;
        let index = root.currentIndex;
        for (let i = 0; i < count; i++) {
            index = (index + delta + count) % count;
            if (root.takes(index)) {
                root.pointed = false;
                root.currentIndex = index;
                return;
            }
        }
    }

    // To the first item that can be taken from `from` on, in `delta`'s direction.
    function jump(from: int, delta: int): void {
        for (let index = from; index >= 0 && index < root.entries.length; index += delta) {
            if (root.takes(index)) {
                root.pointed = false;
                root.currentIndex = index;
                return;
            }
        }
    }

    activeFocusOnTab: true
    Keys.onPressed: event => {
        const k = event.key;
        const ctrl = event.modifiers & Qt.ControlModifier;
        if (k === Qt.Key_Down || (!ctrl && k === Qt.Key_J) || (ctrl && (k === Qt.Key_J || k === Qt.Key_N)))
            root.step(1);
        else if (k === Qt.Key_Up || (!ctrl && k === Qt.Key_K) || (ctrl && (k === Qt.Key_K || k === Qt.Key_P)))
            root.step(-1);
        else if (k === Qt.Key_Home)
            root.jump(0, 1);
        else if (k === Qt.Key_End)
            root.jump(root.entries.length - 1, -1);
        else if (k === Qt.Key_Return || k === Qt.Key_Enter) {
            if (!event.isAutoRepeat && root.takes(root.currentIndex)) {
                if (root.entries[root.currentIndex].held)
                    root.keyHeld = true;
                else
                    root.activated(root.currentIndex);
            }
        } else if (k === Qt.Key_Escape)
            root.dismissed();
        else
            return;
        event.accepted = true;
    }
    Keys.onReleased: event => {
        if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && !event.isAutoRepeat)
            root.keyHeld = false;
    }
    onActiveFocusChanged: root.keyHeld = false

    readonly property bool fillWidth: true

    // Whether its items are more than it shows at once.
    readonly property bool scrolls: column.implicitHeight > root.limit
    // The tallest it grows; past it, its items scroll, the one the keyboard is on kept in view.
    property real maxHeight: Infinity

    // The height `most` keeps it to, as its items are laid out.
    readonly property real limit: {
        const last = root.most > 0 && items.count > root.most ? items.itemAt(root.most - 1) : null;
        return Math.min(root.maxHeight, last ? last.y + last.height + root.inset : Infinity);
    }

    implicitHeight: Math.min(column.implicitHeight, root.limit)

    function relayout(): void {
        column.relayout();
    }

    // Scrolls the item the keyboard is on into view. Laid out only while shown, the items have no
    // place before the menu shows, so it waits for one.
    function reveal(): void {
        const item = items.itemAt(root.currentIndex);
        if (!item || !root.visible || scroller.height <= 0 || column.implicitHeight <= 0)
            return;
        const top = item.y - root.inset;
        const foot = item.y + item.height + root.inset;
        if (top < scroller.contentY)
            scroller.contentY = top;
        else if (foot > scroller.contentY + scroller.height)
            scroller.contentY = foot - scroller.height;
    }

    // Scrolls until item `index` has `above` items over it, as far as the list goes, so a list
    // opening on it shows it among its neighbours.
    function open(index: int, above: int): void {
        const item = items.itemAt(index);
        if (!item)
            return;
        const top = item.y - root.inset - above * item.height;
        scroller.contentY = Math.max(0, Math.min(top, column.implicitHeight - scroller.height));
    }

    onCurrentIndexChanged: {
        if (!pointer.moving)
            root.pointed = false;
        root.keyHeld = false;
        if (root.pointerScrolls || !pointer.moving)
            root.reveal();
    }
    onEntriesChanged: scroller.contentY = 0
    // Each time it shows, and once its items have their places, the keyboard's item is in view.
    onVisibleChanged: {
        if (root.visible)
            Qt.callLater(root.reveal);
    }
    onHeightChanged: Qt.callLater(root.reveal)

    // Only a pointer that moves takes the keyboard: a menu opening under a resting pointer keeps it
    // where it is.
    HoverHandler {
        id: pointer

        property point last: Qt.point(NaN, NaN)
        property bool moving: false

        onHoveredChanged: last = Qt.point(NaN, NaN)
        onPointChanged: {
            const at = point.scenePosition;
            const moved = !isNaN(last.x) && (at.x !== last.x || at.y !== last.y);
            last = Qt.point(at.x, at.y);
            if (!hovered || !moved)
                return;
            const y = point.position.y + scroller.contentY;
            for (let index = 0; index < root.entries.length; index++) {
                const item = items.itemAt(index);
                if (!item || y < item.y || y >= item.y + item.height || !root.takes(index))
                    continue;
                moving = true;
                root.pointed = true;
                root.currentIndex = index;
                moving = false;
                return;
            }
        }
    }

    Flickable {
        id: scroller

        width: root.width
        height: root.height
        contentWidth: root.width
        contentHeight: column.implicitHeight
        readonly property var probe: interactive ? ({
                role: "scroll"
            }) : null

        interactive: root.scrolls
        clip: interactive
        boundsBehavior: Flickable.StopAtBounds

        K.Stack {
            id: column

            probe: root.bare ? null : ({
                    role: "component",
                    name: "Menu",
                    variant: "",
                    fixed: {
                        width: false,
                        height: false
                    }
                })

            leftPadding: root.inset
            rightPadding: root.inset
            topPadding: root.inset
            bottomPadding: root.inset

            width: root.width
            fill: true
            onImplicitHeightChanged: Qt.callLater(root.reveal)

            Repeater {
                id: items

                model: root.entries

                K.MenuItem {
                    required property var modelData
                    required property int index

                    text: modelData.text ?? ""
                    description: modelData.description ?? ""
                    trailing: modelData.trailing ?? ""
                    picked: index === root.picked
                    heading: modelData.heading ?? ""
                    picture: modelData.picture ?? ""
                    lifted: modelData.lifted ?? false
                    initial: modelData.initial ?? false
                    submenu: modelData.submenu ?? false
                    pointed: root.pointed && index === root.currentIndex
                    icon: modelData.icon ?? ""
                    value: modelData.value ?? ""
                    shortcut: modelData.shortcut ?? []
                    checkable: modelData.checkable ?? false
                    checked: modelData.checked ?? false
                    danger: modelData.danger ?? false
                    held: modelData.held ?? false
                    hold: modelData.reach ?? 0
                    preview: index === root.taken ? "pressed" : modelData.preview ?? ""
                    keyHolding: root.keyHeld && index === root.currentIndex
                    separator: modelData.separator ?? false
                    enabled: !(modelData.separator ?? false) && !modelData.heading && modelData.enabled !== false
                    highlighted: index === root.currentIndex && !root.pointed
                    onActivated: root.activated(index)
                }
            }
        }
    }
}
