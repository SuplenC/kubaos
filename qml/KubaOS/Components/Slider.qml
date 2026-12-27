import QtQuick
import KubaOS.Components as K

// A value from 0 to 1, or one of a few stops, as a pill: `kubaos-ui`'s `slider::slider`. The fill
// is the value: its round end marks it, the value being that end circle's centre, and at 0 the
// fill is the circle behind the icon. The value, or a name for it, sits at the far end, in the
// track's colours over the track and the fill's over the fill. Regular (`size.slider`) or compact
// (`size.slider_compact`); a compact slider shows a number only under the pointer, while held or
// focused, and a name always.
//
// Steps show as dots on both sides of the fill, each in its side's colour. The mark the value
// rests on, a step or a sticky point it holds at, turns solid and pops in; no dot is drawn under
// the icon or the label, which mark that place already, and none on a slider of more than eight
// stops.
//
// With a `knob` there is no fill: the knob moves either side of a middle, over the icon and the
// words.
//
// It only reports what the user does, through `moved`, `stepped` and `iconActivated`, so `value`
// and `index` can stay bound to a live service. A drag on a slider with stops moves freely and
// settles on the nearest stop when released. Left and Right (h and l) step by a twentieth or a
// stop, Home and End go to the ends, Delete puts a knob back on the middle, and a sideways wheel
// steps; an upright one scrolls what the slider is in.
//
// The icon is a button on a slider with stops, where each press steps from high to low and back,
// turning at either end, and where the slider has a second state (`toggledIcon`): a volume muted,
// a brightness on Auto. Space presses it as the key lifts. `toggled`, the fill takes the softer
// accent and stays where the value is; the owner leaves it as the value moves.
Item {
    id: root

    // A continuous slider moved to `value`, 0 to 1.
    signal moved(real value)
    // A slider with stops moved to stop `index`.
    signal stepped(int index)
    // The icon of a continuous slider with a second state was pressed: turn `toggled` on or off.
    signal iconActivated

    property string icon
    // A symbol per level on a continuous slider, lowest first, each taking an even share of the
    // track; on one with stops, each stop's own. None keeps `icon`.
    property var icons: []
    // "Regular" or "Compact".
    property string size: "Regular"
    property real value: 0
    // How many stops it snaps to; under 2, it doesn't.
    property int stops: 0
    // The stop it is on, from 0.
    property int index: 0
    // Each stop's name, the one nearest the value shown.
    property var names: []
    // The number shown in place of the percentage, as the owner reads the value.
    property string number: ""
    // The widest the number reads: its box is this wide, so the number ends in one place.
    property string widest: "100%"
    // A sticky point, a fraction along the track, or -1 for none.
    property real sticky: -1
    // A knob in place of the fill, for a value either side of a middle.
    property bool knob: false
    // A slider with stops sends each one a drag passes as it passes it.
    property bool live: false
    // A continuous slider's step for an arrow key with Shift held, a fraction, or 0 for none.
    property real fine: 0
    // Whether the second state is on; and its icon and its name, which it has one by having.
    property bool toggled: false
    property string toggledIcon: ""
    property string toggledWords: ""
    // What the icon's press does, its hint and its name: while the second state is off ("Mute"),
    // and while it is on ("Unmute").
    property string toggleLabel: ""
    property string toggledLabel: ""
    // Whether the keyboard is on it; Qt's focus by default, or the app's where it owns focus.
    property bool focused: root.activeFocus
    // A state shown whatever the pointer does, `hovered` or `pressed`: the specimen's view of it.
    property string preview: ""
    // Its icon's button in a state whatever the pointer does, `hovered` or `pressed`, or lit: a
    // sample's.
    property string iconPreview: ""
    property bool iconFocused: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool compact: root.size === "Compact"
    readonly property real side: root.compact ? Tokens.size.slider_compact : Tokens.size.slider
    readonly property real anchorSide: root.compact ? Tokens.size.slider_anchor_compact : Tokens.size.slider_anchor
    readonly property bool stepping: root.stops > 1
    readonly property int last: root.stops - 1
    readonly property bool knobbed: root.knob && !root.stepping
    readonly property bool toggles: root.toggledIcon !== "" && !root.stepping && !root.knobbed
    readonly property bool softened: root.toggles && root.toggled
    readonly property bool iconPresses: root.enabled && (root.toggles || root.stepping)
    // The most stops it marks with dots: past a few they are a scale, where a dot a stop is noise.
    readonly property int mostMarked: 8
    readonly property bool marked: root.stepping && root.stops <= root.mostMarked
    readonly property real knobSide: root.side - 2 * Tokens.space.s4
    // Where the value rests when nothing holds it: the stop, or the value.
    readonly property real rest: root.stepping ? root.index / root.last : Math.max(0, Math.min(1, root.value))
    // The fraction the fill shows: under the pointer while a drag holds it, else easing to rest.
    property real shown: 0
    readonly property real span: Math.max(1, root.width - root.side)
    readonly property real valueX: root.centre(root.shown)
    // Where the fill ends, on a whole device pixel.
    readonly property real fillEnd: Math.min(root.width, K.Look.snap(root.valueX + root.side / 2, root.dpr))
    // While the pointer is on its icon's button, the button answers and the slider rests.
    readonly property bool overIcon: root.iconPresses && iconArea.containsMouse
    readonly property bool held: root.enabled && (root.preview === "pressed" || pointer.dragging)
    readonly property bool hovered: root.held || (root.enabled && (root.preview !== "" || (pointer.containsMouse && !root.overIcon)))
    // Held by Space, its icon's button is lit and pressed in its place.
    property bool keyed: false
    readonly property bool iconKeyed: root.keyed && root.focused && root.iconPresses
    readonly property bool iconDown: root.iconPresses && (root.iconPreview === "pressed" || iconArea.pressed || root.iconKeyed)
    readonly property bool iconHovered: root.iconPresses && (root.iconPreview !== "" || root.overIcon || root.iconDown)
    readonly property bool iconLit: root.iconPresses && (root.iconFocused || root.iconKeyed)
    // How far it is hovered, pressed and in its second state, and its icon's button hovered,
    // pressed and lit, 0 to 1.
    property real hover: root.hovered ? 1 : 0
    property real press: root.held ? 1 : 0
    property real soft: root.softened ? 1 : 0
    property real iconHover: root.iconHovered ? 1 : 0
    property real iconPress: root.iconDown ? 1 : 0
    property real iconLight: root.iconLit ? 1 : 0
    // What a fill brightens toward: the palette's lighter end, so it lights up in both modes.
    readonly property color bright: Tokens.mode === "light" ? Tokens.color.surface : Tokens.color.on_surface
    readonly property real dim: root.enabled ? 1 : Tokens.opacity.disabled_content
    readonly property color tone: K.Look.mix(Tokens.color.primary, Tokens.color.secondary, root.soft)
    readonly property color fillColor: K.Look.alpha(root.lifted(root.hover, root.press), root.dim)
    readonly property color onFill: K.Look.alpha(K.Look.mix(Tokens.color.on_primary, Tokens.color.on_secondary, root.soft), root.dim)
    readonly property color onTrack: K.Look.alpha(Tokens.color.on_surface, root.dim)
    // The symbol it shows: its second state's, a stop's, a level's or its own.
    readonly property string glyph: {
        if (root.softened)
            return root.toggledIcon;
        const level = Math.min(root.icons.length - 1, Math.floor(root.rest * root.icons.length));
        return root.icons[root.stepping ? root.index : level] ?? root.icon;
    }
    // The stop the icon's next press goes to: one on, or back at either end.
    readonly property int next: {
        const ahead = root.index + root.direction;
        return ahead < 0 || ahead > root.last ? root.index - root.direction : ahead;
    }
    // What the icon's press does, as its hint says it.
    readonly property string iconLabel: root.toggles ? (root.toggled ? root.toggledLabel : root.toggleLabel) : root.stepping ? root.names[root.next] ?? root.reading(root.next / root.last) : ""
    // What the label says: a name, a stop's name, or the number.
    readonly property bool named: root.stepping && root.names.length > 0
    readonly property bool numeric: !root.knobbed && !root.softened && !root.named
    readonly property string label: root.softened ? root.toggledWords : root.named ? root.names[Math.max(0, Math.min(root.last, Math.round(root.shown * root.last)))] ?? "" : root.number !== "" ? root.number : root.reading(root.rest)
    readonly property QtObject labelStyle: root.numeric || root.knobbed ? Tokens.type.label_number : Tokens.type.label
    // A compact slider's number shows under the pointer, while held or focused.
    // No room for it between the icon and the far end: it isn't drawn.
    readonly property bool cramped: root.labelLeft < root.side + Tokens.space.s4
    readonly property bool labelShown: !root.compact || !root.numeric || root.preview !== "" || pointer.containsMouse || iconArea.containsMouse || pointer.dragging || root.focused
    readonly property real pad: Tokens.space.s12
    readonly property real labelWidth: root.numeric ? Math.max(onTrackText.implicitWidth, widestText.implicitWidth) : onTrackText.implicitWidth
    // Where the label's box starts.
    readonly property real labelLeft: root.width - root.pad - root.labelWidth
    // The mark the value rests on, a fraction, or -1: a slider with stops at rest on its stop, or a
    // sticky point the value holds at.
    // Never ahead of the fill: a value set there counts once the fill has arrived.
    readonly property real resting: settle.running ? -1 : root.stepping ? (pointer.dragging ? -1 : root.rest) : root.sticky >= 0 && Math.abs(root.shown - root.sticky) < 1e-4 ? root.sticky : -1
    // Each step's fraction, or the sticky point's: what the dots stand for. It changes only with
    // the steps, so the dots aren't made again as the value moves.
    readonly property var points: {
        if (root.stepping && !root.marked)
            return [];
        if (root.stepping) {
            const all = [];
            for (let i = 0; i < root.stops; i++)
                all.push(i / root.last);
            return all;
        }
        return root.sticky >= 0 ? [root.sticky] : [];
    }
    // A step of a continuous slider from the keyboard or the wheel: a twentieth, and a knob's half
    // that, since its words count each side from the middle.
    readonly property real nudge: root.knobbed ? 0.025 : 0.05
    // Whether it has been laid out: a mark the value rests on from the start never pops in.
    property bool ready: false
    // The stop the owner was last told of, during a drag.
    property int told: 0
    // Which way the icon steps next: -1 toward the first stop, +1 toward the last.
    property int direction: -1
    readonly property var probe: ({
            role: "component",
            name: "Slider",
            variant: [root.compact ? "compact" : "regular", root.stepping ? "stepped" : "", root.knobbed ? "knob" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: true
            }
        })

    implicitHeight: root.side
    activeFocusOnTab: root.enabled

    Behavior on hover {
        Fading {}
    }

    Behavior on press {
        Fading {
            duration: Tokens.duration.micro
        }
    }

    Behavior on soft {
        Fading {}
    }

    Behavior on iconHover {
        Fading {}
    }

    Behavior on iconPress {
        Fading {
            duration: Tokens.duration.micro
        }
    }

    Behavior on iconLight {
        Fading {}
    }

    component Fading: NumberAnimation {
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard
    }

    // The tone brightened as far as it is hovered and pressed.
    function lifted(hover: real, press: real): color {
        return K.Look.mix(root.tone, root.bright, Math.max(hover * Tokens.opacity.hover, press * Tokens.opacity.held));
    }

    // A value as a whole percentage.
    function reading(fraction: real): string {
        return `${Math.round(fraction * 100)}%`;
    }

    // Where the value `fraction` stands: the centre of the fill's round end.
    function centre(fraction: real): real {
        return root.side / 2 + root.span * Math.max(0, Math.min(1, fraction));
    }

    // The fraction whose centre is under `x`, held on the sticky point while near it.
    function fractionAt(x: real): real {
        const fraction = Math.max(0, Math.min(1, (x - root.side / 2) / root.span));
        const reach = Tokens.size.slider_hold / root.span;
        return root.sticky >= 0 && Math.abs(fraction - root.sticky) <= reach ? root.sticky : fraction;
    }

    // Whether a dot `size` across at `x` stays clear of the icon and the label, which mark that
    // place already. `kubaos-ui`'s `Track::marks` holds the same rules.
    function clear(x: real, size: real): bool {
        return x - size / 2 >= root.side + Tokens.space.s4 && x + size / 2 <= root.labelLeft - Tokens.space.s4;
    }

    // Whether the step at `point` shows: clear of the icon and the label, not the mark the value
    // rests on (its anchor shows there), not under the moving value's end, and not astride the
    // fill's edge, where it would take one side's colour over both.
    function stepShows(point: real): bool {
        const x = root.centre(point);
        const size = Tokens.size.slider_stop;
        const anchored = root.resting >= 0 && Math.abs(root.resting - point) < 1e-4;
        if (!root.clear(x, size) || anchored)
            return false;
        if (root.knobbed)
            return Math.abs(x - root.valueX) >= (root.knobSide + size) / 2;
        const fillEnd = root.valueX + root.side / 2;
        return Math.abs(x - root.valueX) >= root.anchorSide / 2 && Math.abs(x - fillEnd) >= size / 2;
    }

    // Eases the fill from where it is to where the value rests.
    function settleTo(): void {
        settle.stop();
        if (Math.abs(root.shown - root.rest) < 1e-6)
            return;
        if (K.Motion.reduced) {
            root.shown = root.rest;
            return;
        }
        settle.from = root.shown;
        settle.to = root.rest;
        settle.start();
    }

    function request(v: real): void {
        root.moved(Math.max(0, Math.min(1, v)));
    }

    // Tells the owner where a drag has the value: a continuous one as it moves, or on a live slider
    // with stops each stop it passes.
    function tell(): void {
        if (!root.stepping) {
            root.request(root.shown);
            return;
        }
        const at = Math.round(root.shown * root.last);
        if (!root.live || at === root.told)
            return;
        root.told = at;
        root.stepped(at);
    }

    function step(to: int): void {
        const clamped = Math.max(0, Math.min(root.last, to));
        if (clamped !== root.index)
            root.stepped(clamped);
    }

    // The icon's press: a slider with stops steps from high to low and back, turning at either
    // end; a continuous one sends `iconActivated`.
    function pressIcon(): void {
        if (!root.iconPresses)
            return;
        if (!root.stepping) {
            root.iconActivated();
            return;
        }
        if (root.index + root.direction < 0 || root.index + root.direction > root.last)
            root.direction = -root.direction;
        root.step(root.index + root.direction);
    }

    onRestChanged: if (!pointer.dragging)
        root.settleTo()
    onRestingChanged: if (root.ready && root.resting >= 0 && !K.Motion.reduced)
        pop.restart()
    onActiveFocusChanged: root.keyed = false
    Component.onCompleted: {
        root.shown = root.rest;
        root.ready = true;
    }

    // The fill easing to rest: to a value set from outside, and onto a stop after a drag.
    NumberAnimation {
        id: settle

        target: root
        property: "shown"
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: root.stepping ? Tokens.easing.standard_decel : Tokens.easing.standard
    }

    Keys.onPressed: event => {
        const k = event.key;
        const back = k === Qt.Key_Left || k === Qt.Key_H;
        const forward = k === Qt.Key_Right || k === Qt.Key_L;
        if (k === Qt.Key_Home || k === Qt.Key_End) {
            const end = k === Qt.Key_End;
            if (root.stepping)
                root.step(end ? root.last : 0);
            else
                root.request(end ? 1 : 0);
        } else if (k === Qt.Key_Delete && root.knobbed) {
            root.request(0.5);
        } else if (back || forward) {
            const by = root.fine > 0 && event.modifiers & Qt.ShiftModifier ? root.fine : root.nudge;
            if (root.stepping)
                root.step(root.index + (forward ? 1 : -1));
            else
                root.request(root.value + (forward ? by : -by));
        } else if (k === Qt.Key_Space && root.iconPresses) {
            if (!event.isAutoRepeat)
                root.keyed = true;
        } else {
            return;
        }
        event.accepted = true;
    }
    Keys.onReleased: event => {
        if (event.key !== Qt.Key_Space || event.isAutoRepeat || !root.keyed)
            return;
        event.accepted = true;
        root.keyed = false;
        root.pressIcon();
    }

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.full
        color: K.Look.alpha(Tokens.color.surface_container_highest, Tokens.opacity.track * root.dim)
    }

    // A knob's icon, on the track, which the knob passes over.
    Glyph {
        visible: root.knobbed
        color: root.onTrack
    }

    // The label over the track, from where the fill ends.
    Item {
        x: root.knobbed ? 0 : root.fillEnd
        width: Math.max(0, root.width - x)
        height: root.height
        visible: opacity > 0
        clip: true
        opacity: root.cramped ? 0 : fillLabel.opacity

        K.Text {
            id: onTrackText

            x: root.width - root.pad - width - parent.x
            y: K.Look.snap((root.height - height) / 2, root.dpr)
            visible: root.label !== ""
            text: root.label
            style: root.labelStyle
            color: root.onTrack
        }
    }

    Rectangle {
        visible: !root.knobbed
        width: root.fillEnd
        height: root.height
        radius: Tokens.radius.full
        color: root.fillColor
    }

    // The label over the fill, up to where it ends: the same words in the same place, which the
    // geometry check reads once.
    Item {
        id: fillLabel

        readonly property bool overlay: true

        visible: !root.knobbed && !root.cramped
        width: root.fillEnd
        height: root.height
        clip: true
        opacity: root.labelShown ? 1 : 0

        Behavior on opacity {
            Fading {
                duration: Tokens.duration.micro
            }
        }

        K.Text {
            x: root.width - root.pad - width
            y: K.Look.snap((root.height - height) / 2, root.dpr)
            text: root.label
            style: root.labelStyle
            color: root.onFill
        }
    }

    // The widest number, measured and never drawn.
    K.Text {
        id: widestText

        visible: false
        text: root.widest
        style: Tokens.type.label_number
    }

    // The icon in the circle the slider starts with.
    component Glyph: Item {
        id: slot

        property color color
        readonly property var probe: ({
                role: "box"
            })

        width: root.side
        height: root.side

        K.Icon {
            x: K.Look.snap((root.side - width) / 2, root.dpr)
            y: K.Look.snap((root.side - height) / 2, root.dpr)
            name: root.glyph
            size: Tokens.type.label.icon
            color: slot.color
        }
    }

    // The steps, each in its side's colour.
    Repeater {
        model: root.points

        Rectangle {
            required property real modelData
            readonly property real at: root.centre(modelData)

            visible: root.stepShows(modelData)
            x: at - width / 2
            y: (root.height - height) / 2
            width: Tokens.size.slider_stop
            height: Tokens.size.slider_stop
            radius: Tokens.radius.full
            color: !root.knobbed && at < root.valueX + root.side / 2 ? K.Look.alpha(root.onFill, Tokens.opacity.subdued) : K.Look.alpha(Tokens.color.on_surface_variant, root.dim)
        }
    }

    // The knob, its left edge on a whole device pixel, over the icon and the words.
    Rectangle {
        visible: root.knobbed
        x: K.Look.snap(root.valueX - root.knobSide / 2, root.dpr)
        y: Tokens.space.s4
        width: root.knobSide
        height: root.knobSide
        radius: Tokens.radius.full
        color: root.fillColor
    }

    // The mark the value rests on, solid, popping in: on the knob, wherever that is.
    Rectangle {
        id: anchorDot

        visible: root.resting >= 0 && (root.marked || !root.stepping) && (root.knobbed || root.clear(root.centre(root.resting), root.anchorSide))
        x: root.centre(Math.max(0, root.resting)) - width / 2
        y: (root.height - height) / 2
        width: root.anchorSide
        height: root.anchorSide
        radius: Tokens.radius.full
        color: root.onFill

        NumberAnimation {
            id: pop

            target: anchorDot
            property: "scale"
            from: 0
            to: 1
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.pop
        }
    }

    MouseArea {
        id: pointer

        // Whether a press on the track holds the value, the fill following the pointer.
        property bool dragging: false
        // The wheel's turn not yet a whole notch: a touchpad sends it in pieces.
        property real wheelTurn: 0

        anchors.fill: parent
        enabled: root.enabled
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        preventStealing: true
        onPressed: mouse => {
            settle.stop();
            dragging = true;
            root.told = root.index;
            root.shown = root.fractionAt(mouse.x);
            root.tell();
        }
        onPositionChanged: mouse => {
            if (!dragging)
                return;
            root.shown = root.fractionAt(mouse.x);
            root.tell();
        }
        onReleased: {
            const at = Math.round(root.shown * root.last);
            dragging = false;
            if (root.stepping && !(root.live && at === root.told))
                root.step(at);
            root.settleTo();
        }
        onCanceled: {
            dragging = false;
            root.settleTo();
        }
        onWheel: wheel => {
            // Only a sideways turn steps it, right raising it: an upright one scrolls what it is in.
            if (Math.abs(wheel.angleDelta.x) <= Math.abs(wheel.angleDelta.y)) {
                wheel.accepted = false;
                return;
            }
            // A wheel's notch is 120, positive to the left (Qt's QWheelEvent::angleDelta).
            wheelTurn -= wheel.angleDelta.x;
            const notches = Math.trunc(wheelTurn / 120);
            if (notches === 0)
                return;
            wheelTurn -= notches * 120;
            if (root.stepping)
                root.step(root.index + notches);
            else
                root.request(root.value + notches * root.nudge);
        }
    }

    // The icon's button: the circle at the fill's start, holding the icon. It shows only as far as
    // it is hovered or lit, the fill showing through it at rest.
    Item {
        width: root.side
        height: root.side
        visible: !root.knobbed

        Rectangle {
            anchors.fill: parent
            radius: Tokens.radius.full
            color: K.Look.alpha(root.lifted(root.iconHover, root.iconPress), Math.max(root.iconHover, root.iconLight))
        }

        Glyph {
            color: root.onFill
        }

        MouseArea {
            id: iconArea

            anchors.fill: parent
            enabled: root.iconPresses
            visible: root.iconPresses
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            Accessible.role: Accessible.Button
            Accessible.name: root.iconLabel
            // The button is the circle: a press in the square's corners goes to the track.
            onPressed: mouse => mouse.accepted = Math.hypot(mouse.x - width / 2, mouse.y - height / 2) <= width / 2
            onClicked: root.pressIcon()
        }

        K.FocusRing {
            shown: root.iconLit
            pressed: root.iconDown
            signs: root.signs
            controlRadius: Tokens.radius.full
        }

        K.Hint {
            text: root.iconLabel
            shown: root.iconPresses && (root.iconHovered || root.iconLit)
            held: "start"
        }
    }

    K.FocusRing {
        shown: root.focused && root.enabled && !root.iconKeyed
        signs: root.signs
        controlRadius: Tokens.radius.full
    }
}
