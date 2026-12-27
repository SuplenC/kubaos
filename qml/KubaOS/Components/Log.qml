import QtQuick
import KubaOS.Components as K

// The log behind an error or a progress bar, `mono`, newest line at the bottom, in a sunken well
// of its own: `kubaos-ui`'s `error::log`. The caller sets its height, a size token;
// `Tokens.size.log` is the one the specimen and Kōbō use.
//
// It never jumps: at its end it follows its newest line; scrolled up, what is read holds still as
// lines arrive below it and as lines leave from its top (`first`). Its words select with a drag,
// and copy. A stop for Tab, its edge lit: ↑ ↓ (and k j) scroll a line, Page Up and Page Down a
// page less a line, Home and End to its ends, Ctrl+A selects it all and Ctrl+C copies.
Item {
    id: root

    // Each line as `{ level, text }`; the level is `error`, `warn`, `step`, `info` or `debug`.
    property var lines: []
    // How many lines before its first have left it: a log that keeps its newest few hundred gives
    // the room of those that leave back without moving what is read.
    property int first: 0
    // Each line on one line, the log scrolling across too, rather than breaking between words.
    property bool unwrapped: false
    // How far down it starts scrolled, 0 to 1 of the way, or -1 for at its newest line.
    property real down: -1
    // Whether the keyboard is on it; Qt's focus by default, or the app's where it owns focus. A
    // press takes the focus without lighting the edge.
    property bool focused: root.activeFocus && !root.clicked
    // Its thumb shown as under the pointer, a sample's.
    property bool thumbLit: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property QtObject style: Tokens.type.mono
    // How far it can scroll.
    readonly property real reach: Math.max(0, scroller.contentHeight - scroller.height)
    // Whether it follows its newest line rather than holding still.
    property bool follows: root.down < 0
    // It has been scrolled, and so is no longer where it starts.
    property bool scrolled: false
    // A press took the focus, and no key has come since.
    property bool clicked: false
    // Where a selection starts and where it has been dragged to, each a place in the lines,
    // `{ line, at }`; null for none.
    property var from: null
    property var to: null
    // The selection's two ends, the earlier first, if it holds anything.
    readonly property var selection: {
        if (!root.from || !root.to || (root.from.line === root.to.line && root.from.at === root.to.at))
            return null;
        return root.before(root.from, root.to) ? [root.from, root.to] : [root.to, root.from];
    }
    readonly property var probe: ({
            role: "component",
            name: "Log",
            variant: "",
            fixed: {
                width: false,
                height: false
            }
        })

    // What it held when last laid out, to tell what left: its first line's place in the whole log,
    // and how tall each line is.
    readonly property QtObject held: QtObject {
        property int first: 0
        property var heights: []
    }

    function colour(level: string): color {
        const c = Tokens.color;
        switch (level) {
        case "error":
            return c.error;
        case "warn":
            return c.warning;
        case "step":
            return c.cold;
        case "debug":
            return c.on_surface_variant;
        default:
            return c.on_surface;
        }
    }

    function before(one: var, other: var): bool {
        return one.line < other.line || (one.line === other.line && one.at < other.at);
    }

    // Moves to `top`, following the newest line from there when that is the end; whether it moved.
    function scrollTo(top: real): bool {
        const before = scroller.contentY;
        root.scrolled = true;
        scroller.contentY = Math.max(0, Math.min(root.reach, top));
        root.follows = scroller.contentY >= root.reach - 1;
        return scroller.contentY !== before;
    }

    function scrollAcross(left: real): bool {
        const before = scroller.contentX;
        scroller.contentX = Math.max(0, Math.min(scroller.contentWidth - scroller.width, left));
        return scroller.contentX !== before;
    }

    // Its size or its lines' changed: it is at its end, where a sample starts it, or where it was.
    function settle(): void {
        if (root.down >= 0 && !root.scrolled)
            scroller.contentY = K.Look.snap(root.reach * root.down, root.dpr);
        else
            scroller.contentY = root.follows ? root.reach : Math.min(root.reach, scroller.contentY);
    }

    // The lines before `first` have left: the selection moves up with its lines, and what is read
    // stays where it is.
    function drop(): void {
        const gone = root.first - root.held.first;
        root.held.first = root.first;
        if (gone <= 0)
            return;
        if (!root.follows)
            scroller.contentY = Math.max(0, scroller.contentY - root.held.heights.slice(0, gone).reduce((sum, height) => sum + height, 0));
        const up = place => place && place.line >= gone ? {
            line: place.line - gone,
            at: place.at
        } : place && {
            line: 0,
            at: 0
        };
        root.from = up(root.from);
        root.to = up(root.to);
    }

    function remember(): void {
        const heights = [];
        for (let index = 0; index < rows.count; index++)
            heights.push(rows.itemAt(index)?.implicitHeight ?? 0);
        root.held.heights = heights;
    }

    // Where each of `line`'s lines of words starts in its text, which lost the space at each break.
    function starts(line: K.Text): var {
        let at = 0;
        return line.lines.map(run => {
            const start = Math.max(at, line.text.indexOf(run.text, at));
            at = start + run.text.length;
            return start;
        });
    }

    // How far along its line `words`, the start of one of `line`'s, reach. Measured rather than
    // counted: a glyph mono lacks comes from another font, as wide as it is there.
    function along(line: K.Text, words: string): real {
        return K.Advances.of(root.style, line.shaped, words);
    }

    // How many of `words`, one of `line`'s lines, are before `x`: up to the gap nearest it.
    function nearest(line: K.Text, words: string, x: real): int {
        const start = line.longest(words, x, kept => root.along(line, kept));
        const next = start + (Array.from(words.slice(start.length))[0] ?? "");
        return x - root.along(line, start) < root.along(line, next) - x ? start.length : next.length;
    }

    // The place in the lines under `x` and `y` in the well.
    function hit(x: real, y: real): var {
        const left = x + scroller.contentX;
        const top = y + scroller.contentY;
        let place = {
            line: 0,
            at: 0
        };
        for (let index = 0; index < rows.count; index++) {
            const line = rows.itemAt(index);
            if (!line || top < line.y)
                break;
            const down = Math.max(0, Math.min(line.lines.length - 1, Math.floor((top - line.y) / root.style.line)));
            const run = line.lines[down];
            place = {
                line: index,
                at: root.starts(line)[down] + root.nearest(line, run.text, left - line.x)
            };
        }
        return place;
    }

    // The characters of line `index` selected, `[from, to]`, or null.
    function selected(index: int): var {
        const ends = root.selection;
        if (!ends || index < ends[0].line || index > ends[1].line)
            return null;
        const whole = root.lines[index]?.text.length ?? 0;
        return [index === ends[0].line ? ends[0].at : 0, index === ends[1].line ? Math.min(ends[1].at, whole) : whole];
    }

    // The boxes over what is selected of `line`, the one at `index`.
    function highlights(line: K.Text, index: int): var {
        const cut = root.selected(index);
        if (!cut)
            return [];
        const starts = root.starts(line);
        return line.lines.map((run, down) => {
            const length = run.text.length;
            const from = Math.max(0, Math.min(length, cut[0] - starts[down]));
            const to = Math.max(0, Math.min(length, cut[1] - starts[down]));
            const left = root.along(line, run.text.slice(0, from));
            return {
                x: left,
                y: down * root.style.line,
                width: root.along(line, run.text.slice(0, to)) - left
            };
        }).filter(box => box.width > 0);
    }

    function selectAll(): void {
        const last = root.lines.length - 1;
        root.from = last < 0 ? null : {
            line: 0,
            at: 0
        };
        root.to = last < 0 ? null : {
            line: last,
            at: root.lines[last].text.length
        };
    }

    function copy(): void {
        const ends = root.selection;
        if (!ends)
            return;
        const words = [];
        for (let index = ends[0].line; index <= ends[1].line; index++) {
            const cut = root.selected(index);
            words.push(root.lines[index]?.text.slice(cut[0], cut[1]) ?? "");
        }
        clipboard.text = words.join("\n");
        clipboard.selectAll();
        clipboard.copy();
        clipboard.clear();
    }

    implicitHeight: Tokens.size.log
    activeFocusOnTab: true
    Accessible.role: Accessible.List
    Accessible.name: "Log"

    onActiveFocusChanged: {
        if (!root.activeFocus) {
            root.clicked = false;
            root.from = null;
            root.to = null;
        }
    }
    onFirstChanged: root.drop()
    onLinesChanged: Qt.callLater(root.remember)
    onReachChanged: root.settle()
    Component.onCompleted: {
        root.held.first = root.first;
        root.settle();
    }

    Keys.onPressed: event => {
        const k = event.key;
        const line = root.style.line;
        const page = scroller.height - line;
        if (event.modifiers & Qt.ControlModifier) {
            if (k === Qt.Key_A)
                root.selectAll();
            else if (k === Qt.Key_C)
                root.copy();
            else
                return;
            event.accepted = true;
            return;
        }
        if (k === Qt.Key_Down || k === Qt.Key_J)
            root.scrollTo(scroller.contentY + line);
        else if (k === Qt.Key_Up || k === Qt.Key_K)
            root.scrollTo(scroller.contentY - line);
        else if (k === Qt.Key_PageDown)
            root.scrollTo(scroller.contentY + page);
        else if (k === Qt.Key_PageUp)
            root.scrollTo(scroller.contentY - page);
        else if (k === Qt.Key_Home)
            root.scrollTo(0);
        else if (k === Qt.Key_End)
            root.scrollTo(root.reach);
        else
            return;
        root.clicked = false;
        event.accepted = true;
    }

    // Only a text field can put words on the clipboard.
    TextEdit {
        id: clipboard

        visible: false
    }

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: K.Look.alpha(Tokens.color.surface_container_lowest, Tokens.opacity.log)
    }

    Flickable {
        id: scroller

        readonly property var probe: ({
                role: "scroll",
                across: root.unwrapped
            })

        anchors.fill: parent
        contentWidth: column.width
        contentHeight: column.implicitHeight
        clip: true
        // A drag selects; the wheel scrolls it through `pointer`.
        interactive: false

        K.Stack {
            id: column

            width: root.unwrapped ? Math.max(scroller.width, column.implicitWidth) : scroller.width
            room: root.unwrapped ? Infinity : scroller.width
            fill: !root.unwrapped
            leftPadding: Tokens.space.s16
            rightPadding: Tokens.space.s16
            topPadding: Tokens.space.s12
            bottomPadding: Tokens.space.s12
            onImplicitHeightChanged: Qt.callLater(root.remember)

            // A row per line, by count: lines that arrive as others leave refill the rows there are.
            Repeater {
                id: rows

                model: root.lines.length

                K.Text {
                    id: line

                    required property int index
                    readonly property string level: root.lines[index]?.level ?? "info"
                    // As wide as the well, whatever its longest line comes to.
                    readonly property bool fillWidth: !root.unwrapped

                    text: root.lines[index]?.text ?? ""
                    style: root.style
                    color: root.colour(level)

                    Repeater {
                        model: root.highlights(line, line.index)

                        Rectangle {
                            required property var modelData

                            x: modelData.x
                            y: modelData.y
                            z: -1
                            width: modelData.width
                            height: root.style.line
                            color: K.Look.alpha(Tokens.color.primary, Tokens.opacity.selection)
                        }
                    }
                }
            }
        }
    }

    MouseArea {
        id: pointer

        // How many lines a notch of the wheel scrolls.
        readonly property int notch: 3

        anchors.fill: parent
        cursorShape: Qt.IBeamCursor
        onPressed: mouse => {
            if (!root.activeFocus) {
                root.clicked = true;
                root.forceActiveFocus(Qt.MouseFocusReason);
            }
            root.from = root.hit(mouse.x, mouse.y);
            root.to = root.from;
        }
        onPositionChanged: mouse => {
            root.to = root.hit(mouse.x, mouse.y);
            // Dragged past an edge, it scrolls by as much.
            const past = Math.max(0, mouse.y - height) + Math.min(0, mouse.y);
            if (past !== 0)
                root.scrollTo(scroller.contentY + past);
        }
        onWheel: wheel => {
            const step = pointer.notch * root.style.line / 120;
            const by = wheel.pixelDelta.x !== 0 || wheel.pixelDelta.y !== 0 ? wheel.pixelDelta : Qt.point(wheel.angleDelta.x * step, wheel.angleDelta.y * step);
            const across = wheel.modifiers & Qt.ShiftModifier && by.x === 0;
            const wide = root.scrollAcross(scroller.contentX - (across ? by.y : by.x));
            const high = !across && root.scrollTo(scroller.contentY - by.y);
            wheel.accepted = wide || high;
        }
    }

    // The edge and the thumb lie over the lines that scroll under them.
    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.sunken("soft")
    }

    Rectangle {
        id: thumb

        readonly property real track: root.height - 2 * Tokens.space.s8
        readonly property real tall: Math.max(Tokens.space.s24, thumb.track * scroller.height / Math.max(1, scroller.contentHeight))

        visible: root.reach > 1
        x: root.width - Tokens.space.s4 - width
        y: K.Look.snap(Tokens.space.s8 + (thumb.track - thumb.tall) * (root.reach > 0 ? scroller.contentY / root.reach : 0), root.dpr)
        width: Tokens.size.scrollbar
        height: K.Look.snap(thumb.tall, root.dpr)
        radius: Tokens.radius.full
        color: root.thumbLit || grip.containsMouse || grip.pressed ? Tokens.color.outline : Tokens.color.outline_variant

        Behavior on color {
            ColorAnimation {
                duration: Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }
        }

        MouseArea {
            id: grip

            property real grabbedAt: 0
            property real grabbedTop: 0

            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.ArrowCursor
            onPressed: mouse => {
                grip.grabbedAt = grip.mapToItem(root, mouse.x, mouse.y).y;
                grip.grabbedTop = scroller.contentY;
            }
            onPositionChanged: mouse => {
                if (!grip.pressed)
                    return;
                const moved = grip.mapToItem(root, mouse.x, mouse.y).y - grip.grabbedAt;
                root.scrollTo(grip.grabbedTop + moved / Math.max(1, thumb.track - thumb.tall) * root.reach);
            }
        }
    }

    K.FocusRing {
        shown: root.focused
        signs: root.signs
        controlRadius: Tokens.radius.content
    }
}
