import QtQuick
import KubaOS.Components as K

// A list's rows that scroll, moved through with the keys of docs/DESIGN.md ("The keyboard"): the
// arrows along it, h j k l, Ctrl+j/k, Ctrl+n/p, Home and End, Page Up and Page Down, and Enter
// once per press. Plain letters are skipped when `vimKeys` is false, and Home and End when
// `fieldKeys` is true: a text field that forwards its keys here keeps both.
// Its rows are 4 apart, as a rule `ListRow`s in a `ScrollingList`'s well, as in a `List`; the
// current row shows itself selected while `highlightShown`, by
// `selected: ListView.isCurrentItem && ListView.view.highlightShown`.
// A list that sets `highlightFollowsCurrentItem: false` scrolls only for the keys: they bring the
// row they select into view, and a current row the model moves takes the view nowhere.
// The row the keys reach stops clear of the view's edges by its margins, the well's padding.
ListView {
    id: root

    // Whether plain h j k l move the selection.
    property bool vimKeys: true
    // Whether a text field forwards its keys here, which keeps Home and End for its caret.
    property bool fieldKeys: false
    // Whether the current row shows as selected: while the list has the keyboard, as a rule.
    property bool highlightShown: true
    // Whether the row at an index can be selected; a list with section labels skips them.
    property var selectable: index => true

    // How far clear of the view's foot the row the keys reach stops: a row that carries the gap
    // after it is that much clearer already.
    property real clearBelow: bottomMargin

    signal activated(int index)

    clip: true
    activeFocusOnTab: true
    boundsBehavior: Flickable.StopAtBounds
    spacing: K.Tokens.space.s4
    preferredHighlightBegin: topMargin
    preferredHighlightEnd: height - clearBelow
    highlightRangeMode: highlightFollowsCurrentItem && topMargin > 0 && orientation === ListView.Vertical ? ListView.ApplyRange : ListView.NoHighlightRange

    // HAZARD: no `add` transition on opacity; a new row shows at once. A model change that reaches
    // a row mid-fade cancels the view's transition and leaves the opacity where the fade was. While
    // a Wi-Fi scan re-sorts the list that strands rows near-invisible, as gaps.
    // https://doc.qt.io/qt-6/qml-qtquick-viewtransition.html#handling-interrupted-animations
    displaced: Transition {
        NumberAnimation {
            property: "y"
            duration: K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_decel
        }
    }

    function step(delta: int): void {
        for (let i = 1; i <= count; i++) {
            const next = (currentIndex + delta * i + count * i) % count;
            if (selectable(next)) {
                currentIndex = next;
                return;
            }
        }
    }

    // To row `index`, held to the list's ends: Home, End and a page never wrap round. Onto a row
    // that can't be selected, the nearest one after it that can, else the nearest before.
    function jump(index: int): void {
        const at = Math.max(0, Math.min(count - 1, index));
        for (let i = at; i < count; i++) {
            if (selectable(i)) {
                currentIndex = i;
                return;
            }
        }
        for (let i = at - 1; i >= 0; i--) {
            if (selectable(i)) {
                currentIndex = i;
                return;
            }
        }
    }

    // How many rows a page is: as many as the view shows whole, measured on the selected row, or
    // the first when none is. One while no row has a size yet, so a page never jumps to the end.
    function page(): int {
        const vertical = orientation === ListView.Vertical;
        const item = currentItem ?? itemAtIndex(0);
        const row = (vertical ? item?.height : item?.width) ?? 0;
        if (row <= 0)
            return 1;
        const room = vertical ? height : width;
        return Math.max(1, Math.floor((room + spacing) / (row + spacing)));
    }

    // Returns true when the key was handled, so callers can set event.accepted. Alt+key is the
    // list's owner's: a list that reorders moves its row with Alt+↑ ↓.
    function handleKey(event: KeyEvent): bool {
        if (event.modifiers & Qt.AltModifier)
            return false;
        const ctrl = event.modifiers & Qt.ControlModifier;
        const plain = vimKeys && !ctrl;
        const k = event.key;
        const vertical = orientation === ListView.Vertical;
        const next = vertical ? (k === Qt.Key_Down || (plain && k === Qt.Key_J)) : (k === Qt.Key_Right || (plain && k === Qt.Key_L));
        const previous = vertical ? (k === Qt.Key_Up || (plain && k === Qt.Key_K)) : (k === Qt.Key_Left || (plain && k === Qt.Key_H));
        if (next || (ctrl && (k === Qt.Key_J || k === Qt.Key_N)))
            step(1);
        else if (previous || (ctrl && (k === Qt.Key_K || k === Qt.Key_P)))
            step(-1);
        else if (!fieldKeys && k === Qt.Key_Home)
            jump(0);
        else if (!fieldKeys && k === Qt.Key_End)
            jump(count - 1);
        else if (k === Qt.Key_PageDown)
            jump(currentIndex + page());
        else if (k === Qt.Key_PageUp)
            jump(currentIndex - page());
        else if ((k === Qt.Key_Return || k === Qt.Key_Enter) && currentIndex >= 0 && count > 0) {
            if (!event.isAutoRepeat)
                activated(currentIndex);
            return true;
        } else
            return false;
        reveal();
        return true;
    }

    // The selected row into view, clear of its edges, where the view doesn't follow it by itself.
    function reveal(): void {
        if (highlightFollowsCurrentItem || currentIndex < 0)
            return;
        // The view makes a row that is out of sight only once it is scrolled to.
        positionViewAtIndex(currentIndex, ListView.Contain);
        if (!currentItem || orientation !== ListView.Vertical)
            return;
        const first = currentItem.y - topMargin;
        const last = currentItem.y + currentItem.height + clearBelow - height;
        const end = originY + contentHeight + bottomMargin - height;
        contentY = Math.max(originY - topMargin, Math.min(end, first, Math.max(contentY, last)));
    }

    Keys.onPressed: event => event.accepted = handleKey(event)

    // HAZARD: the list lets go of its model as its context goes. A Loader that closes clears its
    // item's context at once and deletes the item only later, and the rows past the view's edge
    // are made a slice at a time between frames: one still half made is resumed in between and
    // fails with "Object or context destroyed during incubation". Dropping the model cancels it.
    Component.onDestruction: model = null
}
