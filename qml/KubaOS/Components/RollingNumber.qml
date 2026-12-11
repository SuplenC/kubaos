import QtQuick
import KubaOS.Components as K

// A count that rolls as it changes, as an odometer does: `kubaos-ui`'s `rolling::rolling_number`.
// Its figures are tabular whatever its style, each in the middle of a slot as wide as the style's own
// proportional 0 and the style's line tall that cuts what leaves it, rounded up to a whole device
// pixel, so each slot starts on one. The box is as wide as its figures, never under the widest
// value it is given (`widest`, its figures all 0), its figures held to its end, so nothing beside
// it moves as the count grows a figure. A mark between figures (a clock's colon) has a slot as wide
// as its own advance.
//
// Only the figures that change roll. Going up, the new one comes in from below as the old one
// leaves upward; going down, from above as the old one leaves downward, the pair moving together
// over `short` on `standard`. A figure the count grows comes in from nothing, and one it sheds
// leaves into nothing, just before the figures that stay, outside the box and uncut by it. The
// box's width eases from the old figures' to the new over the same time, so an owner that centres
// it moves it smoothly. A mark never rolls. With reduce motion the figures and the width change in
// place.
Item {
    id: root

    property int value: 0
    // The widest value it shows, its figures all 0: "000" for a count up to 999, "0:00:00" for a
    // clock. A value wider than it widens the box.
    property string widest: "0"
    property QtObject style: Tokens.type.mono_large
    property color color: Tokens.color.on_surface
    // How a value is written, figures and the marks between them: a function of the value, as a
    // clock's `1:02:10`. The locale's count, never grouped or padded, unless given.
    property var format: null
    // The glyphs that roll, one to a slot as wide as the widest of them: the locale's digits
    // unless given others, as a kanji numeral's 一 to 十. Anything else it writes is a mark.
    property string figures: root.digits
    // The words and the style its figures are centred for, `{ style, words }`, so a number set
    // among others stands on their baseline; every figure in its own style unless given.
    property var centre: null

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property string digits: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(digit => root.counted(digit)).join("")
    // A figure's slot: the widest one's advance, rounded up to a whole device pixel.
    readonly property real slot: {
        const each = root.figures === root.digits ? ["0"] : [...root.figures];
        return K.Look.snapUp(each.reduce((widest, figure) => Math.max(widest, root.advance(plain, figure)), 0), root.dpr);
    }
    // The figures and marks shown, and which way the last change went: 1 up, -1 down. Set as the
    // value changes, never bound, so the way is set before the figures change.
    property string shown: ""
    property int way: 1
    // The value `shown` holds, to tell which way the next change goes.
    property int shownValue: 0
    // The room each figure and mark shown takes, and the box's width at rest.
    readonly property var rooms: [...root.shown].map(shown => root.roomOf(shown))
    readonly property real figuresWidth: root.rooms.reduce((sum, room) => sum + room, 0)
    readonly property real rest: Math.max(root.figuresWidth, [...root.widest].reduce((sum, shown) => sum + root.roomOf(shown), 0))
    // Whether the last change still rolls, the box's width easing with it.
    property bool rolling: false
    // The box's width, on its way to its width at rest.
    property real across: root.rest
    readonly property var probe: ({
            role: "component",
            name: "RollingNumber",
            variant: root.style.name,
            fixed: {
                width: false,
                height: true
            }
        })

    // `count` in the locale's figures, never grouped or padded.
    function counted(count: int): string {
        const locale = Qt.locale();
        locale.numberOptions = Locale.OmitGroupSeparator;
        return count.toLocaleString(locale, "f", 0);
    }

    function written(): string {
        return root.format ? root.format(root.value) : root.counted(root.value);
    }

    function isMark(shown: string): bool {
        return shown !== "" && !root.figures.includes(shown);
    }

    // The advance of `shown` in `style`.
    function advance(style: QtObject, shown: string): real {
        return K.Advances.of(style, style.tabular || /[^\x00-\x7f]/.test(shown), shown);
    }

    function roomOf(shown: string): real {
        return root.isMark(shown) ? K.Look.snapUp(root.advance(plain, shown), root.dpr) : root.slot;
    }

    // Where the slot at `index` starts: the slots are held to the box's end, and the ones the
    // count shed stand before those that stay.
    function slotX(index: int): real {
        const staying = index - (slots.count - root.rooms.length);
        if (staying < 0)
            return root.width - root.figuresWidth + staying * root.slot;
        return root.width - root.rooms.slice(staying).reduce((sum, room) => sum + room, 0);
    }

    // How far down its line `shown`'s baseline sits, on a whole device pixel: where the mass of
    // what it is centred for lands in the middle of the line. A mark is centred for its own.
    function baselineOf(shown: string): real {
        const mass = root.isMark(shown) ? K.Ink.mass(root.style, shown) : root.centre ? K.Ink.mass(root.centre.style, root.centre.words) : K.Ink.mass(root.style, root.figures);
        return Math.floor((root.style.line / 2 + mass * root.style.size) * root.dpr + 0.5) / root.dpr;
    }

    // Takes the figures `next` shows, the ends of the old and the new lined up: each slot whose
    // figure differs rolls, but for one that held a mark or takes one, which changes in place.
    function roll(next: string): void {
        trim.stop();
        root.trimmed();
        const was = [...root.shown];
        const now = [...next];
        const moves = !K.Motion.reduced;
        root.rolling = moves;
        const count = Math.max(was.length, now.length);
        while (slots.count < count)
            slots.insert(0, {
                figure: "",
                leaving: "",
                turn: 0
            });
        root.shown = next;
        for (let index = 0; index < count; index++) {
            const old = was[index - (count - was.length)] ?? "";
            const figure = now[index - (count - now.length)] ?? "";
            if (old === figure)
                continue;
            const rolls = moves && !root.isMark(old) && !root.isMark(figure);
            slots.setProperty(index, "figure", figure);
            slots.setProperty(index, "leaving", rolls ? old : "");
            slots.setProperty(index, "turn", rolls ? slots.get(index).turn + 1 : 0);
        }
        if (moves)
            trim.start();
        else
            root.trimmed();
    }

    // Drops the slots the count shed, once they have rolled away.
    function trimmed(): void {
        root.rolling = false;
        const shed = slots.count - [...root.shown].length;
        if (shed > 0)
            slots.remove(0, shed);
    }

    function refresh(): void {
        const next = root.written();
        if (next === root.shown)
            return;
        root.way = root.value > root.shownValue ? 1 : -1;
        root.shownValue = root.value;
        root.roll(next);
    }

    implicitWidth: K.Look.snap(root.across, root.dpr)
    implicitHeight: root.style.line
    Accessible.role: Accessible.StaticText
    Accessible.name: root.shown

    // Its first value is in place, not rolled in.
    Component.onCompleted: {
        root.shownValue = root.value;
        root.shown = root.written();
        for (const figure of root.shown)
            slots.append({
                figure: figure,
                leaving: "",
                turn: 0
            });
    }
    onValueChanged: {
        if (slots.count > 0)
            root.refresh();
    }

    Behavior on across {
        enabled: root.rolling

        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Timer {
        id: trim

        interval: Tokens.duration.short
        onTriggered: root.trimmed()
    }

    // The style with its figures as the font sets them, whose advance a slot is as wide as.
    QtObject {
        id: plain

        readonly property string family: root.style.family
        readonly property int weight: root.style.weight
        readonly property int size: root.style.size
        readonly property int line: root.style.line
        readonly property bool tabular: false
    }

    ListModel {
        id: slots
    }

    Repeater {
        model: slots

        Item {
            id: slot

            required property int index
            // The figure or mark it shows, empty for one the count shed, and the one rolling out
            // of it. `turn` counts its rolls: 0 for one in place.
            required property string figure
            required property string leaving
            required property int turn
            // How far the pair has rolled, 0 to 1.
            property real roll: 1
            readonly property var probe: slot.figure === "" ? undefined : ({
                    role: "text",
                    content: slot.figure,
                    natural: {
                        width: root.advance(root.style, slot.figure),
                        height: root.style.line
                    }
                })

            function rollIn(): void {
                rolling.stop();
                slot.roll = slot.turn > 0 ? 0 : 1;
                if (slot.turn > 0)
                    rolling.start();
            }

            x: root.slotX(slot.index)
            width: slot.figure === "" ? root.slot : root.roomOf(slot.figure)
            height: root.height
            clip: true

            Component.onCompleted: slot.rollIn()
            onTurnChanged: slot.rollIn()

            NumberAnimation {
                id: rolling

                target: slot
                property: "roll"
                to: 1
                duration: Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }

            Glyph {
                typeStyle: root.style
                width: slot.width
                color: root.color
                text: slot.leaving
                line: root.baselineOf(slot.leaving) + K.Look.snap(-slot.roll * root.way * slot.height, root.dpr)
                visible: slot.leaving !== "" && slot.roll < 1
            }

            Glyph {
                typeStyle: root.style
                width: slot.width
                color: root.color
                text: slot.figure
                line: root.baselineOf(slot.figure) + K.Look.snap((1 - slot.roll) * root.way * slot.height, root.dpr)
            }
        }
    }

    // One figure or mark in `typeStyle`, in the middle of its slot, its baseline `line` down it.
    component Glyph: Text {
        id: glyph

        property QtObject typeStyle
        property real line

        y: glyph.line - glyph.baselineOffset
        horizontalAlignment: Text.AlignHCenter
        font.family: glyph.typeStyle.family
        font.weight: glyph.typeStyle.weight
        font.pixelSize: glyph.typeStyle.size
        font.features: {
            "tnum": 1
        }
        font.hintingPreference: Font.PreferNoHinting
        renderType: Text.NativeRendering
    }
}
