pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// A screen's workspaces on the bar's glass: a row of cells `size.ws_cell` wide whatever their mark,
// so a switch moves nothing, each holding its workspace's mark, the shown one's lit. Only the shell
// draws a bar, so `kubaos-ui` has none. It knows nothing of the compositor: its owner gives it the
// `groups` and acts on chosen(id) and stepped(steps).
//
// The marks (`marks`) are "numbers" (digits, or `kanji`; `onlyCurrent` shows just the shown one's
// at rest), "dots", "dashes" or "dotdash", a dot the shown one stretches into a dash. A number is
// one weight lit or not, with windows or empty, so nothing moves as it changes.
//
// Groups are parted by the bar's hairline, and a borrowed one has a stronger hairline before and
// after it. A group with room ends in its `+`. The `+`s and a borrowed group's name are there only
// while the pointer is on the workspaces: their room opens over `long` and they fade.
//
// Switching, the leaving mark turns off over `short` and the arriving one turns on
// `duration.swap_lag` later, a dash also widening over `medium`. An urgent workspace's mark is lit in
// `error`. A workspace, a group or a name that comes or goes grows in or shrinks out in place, and
// what follows glides, so the title beside them never jumps: each is one entry of a ListModel kept
// in step with the groups, so its item lives on rather than being made again.
Item {
    id: root

    // `[{ block, borrowed, name, spaces: [{ id, number, occupied, urgent }], plus }]`, in the bar's
    // order: `number` 1 to 10, and `plus` the id its `+` opens, 0 for a group with no room.
    property var groups: []
    // The shown workspace's id.
    property int active: 0
    property string marks: "dotdash"
    property bool kanji: false
    property bool onlyCurrent: false
    // Whether a borrowed group's name may show: a narrow bar sheds it.
    property bool named: true
    // A state shown whatever the pointer does, `hovered` or `pressed`, the pointer on workspace
    // `pointed`: the specimen's view of them.
    property string preview: ""
    property int pointed: 0
    // Its name, in a hint under it while the pointer is on it, or above it whatever the room.
    property string tooltip: ""
    property bool hintAbove: false

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property int cell: K.Tokens.size.ws_cell
    readonly property bool numbered: root.marks === "numbers"
    readonly property QtObject numeral: root.kanji ? K.Tokens.type.accent : K.Tokens.type.workspace_digit
    readonly property var numerals: ["一", "二", "三", "四", "五", "六", "七", "八", "九", "十"]
    readonly property bool hovered: over.hovered || root.preview !== ""
    // How far the extras' room has opened, and how far they have faded in, 0 to 1.
    property real extras: root.hovered ? 1 : 0
    property real extrasShown: root.hovered ? 1 : 0
    // How long a change of shape takes.
    readonly property int glide: K.Tokens.duration.long
    // The widest a group's name draws before it elides: a short word.
    readonly property real nameMost: K.Tokens.space.s48 * 2
    // How far inside its cell the first workspace's mark starts: the bar spaces its start from the
    // ink, not the cell's edge.
    readonly property real ink: root.numbered ? root.numberRoom(1) : (root.cell - (root.marks === "dashes" ? K.Tokens.size.ws_dash : K.Tokens.size.ws_dot)) / 2
    // Whether the row ends in a borrowed group's own hairline, so the bar draws none after it.
    readonly property bool ruled: root.groups.length > 0 && root.groups[root.groups.length - 1].borrowed === true
    // How wide the row is at rest once every change has settled: what the bar fits it by.
    readonly property real restWidth: root.entries.reduce((sum, entry) => sum + (root.extra(entry.kind, entry.workspace) ? 0 : K.Look.snap(root.widthOf(entry.kind, entry.label, entry.number), root.dpr)), 0)
    readonly property var probe: ({
            role: "component",
            name: "Workspaces",
            variant: root.numbered && root.kanji ? "kanji" : "",
            fixed: {
                width: false,
                height: true
            }
        })

    // What the row draws, in order: `{ key, kind, workspace, number, strong, label, occupied, urgent }`,
    // `kind` "cell", "plus", "gap" (a hairline, `strong` beside a borrowed group), "end" (the one
    // after a borrowed group that ends the row) or "label" (a borrowed group's name).
    readonly property var entries: {
        const result = [];
        const entry = (key, kind, more) => result.push(Object.assign({
                key,
                kind,
                workspace: 0,
                number: 0,
                strong: false,
                label: "",
                occupied: false,
                urgent: false
            }, more));
        root.groups.forEach((group, index) => {
            const borrowed = group.borrowed === true;
            const first = group.spaces[0];
            if (index > 0)
                entry(`gap${group.block}`, "gap", {
                    strong: borrowed || root.groups[index - 1].borrowed === true
                });
            if (borrowed && root.named && (group.name ?? "") !== "")
                entry(`label${group.block}`, "label", {
                    workspace: first.id,
                    number: first.number,
                    label: group.name
                });
            for (const space of group.spaces)
                entry(`${space.id}`, "cell", {
                    workspace: space.id,
                    number: space.number,
                    occupied: space.occupied === true,
                    urgent: space.urgent === true
                });
            if (group.plus > 0)
                entry(`plus${group.block}`, "plus", {
                    workspace: group.plus
                });
            if (borrowed && index === root.groups.length - 1)
                entry(`end${group.block}`, "end", {
                    strong: true
                });
        });
        return result;
    }
    readonly property var roles: ["kind", "workspace", "number", "strong", "label", "occupied", "urgent"]
    // `entries` as text, one line per entry, which `shapes` follows: `entries` is a new array on
    // every evaluation, and the text signals only when what the row draws changes.
    readonly property string entriesText: root.entries.map(entry => [entry.key, ...root.roles.map(role => entry[role])].join("\t")).join("\n")
    // The keys of the entries that have shrunk out, removed together at the end of the turn.
    property var gone: []
    property bool ready: false

    signal chosen(int id)
    // The wheel: 1 to the next workspace, -1 to the previous, per notch.
    signal stepped(int steps)

    // The room a cell leaves before its number, which it centres.
    function numberRoom(number: int): real {
        const words = root.kanji ? root.numerals[number - 1] : `${number}`;
        return (root.cell - K.Advances.of(root.numeral, root.kanji, words)) / 2;
    }

    function labelWidth(label: string): real {
        return Math.min(K.Advances.of(K.Tokens.type.label, /[^\x00-\x7f]/.test(label), label), root.nameMost);
    }

    // An entry's width. A name's is its inset, the name, and the inset again less the room its first
    // cell leaves before the number, so the name sits as far from the number after it as from the
    // hairline.
    function widthOf(kind: string, label: string, number: int): real {
        if (kind === "label") {
            const room = root.numberRoom(number);
            return Math.round(2 * Math.round(room) + root.labelWidth(label) - room);
        }
        return kind === "gap" || kind === "end" ? K.Tokens.space.s20 : root.cell;
    }

    // Whether an entry is there only while the pointer is on the workspaces. The hairline that ends
    // the row always stays: it parts them from what the bar draws next.
    function extra(kind: string, workspace: int): bool {
        if (root.numbered && root.onlyCurrent)
            return kind !== "end" && !(kind === "cell" && workspace === root.active);
        return kind === "plus" || kind === "label";
    }

    // The row of `key` in `shapes`, from row `from` on.
    function indexOfKey(key: string, from: int): int {
        for (let i = from; i < shapes.count; i++) {
            if (shapes.get(i).key === key)
                return i;
        }
        return -1;
    }

    // Brings `shapes` in line with `entries`. An entry that is no longer wanted stays in place,
    // marked leaving, until it has shrunk out. The rows before `at` are placed or leaving, so an
    // entry's row is at `at` or after.
    function sync(): void {
        const wanted = new Set(root.entries.map(entry => entry.key));
        for (let i = 0; i < shapes.count; i++) {
            if (!wanted.has(shapes.get(i).key))
                shapes.setProperty(i, "leaving", true);
        }
        let at = 0;
        for (const entry of root.entries) {
            while (at < shapes.count && !wanted.has(shapes.get(at).key))
                at++;
            const found = root.indexOfKey(entry.key, at);
            if (found < 0) {
                shapes.insert(at, Object.assign({
                    leaving: false
                }, entry));
            } else {
                if (found !== at)
                    shapes.move(found, at, 1);
                const row = shapes.get(at);
                for (const role of root.roles) {
                    if (row[role] !== entry[role])
                        shapes.setProperty(at, role, entry[role]);
                }
                if (row.leaving)
                    shapes.setProperty(at, "leaving", false);
            }
            at++;
        }
    }

    // Removes the entry of `key` once the turn ends, with every other entry that shrank out in it.
    // Its Timer would be deleted inside its own handler, and `Qt.callLater` calls a function asked
    // for several times in a turn only once, with the last arguments.
    function drop(key: string): void {
        root.gone.push(key);
        Qt.callLater(root.dropGone);
    }

    function dropGone(): void {
        const keys = root.gone;
        root.gone = [];
        for (const key of keys) {
            const index = root.indexOfKey(key, 0);
            if (index >= 0 && shapes.get(index).leaving)
                shapes.remove(index);
        }
    }

    implicitWidth: row.implicitWidth
    implicitHeight: K.Tokens.size.bar_row
    onEntriesTextChanged: root.sync()
    Component.onCompleted: {
        root.sync();
        root.ready = true;
    }

    Behavior on extras {
        NumberAnimation {
            duration: K.Motion.reduced ? 0 : root.glide
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_decel
        }
    }

    Behavior on extrasShown {
        NumberAnimation {
            duration: K.Motion.reduced ? 0 : root.glide
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    ListModel {
        id: shapes
    }

    HoverHandler {
        id: over
    }

    WheelHandler {
        onWheel: event => root.stepped(event.angleDelta.y > 0 ? -1 : 1)
    }

    // A positioner, not `K.Row`: the entries glide their widths every frame, and a positioner
    // follows them without running script.
    Row {
        id: row

        y: K.Look.centre(root.height - root.cell, root.dpr)

        Repeater {
            model: shapes

            Entry {}
        }
    }

    Loader {
        anchors.fill: parent
        active: root.tooltip !== ""

        sourceComponent: K.Hint {
            text: root.tooltip
            shown: root.hovered
            above: root.hintAbove
        }
    }

    component Glide: NumberAnimation {
        duration: K.Motion.reduced ? 0 : root.glide
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.emphasized_decel
    }

    // One entry's place in the row, growing in when it appears and shrinking out when it leaves.
    component Entry: Item {
        id: entry

        required property string key
        required property string kind
        required property string label
        required property int workspace
        required property int number
        required property bool strong
        required property bool occupied
        required property bool urgent
        required property bool leaving

        // False until the item exists, so a new one grows from nothing rather than appearing whole.
        property bool appeared: false
        readonly property bool there: entry.appeared && !entry.leaving
        // How far it has grown, and how much of it shows without the pointer.
        property real present: entry.there ? 1 : 0
        property real shown: entry.there ? 1 : 0
        property real stays: root.extra(entry.kind, entry.workspace) ? 0 : 1
        // How much of its room it takes: all of it, or the share the pointer has opened.
        readonly property real room: entry.stays + (1 - entry.stays) * root.extras

        width: K.Look.snap(root.widthOf(entry.kind, entry.label, entry.number) * entry.present * entry.room, root.dpr)
        height: root.cell
        opacity: entry.shown * (entry.stays + (1 - entry.stays) * root.extrasShown)
        clip: true
        Component.onCompleted: entry.appeared = true

        Behavior on present {
            enabled: root.ready

            Glide {}
        }

        Behavior on stays {
            enabled: root.ready

            Glide {}
        }

        Behavior on shown {
            enabled: root.ready

            Glide {
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        Timer {
            running: entry.leaving
            interval: root.glide
            onTriggered: root.drop(entry.key)
        }

        Loader {
            sourceComponent: entry.kind === "gap" || entry.kind === "end" ? rule : entry.kind === "label" ? name : entry.kind === "plus" ? plus : cell
        }

        Component {
            id: rule

            Item {
                width: K.Tokens.space.s20
                height: root.cell

                Rectangle {
                    x: K.Look.centre(parent.width - width, root.dpr)
                    y: K.Look.centre(parent.height - height, root.dpr)
                    width: K.Look.hairline(root.dpr)
                    height: K.Tokens.size.bar_divider
                    color: K.Look.alpha(K.Tokens.color.on_surface, entry.strong ? K.Tokens.opacity.bar_divider_strong : K.Tokens.opacity.bar_divider)
                }
            }
        }

        // The name goes to its group's first workspace, as its first cell does.
        Component {
            id: name

            MouseArea {
                width: root.widthOf(entry.kind, entry.label, entry.number)
                height: root.cell
                cursorShape: Qt.PointingHandCursor
                onClicked: root.chosen(entry.workspace)

                K.Text {
                    x: K.Look.snap(Math.round(root.numberRoom(entry.number)), root.dpr)
                    y: K.Look.centre(root.cell - height, root.dpr)
                    width: Math.min(implicitWidth, K.Look.snapUp(root.nameMost, root.dpr))
                    text: entry.label
                    style: K.Tokens.type.label
                    color: K.Tokens.color.secondary
                    maximumLines: 1
                }
            }
        }

        Component {
            id: plus

            Cell {
                entry: entry
                probe: ({
                        role: "box"
                    })

                K.Icon {
                    x: K.Look.centre(root.cell - width, root.dpr)
                    y: K.Look.centre(root.cell - height, root.dpr)
                    name: "add"
                    size: K.Tokens.icon.s16
                    color: K.Tokens.color.outline
                    opacity: K.Tokens.opacity.placeholder
                }
            }
        }

        Component {
            id: cell

            Cell {
                id: space

                entry: entry

                Mark {
                    entry: entry
                    cell: space
                }
            }
        }
    }

    // A cell: its press target, and the circle behind its mark under the pointer. The shown
    // workspace's takes none: it is where you are.
    component Cell: Item {
        id: cellItem

        required property Entry entry
        property var probe: null
        default property alias content: held.data
        readonly property bool shown: cellItem.entry.kind === "cell" && cellItem.entry.workspace === root.active
        readonly property bool pinned: root.preview !== "" && cellItem.entry.workspace === root.pointed
        readonly property bool down: pointer.pressed || root.preview === "pressed" && cellItem.pinned
        property real hover: !cellItem.shown && (pointer.containsMouse || cellItem.pinned) ? 1 : 0
        property real press: !cellItem.shown && cellItem.down ? 1 : 0

        width: root.cell
        height: root.cell

        Behavior on hover {
            NumberAnimation {
                duration: K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        Behavior on press {
            NumberAnimation {
                duration: K.Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        Rectangle {
            anchors.fill: parent
            visible: cellItem.hover > 0 || cellItem.press > 0
            radius: K.Tokens.radius.full
            color: K.Look.mix(K.Look.alpha(K.Tokens.color.surface_container_high, cellItem.hover), K.Tokens.color.surface_container_highest, cellItem.press)
        }

        Item {
            id: held

            // How far it is dipped: what a geometry dump lays it out without.
            readonly property real drawnScale: held.scale

            anchors.fill: parent
            scale: cellItem.down ? K.Tokens.scale.press_dip : 1

            Behavior on scale {
                NumberAnimation {
                    duration: K.Tokens.duration.micro
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        MouseArea {
            id: pointer

            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.chosen(cellItem.entry.workspace)
        }
    }

    // A workspace's mark, lit as far as `lit` and, for a dash, stretched as far as `shape`. Lit it
    // burns the core of its tone with the content glow by night, and is its tone by day.
    component Mark: Item {
        id: mark

        required property Entry entry
        required property Cell cell
        readonly property bool urgent: mark.entry.urgent && !mark.cell.shown
        readonly property color tone: mark.urgent ? K.Tokens.color.error : K.Tokens.color.primary
        readonly property color burning: K.Look.mix(mark.tone, mark.urgent ? K.Tokens.color.error_core : K.Tokens.color.primary_core, K.Tokens.mode === "dark" ? 1 : 0)
        property real lit: mark.cell.shown || mark.urgent ? 1 : 0
        property real shape: mark.cell.shown || mark.urgent && root.marks === "dashes" ? 1 : 0

        anchors.fill: parent

        // HAZARD: pick the timing from where it is going, not from `cell.shown`: the animation
        // starts before bindings on it update. An urgent mark lights with no wait, but it is never
        // on its way from another workspace's, so the wait shows as nothing.
        Behavior on lit {
            id: lighting

            SequentialAnimation {
                PauseAnimation {
                    duration: lighting.targetValue > 0 ? K.Tokens.duration.swap_lag : 0
                }

                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        Behavior on shape {
            id: stretching

            enabled: !K.Motion.reduced

            SequentialAnimation {
                PauseAnimation {
                    duration: stretching.targetValue > 0 ? K.Tokens.duration.swap_lag : 0
                }

                NumberAnimation {
                    duration: stretching.targetValue > 0 ? K.Tokens.duration.medium : K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: stretching.targetValue > 0 ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.standard
                }
            }
        }

        Loader {
            id: drawn

            x: K.Look.centre(root.cell - width, root.dpr)
            y: K.Look.centre(root.cell - height, root.dpr)
            sourceComponent: root.numbered ? numberMark : pipMark
        }

        Component {
            id: pipMark

            Pip {
                mark: mark
            }
        }

        Component {
            id: numberMark

            Number {
                mark: mark
            }
        }
    }

    // A dot or a dash. An empty workspace's dot is a ring, and its dash is faint.
    component Pip: Rectangle {
        id: pip

        required property Mark mark
        readonly property bool dashes: root.marks === "dashes"
        readonly property bool hollow: !pip.dashes && !pip.mark.entry.occupied
        readonly property real restWide: pip.dashes ? K.Tokens.size.ws_dash : K.Tokens.size.ws_dot
        readonly property real restTall: pip.dashes ? K.Tokens.size.ws_dash_thick : K.Tokens.size.ws_dot
        readonly property real litWide: root.marks === "dots" ? K.Tokens.size.ws_dot : K.Tokens.size.ws_dash_lit
        readonly property real litTall: root.marks === "dotdash" ? K.Tokens.size.ws_dotdash_thick : pip.restTall
        readonly property color plain: pip.hollow ? K.Look.alpha(pip.mark.burning, 0) : K.Look.alpha(K.Tokens.color.on_surface_variant, pip.dashes && !pip.mark.entry.occupied ? K.Tokens.opacity.placeholder : 1)

        implicitWidth: K.Look.snap(pip.restWide + (pip.litWide - pip.restWide) * pip.mark.shape, root.dpr)
        implicitHeight: K.Look.snap(pip.restTall + (pip.litTall - pip.restTall) * pip.mark.shape, root.dpr)
        radius: K.Tokens.radius.full
        color: K.Look.mix(pip.plain, pip.mark.burning, pip.mark.lit)
        border.width: pip.hollow ? K.Look.thin(root.dpr) : 0
        border.color: K.Look.mix(K.Tokens.color.outline, pip.mark.burning, pip.mark.lit)

        Loader {
            z: -1
            anchors.fill: parent
            active: pip.mark.lit > 0 && K.Look.signs > 0

            sourceComponent: BoxShadow {
                corner: pip.height / 2
                opacity: pip.mark.lit * K.Look.signs
                color: pip.mark.tone
                nearBlur: K.Tokens.focus.content_near
                nearOpacity: K.Tokens.focus.near_opacity
            }
        }
    }

    // A number, and the same one lit over it. The numbers all centre on the same figures, so they
    // stand on one baseline.
    component Number: Item {
        id: number

        required property Mark mark

        implicitWidth: plain.implicitWidth
        implicitHeight: plain.implicitHeight

        K.RollingNumber {
            id: plain

            value: number.mark.entry.number
            widest: root.kanji ? root.numerals[0] : "0"
            style: root.numeral
            color: number.mark.entry.occupied ? K.Tokens.color.on_surface_variant : K.Tokens.color.outline
            opacity: 1 - number.mark.lit
            format: root.kanji ? value => root.numerals[value - 1] ?? "" : null
            figures: root.kanji ? root.numerals.join("") : plain.digits
        }

        Item {
            anchors.fill: parent
            visible: number.mark.lit > 0
            opacity: number.mark.lit

            Figure {
                number: number
                color: number.mark.tone

                LitContent {
                    shown: true
                    tone: number.mark.urgent ? "error" : "accent"
                    copy: Figure {
                        number: number
                    }
                }
            }
        }
    }

    // The figure of a number, alone in its middle.
    component Figure: K.Text {
        id: figure

        required property Number number
        readonly property int value: figure.number.mark.entry.number

        x: K.Look.centre(figure.number.width - width, root.dpr)
        text: root.kanji ? root.numerals[figure.value - 1] ?? "" : `${figure.value}`
        style: root.numeral
        centredFor: root.kanji ? root.numerals.join("") : "0123456789"
    }
}
