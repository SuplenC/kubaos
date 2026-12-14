import QtQuick
import KubaOS.Components as K

// Readings in columns: `kubaos-ui`'s `table::table`. A header naming `columns`
// (`[{ title, weight, numeric }]`, each a share of the width), then a compact `TableRow` per
// entry of `rows` (`[{ cells, selected }]`, and the `preview` a sample pins). A press on a row
// sends `activated` with its index.
//
// It is never narrower than its columns need to hold their widest numbers (`narrowest`): in less
// room it keeps that width, and its place scrolls or cuts it.
//
// It is one stop for Tab. The keyboard lands on the row it was last on, else the picked one, else
// the first, and moves with ↑ ↓ (and j k, Ctrl+J/K/N/P), wrapping round, Home and End; the pointer
// moving onto a row puts it there quietly, and Enter presses it, once per press.
Item {
    id: root

    property var columns: []
    property var rows: []
    // The row the keyboard is on, or -1.
    property int currentIndex: -1
    // The pointer put the keyboard where it is, so its row shows quiet.
    property bool pointed: false
    // Whether it has the keyboard; Qt's focus by default, or the app's where it owns focus.
    property bool focused: root.activeFocus
    // Enter is down on the row the keyboard is on.
    property bool keyDown: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    signal activated(int index)

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The least width, its ends included. The columns keep their shares, so the numbers widest for
    // their column's share set it; words end in an ellipsis and ask for nothing.
    readonly property real narrowest: {
        const weights = root.columns.map(column => Math.max(column.weight, 1));
        const sum = weights.reduce((total, weight) => total + weight, 0);
        const needed = root.columns.map((column, at) => column.numeric ? K.Look.snapUp(root.widestNumber(column, at) * sum / weights[at], root.dpr) : 0);
        const gaps = K.Look.snap(Tokens.space.s12, root.dpr) * Math.max(weights.length - 1, 0);
        return Math.max(0, ...needed) + gaps + Tokens.space.s12 * 2;
    }
    readonly property bool fillWidth: true
    readonly property var probe: ({
            role: "component",
            name: "Table",
            variant: "",
            fixed: {
                width: false,
                height: false
            }
        })

    // Lays its rows out, its owner having just given it a width: `narrowest` where that is less.
    function relayout(): void {
        if (root.width < root.narrowest)
            root.width = root.narrowest;
        column.relayout();
    }

    // How wide the widest of `column`'s numbers and its title is, the `at`th column's.
    function widestNumber(column: var, at: int): real {
        const measured = (style, words) => K.Advances.of(style, /[^\x00-\x7f]/.test(words), words);
        const numbers = root.rows.map(row => measured(Tokens.type.mono_large, row.cells[at] ?? ""));
        return K.Look.snapUp(Math.max(measured(Tokens.type.label, column.title), ...numbers), root.dpr);
    }

    function moveTo(index: int): void {
        root.pointed = false;
        root.keyDown = false;
        root.currentIndex = index;
    }

    implicitHeight: column.implicitHeight
    activeFocusOnTab: root.rows.length > 0
    Accessible.role: Accessible.Table

    onActiveFocusChanged: {
        root.keyDown = false;
        if (!root.activeFocus)
            root.moveTo(-1);
        else if (root.currentIndex < 0 || root.currentIndex >= root.rows.length)
            root.moveTo(Math.max(0, root.rows.findIndex(row => row.selected)));
    }

    Keys.onPressed: event => {
        const count = root.rows.length;
        if (count === 0)
            return;
        const k = event.key;
        const ctrl = event.modifiers & Qt.ControlModifier;
        if (k === Qt.Key_Down || k === Qt.Key_J || (ctrl && k === Qt.Key_N))
            root.moveTo((root.currentIndex + 1) % count);
        else if (k === Qt.Key_Up || k === Qt.Key_K || (ctrl && k === Qt.Key_P))
            root.moveTo((Math.max(root.currentIndex, 0) - 1 + count) % count);
        else if (k === Qt.Key_Home)
            root.moveTo(0);
        else if (k === Qt.Key_End)
            root.moveTo(count - 1);
        else if (k === Qt.Key_Return || k === Qt.Key_Enter) {
            if (!event.isAutoRepeat && root.currentIndex >= 0) {
                root.pointed = false;
                root.keyDown = true;
                root.activated(root.currentIndex);
            }
        } else
            return;
        event.accepted = true;
    }
    Keys.onReleased: event => {
        if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && !event.isAutoRepeat)
            root.keyDown = false;
    }

    // Only a pointer that moves takes the keyboard: rows that come under a resting one leave it
    // where it is.
    HoverHandler {
        id: pointer

        property point last: Qt.point(NaN, NaN)

        onHoveredChanged: {
            last = Qt.point(NaN, NaN);
            if (!hovered && !root.focused)
                root.currentIndex = -1;
        }
        onPointChanged: {
            const at = point.scenePosition;
            const moved = !isNaN(last.x) && (at.x !== last.x || at.y !== last.y);
            last = Qt.point(at.x, at.y);
            if (!hovered || !moved)
                return;
            const y = point.position.y;
            for (let index = 0; index < items.count; index++) {
                const item = items.itemAt(index);
                if (!item || y < item.y || y >= item.y + item.height)
                    continue;
                root.moveTo(index);
                root.pointed = true;
                return;
            }
        }
    }

    K.Stack {
        id: column

        width: Math.max(root.width, root.narrowest)
        fill: true
        probe: null

        Item {
            id: header

            readonly property bool fillWidth: true

            implicitHeight: titles.implicitHeight + Tokens.space.s4 * 2

            K.TableCells {
                id: titles

                x: Tokens.space.s12
                y: Tokens.space.s4
                width: header.width - Tokens.space.s12 * 2
                header: true
                columns: root.columns
                words: root.columns.map(column => column.title)
            }
        }

        // A row per entry, by count: new readings refill the rows there are, and only a count that
        // changes makes or drops one. A list as the model would make every row again each time.
        Repeater {
            id: items

            model: root.rows.length

            K.TableRow {
                required property int index
                readonly property bool current: root.focused && index === root.currentIndex

                columns: root.columns
                cells: root.rows[index]?.cells ?? []
                selected: root.rows[index]?.selected ?? false
                preview: root.rows[index]?.preview ?? (current && root.pointed ? "hovered" : "")
                focused: current && !root.pointed
                keyDown: current && root.keyDown
                signs: root.signs
                onActivated: root.activated(index)
            }
        }
    }
}
