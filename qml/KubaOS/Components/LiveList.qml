import QtQuick
import KubaOS.Components as K

// A list a scan updates while it shows, which never jumps (docs/DESIGN.md, "Motion"): `ListRows`
// whose rows come from `rows`, each `{ key, kind, folded, ... }` with the same roles, kept in step
// by key (`Keyed`), so only what changed changes. Its delegates are `LiveRow`s: a row that arrives
// opens its room and fades in, one that leaves fades and gives its room back, taking no press
// while it goes, and one that changes place glides there. The keyboard skips the rows whose
// `kind` is neither "row" nor "disclosure" (section labels, a note), and the drawer while it is
// closed.
//
// The `folded` rows, which come last, are a drawer under the "disclosure" line before them,
// open while `unfolded`. Opening, its bottom edge slides down from the line over `medium`,
// uncovering rows that stay where they are, and the rows fade in together, a `micro` after the
// edge starts; closing, the edge slides back up to the line as the rows fade out together. With
// reduced motion it opens and closes at once. The rows stay in the model either way, so the
// drawer is no stream of arrivals and leaves, and nothing above its edge moves.
//
// The row under the pointer is held still: the list scrolls with the rooms that open and close
// above it, or, where it can't scroll that far or the row itself would move or leave, the update
// waits until the pointer leaves the row. The keyboard holds nothing. What the person's own press
// changed shows at once: the update that takes away the row last pressed, or moves it to another
// place or under another label, is the press's answer (its × forgot it, or its network connected
// and goes to the top), and holds no row still.
//
// Besides that it scrolls only when the person scrolls it, or moves the selection with the keys: a scan moves
// the current row as it re-sorts, and a view that followed it would carry the Known rows out of
// sight.
//
// Each row carries the 4 after it, so a leaving row gives back its gap with its room, and the
// list's bottom margin is `space.s4` more. With no height of its own (`grows`) it is as tall as its
// rows, in a `List`'s well, and what holds the well scrolls.
K.ListRows {
    id: root

    property var rows: []
    // The rows the list shows: `rows`, or the ones before an update that waits.
    property var kept: []
    // Whether an update waits for the pointer to leave the row it is on.
    property bool waiting: false
    // The key of the row last pressed, until an update answers it; none where it is undefined.
    property var pressedKey: undefined
    // Whether changes animate: only while the list shows, so an update nobody sees draws nothing.
    readonly property bool animated: root.visible
    // Whether the drawer is open.
    property bool unfolded: true
    // As tall as its rows, scrolling nothing itself.
    property bool grows: false
    readonly property bool fillWidth: true
    // Where the drawer's edge is, from 0 at its line to 1 under its last row.
    property real drawerEdge: 1
    // How much the drawer's rows show, which runs a little behind the edge as it opens.
    property real drawerShown: 1
    // The drawer's first row and how many it holds, which place its edge on its rows.
    readonly property int drawerStart: root.kept.findIndex(row => row.folded === true)
    readonly property int drawerCount: root.kept.reduce((count, row) => count + (row.folded === true ? 1 : 0), 0)
    // Room after the list's end, where the person had scrolled into a drawer that then closed: the
    // view would otherwise be pulled down as the drawer shrinks, its line with it. It goes as they
    // scroll back up.
    property real slack: 0

    // How far the view reaches past the list's end, its bottom margin aside.
    function overshoot(): real {
        return root.contentY + root.height - root.originY - root.contentHeight - K.Tokens.space.s4;
    }

    // The slack a drawer closing from here needs: as far as the view reaches past where the list
    // ends once the drawer's rows have given back their room. A drawer with no row made is below
    // the view, and needs none.
    function slackToClose(): real {
        const row = root.contentItem.children.find(item => item.folds === true && item.uncovered === 1);
        const drawer = row ? root.drawerEdge * root.drawerCount * row.height : 0;
        return Math.max(0, root.overshoot() + drawer);
    }

    function openDrawer(): void {
        closing.stop();
        root.slack = 0;
        if (root.animated && !K.Motion.reduced) {
            opening.restart();
        } else {
            opening.stop();
            root.drawerEdge = 1;
            root.drawerShown = 1;
        }
    }

    function closeDrawer(): void {
        opening.stop();
        if (root.animated && !K.Motion.reduced) {
            root.slack = root.slackToClose();
            closing.restart();
        } else {
            closing.stop();
            root.drawerEdge = 0;
            root.drawerShown = 0;
        }
    }

    function folded(index: int): bool {
        return rowModel.get(index).folded === true && !root.unfolded;
    }

    // The row held still, if any: the one under the pointer. A list as tall as its rows has
    // nothing of its own to scroll, so it holds none.
    function held(): Item {
        if (root.grows || !root.visible)
            return null;
        return root.contentItem.children.find(item => item.pointed === true && root.selectable(item.index)) ?? null;
    }

    // How tall the rooms of `rows` are, each taken to be as tall as another of its kind, or as
    // `row` where the view has made none.
    function roomOf(rows: var, row: Item): real {
        const heights = new Map();
        for (const item of root.contentItem.children) {
            if (item.rowHeight !== undefined && !item.leaving && item.index >= 0 && item.index < root.kept.length)
                heights.set(root.kept[item.index].kind, item.rowHeight);
        }
        return rows.reduce((sum, each) => sum + (each.folded === true && !root.unfolded ? 0 : (heights.get(each.kind) ?? row.rowHeight) + K.Tokens.space.s4), 0);
    }

    // The row at `index` was pressed: with the pointer, Enter or Delete, its × included.
    function press(index: int): void {
        if (root.selectable(index))
            root.pressedKey = root.kept[index]?.key;
    }

    // Whether `rows` takes the row `key` away, or to another place among the rows it keeps.
    function displaces(key: string): bool {
        const before = root.kept.map(each => each.key);
        const after = root.rows.map(each => each.key);
        const place = (keys, others) => keys.filter(each => others.includes(each)).indexOf(key);
        return !after.includes(key) || place(before, after) !== place(after, before);
    }

    // The key of the label `key` falls under in `rows`, if any.
    function section(rows: var, key: string): var {
        const above = rows.slice(0, rows.findIndex(each => each.key === key));
        return above.reverse().find(each => each.kind === "label")?.key;
    }

    // Whether `rows` is what the last press did: the row pressed leaves or changes place.
    function answers(): bool {
        const key = root.pressedKey;
        if (key === undefined || !root.kept.some(each => each.key === key))
            return false;
        return root.displaces(key) || root.section(root.kept, key) !== root.section(root.rows, key);
    }

    // Whether bringing the list to `rows` would move `row` on screen, however the list scrolled.
    function wouldMove(row: Item): bool {
        const from = row.index;
        const key = root.kept[from].key;
        if (root.displaces(key))
            return true;
        const to = root.rows.findIndex(each => each.key === key);
        const shift = root.roomOf(root.rows.slice(0, to), row) - root.roomOf(root.kept.slice(0, from), row);
        if (shift === 0)
            return false;
        const grown = root.roomOf(root.rows, row) - root.roomOf(root.kept, row);
        const top = root.contentY - root.originY + root.topMargin + shift;
        return top < 0 || top > root.contentHeight + grown + root.topMargin + root.bottomMargin - root.height;
    }

    // Brings the list to `rows`, now or once the pointer leaves the row it holds.
    function update(): void {
        const answered = root.answers();
        if (answered)
            root.pressedKey = undefined;
        const row = answered ? null : root.held();
        root.waiting = row !== null && root.wouldMove(row);
        if (root.waiting)
            return;
        following.stop();
        following.row = row;
        following.at = row ? row.y - root.contentY : 0;
        root.kept = root.rows;
        K.Keyed.apply(rowModel, root.kept);
        // Started once the rows' own moves are, so each frame it runs after them.
        root.forceLayout();
        if (row)
            following.start();
        if (!root.selectable(root.currentIndex))
            root.jump(root.currentIndex);
    }

    // Plays the update that waited, unless a row the pointer is on now holds it too.
    function release(): void {
        if (root.waiting)
            root.update();
    }

    spacing: 0
    highlightFollowsCurrentItem: false
    interactive: !root.grows
    implicitHeight: root.grows ? root.contentHeight - K.Tokens.space.s4 : 0
    topMargin: root.grows ? 0 : K.Tokens.space.s12
    clearBelow: K.Tokens.space.s8
    bottomMargin: root.grows ? -K.Tokens.space.s4 : K.Tokens.space.s4 + root.slack
    selectable: index => index >= 0 && index < rowModel.count && ["row", "disclosure"].includes(rowModel.get(index).kind) && !root.folded(index)
    model: ListModel {
        id: rowModel
    }

    // Arriving and leaving rows animate their own room (`LiveRow`), which the rows around them
    // follow as the view lays out; a view transition on them would fight it.
    displaced: null
    move: Transition {
        NumberAnimation {
            property: "y"
            duration: K.Motion.reduced ? 0 : K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_decel
        }
    }
    // HAZARD: a move that reaches a row mid-fade stops the fade where it was; the moving rows
    // finish it, or a scan that re-sorts the list strands rows near-invisible, as gaps.
    // https://doc.qt.io/qt-6/qml-qtquick-viewtransition.html#handling-interrupted-animations
    moveDisplaced: Transition {
        NumberAnimation {
            property: "y"
            duration: K.Motion.reduced ? 0 : K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_decel
        }
        NumberAnimation {
            property: "shown"
            to: 1
            duration: K.Tokens.duration.medium
        }
    }

    // Scrolls the list with the held row while the rooms above it open and close.
    FrameAnimation {
        id: following

        property Item row: null
        // Where the row shows in the view.
        property real at: 0

        onTriggered: {
            // The rooms have moved on this frame; the rows take their places only as it is laid out.
            root.forceLayout();
            if (following.row)
                root.contentY = following.row.y - following.at;
            // A room opens within `medium`; with reduced motion one closes only after it.
            if (following.elapsedTime > 2 * K.Tokens.duration.medium / 1000)
                following.stop();
        }
    }

    // The drawer's moves are started on `unfolded`, not run as Behaviors: a Behavior's curve and
    // delay bound to `unfolded` may still hold the last move's when it starts.
    ParallelAnimation {
        id: opening

        NumberAnimation {
            target: root
            property: "drawerEdge"
            to: 1
            duration: K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_decel
        }

        SequentialAnimation {
            // The rows wait for the edge to start uncovering them.
            PauseAnimation {
                duration: K.Tokens.duration.micro
            }

            NumberAnimation {
                target: root
                property: "drawerShown"
                to: 1
                duration: K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }
    }

    ParallelAnimation {
        id: closing

        NumberAnimation {
            target: root
            property: "drawerEdge"
            to: 0
            duration: K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_accel
        }

        NumberAnimation {
            target: root
            property: "drawerShown"
            to: 0
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_accel
        }
    }

    onUnfoldedChanged: {
        if (root.unfolded)
            root.openDrawer();
        else
            root.closeDrawer();
        // The selection leaves a drawer that closes, for its line.
        if (!root.selectable(root.currentIndex))
            root.jump(root.currentIndex);
    }
    onContentYChanged: root.slack = Math.max(0, Math.min(root.slack, root.overshoot()))

    // The owner's own handlers of these run after them, and may change the rows at once.
    onActivated: index => root.press(index)
    Keys.onDeletePressed: root.press(root.currentIndex)

    onMovementStarted: following.stop()
    onVisibleChanged: {
        root.pressedKey = undefined;
        root.release();
    }
    onRowsChanged: root.update()
    Component.onCompleted: {
        root.drawerEdge = root.unfolded ? 1 : 0;
        root.drawerShown = root.drawerEdge;
        root.kept = root.rows;
        K.Keyed.apply(rowModel, root.kept);
    }
}
