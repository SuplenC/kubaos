import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import "feed.js" as Feed

// The notifications panel, a card under the bell from the bar to the screen's foot, laid out on a
// `PanelPage`: the title, a line saying how many are new or why they are silenced, and two quiet
// buttons, Do not disturb (filled while on, its card saying why) and Clear all. Under it the
// notifications, New then Earlier, several from one app in a group (`NotificationGroup`), which a
// click, Enter or → opens and ← or Esc closes, one card at a time unfolded to its whole text; the
// keys button floats in the bottom right corner, its card listing the keys.
//
// What was unread when the panel opened stays under New while it shows, so no card changes
// section as it is marked read or its action runs; closing the panel marks everything read.
// Opening it is seeing the popups too: they drop into it as it opens and are read with the rest.
K.Sheet {
    id: root

    // The groups opened in the list, by their rows' keys.
    property var expanded: ({})
    // The row the keyboard is on, by its place among the rows, and the card it is on in an opened
    // group, by its place in the group.
    property int current: -1
    property int inner: 0
    // Whether the keyboard's row shows lit: not until a key has moved it.
    property bool lit: false
    // The notification whose card shows its whole text, null for none.
    property var unfolded: null
    // The ids unread when the panel opened, as a set.
    property var fresh: ({})
    readonly property var sections: Feed.sections(Notifs.history, n => root.fresh[n.id] === true || Notifs.isUnread(n))
    readonly property var rows: Feed.rows(root.sections)
    readonly property var currentRow: root.current >= 0 ? root.rows[root.current] ?? null : null
    readonly property real padding: K.Tokens.space.s16

    function setExpanded(key: string, open: bool): void {
        const next = Object.assign({}, root.expanded);
        if (open)
            next[key] = true;
        else
            delete next[key];
        root.expanded = next;
    }

    // The group of the row the keyboard is on, null on none.
    function currentGroup(): K.NotificationGroup {
        return rowItems.itemAt(root.current)?.group ?? null;
    }

    // The first card row at or past `from` going `step` (1 or -1), or -1 for none.
    function cardRow(from: int, step: int): int {
        for (let at = from; at >= 0 && at < root.rows.length; at += step) {
            if (root.rows[at].kind === "card")
                return at;
        }
        return -1;
    }

    // Puts the keyboard on row `at`, its group's card `card`, in view.
    function land(at: int, card: int): void {
        if (at < 0)
            return;
        root.current = at;
        root.inner = card;
        Qt.callLater(root.keepInView);
    }

    // Opens or closes the current row's group, the keyboard on its first card.
    function openCurrent(open: bool): bool {
        const group = root.currentGroup();
        if (!group?.stacked || group.isOpen === open)
            return false;
        root.setExpanded(root.currentRow.key, open);
        root.inner = 0;
        Qt.callLater(root.keepInView);
        return true;
    }

    // Moves the keyboard one step down (1) or up (-1): card to card inside an opened group, else
    // row to row, up into an opened group landing on its last card.
    function move(step: int): void {
        const group = root.currentGroup();
        if (group?.isOpen && root.inner + step >= 0 && root.inner + step < group.count) {
            root.land(root.current, root.inner + step);
            return;
        }
        const next = root.current < 0 ? root.cardRow(0, 1) : root.cardRow(root.current + step, step);
        if (next < 0)
            return;
        const into = rowItems.itemAt(next)?.group;
        root.land(next, step < 0 && into?.isOpen ? into.count - 1 : 0);
    }

    // Scrolls the body just enough to show the card the keyboard is on.
    function keepInView(): void {
        const row = rowItems.itemAt(root.current);
        const group = row?.group;
        if (!group)
            return;
        const box = group.isOpen ? group.cardRect(root.inner) : Qt.rect(0, 0, group.width, group.height);
        const top = row.y + box.y;
        const bottom = top + box.height;
        const view = Math.max(0, page.height - page.bands);
        const to = page.contentY > top ? top : page.contentY + view < bottom ? bottom - view : page.contentY;
        page.contentY = Math.max(0, Math.min(page.travel, to));
    }

    // Dismisses the card the keyboard is on: one of an opened group, or the whole group.
    function dismissCurrent(): void {
        const group = root.currentGroup();
        if (!group)
            return;
        const at = root.current;
        if (group.isOpen) {
            Notifs.dismissAll([group.items[root.inner]]);
            root.inner = Math.max(0, Math.min(root.inner, group.count - 2));
        } else {
            Notifs.dismissAll(group.items);
        }
        Qt.callLater(() => {
            const here = root.cardRow(Math.min(at, root.rows.length - 1), 1);
            root.land(here >= 0 ? here : root.cardRow(Math.min(at, root.rows.length - 1), -1), root.inner);
        });
    }

    // Which way a key moves along the list: 1, -1, or 0 for a key that doesn't.
    function stepOf(event: KeyEvent): int {
        const ctrl = event.modifiers & Qt.ControlModifier;
        const plain = !ctrl && !(event.modifiers & Qt.AltModifier);
        const k = event.key;
        if (k === Qt.Key_Down || (plain && k === Qt.Key_J) || (ctrl && (k === Qt.Key_J || k === Qt.Key_N)))
            return 1;
        if (k === Qt.Key_Up || (plain && k === Qt.Key_K) || (ctrl && (k === Qt.Key_K || k === Qt.Key_P)))
            return -1;
        return 0;
    }

    contentWidth: page.implicitWidth
    contentHeight: page.implicitHeight
    onOpened: {
        root.land(root.cardRow(0, 1), 0);
        page.contentY = 0;
        list.forceActiveFocus();
    }
    onActiveChanged: {
        if (!root.active)
            Notifs.letGoSeen();
    }
    onShownChanged: {
        if (root.shown) {
            root.fresh = Object.assign({}, Notifs.unreadIds);
            return;
        }
        Notifs.markAllRead();
        root.fresh = {};
        root.expanded = {};
        root.current = -1;
        root.inner = 0;
        root.lit = false;
        root.unfolded = null;
    }

    K.PanelPage {
        id: page

        anchors.fill: parent
        title: "Notifications"
        subtitle: Feed.status(Notifs.unreadCount, Notifs.count, Notifs.dndReason)
        tallest: root.room
        // From the bar to the screen's foot whatever it holds.
        least: root.room
        actions: [
            Item {
                implicitWidth: dnd.implicitWidth
                implicitHeight: dnd.implicitHeight

                K.IconButton {
                    id: dnd

                    readonly property var tip: Feed.dndTip(Notifs.dndReason, Notifs.dndState.sharing)

                    icon: "dark_mode"
                    label: dnd.tip.title
                    kind: Notifs.dnd ? "Filled" : "Text"
                    size: "Sm"
                    explained: true
                    onActivated: Notifs.toggleDnd()
                }

                // Under the button, held to its end: the header leaves no room above it.
                K.Tooltip {
                    title: dnd.tip.title
                    body: dnd.tip.body
                    held: "end"
                    within: page
                    shown: dnd.pointerOver || dnd.focused
                }
            },
            K.IconButton {
                visible: Notifs.count > 0
                icon: "clear_all"
                label: "Clear all"
                kind: "Text"
                size: "Sm"
                onActivated: Notifs.clear()
            }
        ]

        // The list, the body's one stop for the keyboard.
        Item {
            id: list

            readonly property bool shownLit: root.lit && list.activeFocus
            // The group whose preview shows, and its row.
            property K.NotificationGroup lifted: null
            property Item liftedRow: null

            width: parent.width
            height: column.height
            visible: root.rows.length > 0
            activeFocusOnTab: true

            Keys.onPressed: event => {
                const step = root.stepOf(event);
                const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter;
                if (step !== 0) {
                    root.lit = true;
                    root.move(step);
                } else if (enter && (event.modifiers & Qt.ShiftModifier)) {
                    if (!event.isAutoRepeat)
                        root.currentGroup()?.runMain();
                } else if (enter || event.key === Qt.Key_Space) {
                    root.lit = true;
                    if (!event.isAutoRepeat)
                        root.currentGroup()?.press();
                } else if (event.key === Qt.Key_Right || event.key === Qt.Key_L) {
                    root.lit = true;
                    root.openCurrent(true);
                } else if (event.key === Qt.Key_Left || event.key === Qt.Key_H) {
                    root.lit = true;
                    root.openCurrent(false);
                } else if (event.key === Qt.Key_Delete) {
                    root.dismissCurrent();
                } else if (event.key === Qt.Key_D && event.modifiers === Qt.NoModifier) {
                    Notifs.toggleDnd();
                } else if (event.key === Qt.Key_Escape && (root.unfolded !== null || root.currentGroup()?.isOpen)) {
                    // Esc folds an unfolded card first, then closes an opened group; with neither
                    // it goes on to close the panel.
                    if (root.unfolded !== null)
                        root.unfolded = null;
                    else
                        root.openCurrent(false);
                } else {
                    return;
                }
                event.accepted = true;
            }

            Column {
                id: column

                width: list.width
                spacing: K.Tokens.space.s8

                Repeater {
                    id: rowItems

                    model: ScriptModel {
                        values: root.rows
                        objectProp: "key"
                    }

                    delegate: Item {
                        id: row

                        required property var modelData
                        required property int index
                        readonly property bool label: row.modelData.kind === "label"
                        readonly property K.NotificationGroup group: row.label ? null : loader.item

                        width: column.width
                        height: row.label ? K.Tokens.type.label.line + (row.index > 0 ? K.Tokens.space.s8 : 0) : (loader.item?.implicitHeight ?? 0)
                        z: row.group?.raised ? 1 : 0
                        // Every other row sits back behind a group's preview, and goes where the
                        // preview covers it.
                        opacity: list.lifted && list.liftedRow && list.lifted !== row.group ? Feed.behind(row.y, row.y + row.height, list.liftedRow.y, list.liftedRow.y + list.lifted.extent, list.lifted.recede, K.Tokens.opacity.recede) : 1

                        K.Text {
                            y: row.height - height
                            visible: row.label
                            text: row.modelData.text ?? ""
                            style: K.Tokens.type.label
                            color: K.Tokens.color.on_surface_variant
                        }

                        Loader {
                            id: loader

                            width: row.width
                            active: !row.label

                            sourceComponent: K.NotificationGroup {
                                id: group

                                items: row.modelData.items
                                open: root.expanded[row.modelData.key] === true
                                selected: root.current === row.index && list.shownLit
                                current: root.current === row.index ? root.inner : -1
                                onOpenRequested: open => {
                                    root.setExpanded(row.modelData.key, open);
                                    root.current = row.index;
                                    root.inner = 0;
                                }
                                onRaisedChanged: {
                                    if (group.raised) {
                                        list.lifted = group;
                                        list.liftedRow = row;
                                    } else if (list.lifted === group) {
                                        list.lifted = null;
                                        list.liftedRow = null;
                                    }
                                }
                                Component.onDestruction: {
                                    if (list.lifted !== group)
                                        return;
                                    list.lifted = null;
                                    list.liftedRow = null;
                                }

                                delegate: NotificationCard {
                                    required property int index

                                    notification: group.items[index] ?? null
                                    items: group.standing[index] ?? []
                                    unfolded: root.unfolded !== null && root.unfolded === notification
                                    onUnfoldRequested: open => root.unfolded = open ? notification : null
                                    onMenuRequested: at => menu.open(notification, at)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Nothing at all: one quiet line in the middle of the body's room.
        Item {
            width: parent.width
            height: Math.max(0, root.room - K.Tokens.size.control_sm * 4)
            visible: root.rows.length === 0

            K.Text {
                x: K.Look.centre(parent.width - width, root.dpr)
                y: K.Look.centre(parent.height - height, root.dpr)
                text: "Nothing new."
                style: K.Tokens.type.body
                color: K.Tokens.color.on_surface_variant
            }
        }
    }

    // The keys, floating in the bottom right corner over the list, their card above them held to
    // their end. Not a Tab stop: the keys are what the card lists.
    Item {
        z: 2
        x: page.width - root.padding - width
        y: page.height - root.padding - height
        implicitWidth: keys.implicitWidth
        implicitHeight: keys.implicitHeight

        K.IconButton {
            id: keys

            icon: "keyboard"
            label: "Keys"
            kind: "Tonal"
            size: "Sm"
            explained: true
            activeFocusOnTab: false
        }

        K.Tooltip {
            title: "Keys"
            held: "end"
            within: page
            shown: keys.pointerOver

            K.Stack {
                gap: K.Tokens.space.s8

                K.KeyHints {
                    hints: [["↑ ↓", "Move"], ["↵", "Unfold or open"]]
                }

                K.KeyHints {
                    hints: [["⇧↵", "Run its main action"]]
                }

                K.KeyHints {
                    hints: [["→ ←", "Open or close a group"]]
                }

                K.KeyHints {
                    hints: [["Del", "Dismiss"], ["D", "Do not disturb"]]
                }

                K.KeyHints {
                    hints: [["Esc", "Fold, close or leave"]]
                }
            }
        }
    }

    NotificationMenu {
        id: menu

        held: root.shown
    }
}
