import QtQuick
import KubaOS.Components as K

// One of a few views or values, picked along a rail of neon: `kubaos-ui`'s `tabs::tabs`. The
// choices share one well equally, a pill as tall as a small control, each with an optional symbol
// before its label; the picked one's stretch of the rail along the well's foot is lit. The same
// row is a setting's segmented control (Always, On AC, Never). The well takes the room it is
// given, or, where it `hugs`, as much as its widest choice times their count; it is never
// narrower, so no words are cut.
//
// The owner keeps the state: bind `currentIndex`, -1 for none, and handle `picked()`, sent for a
// new pick only, as the mockup's are: the tab already picked says nothing. The row is one stop for
// Tab; Left and Right, or h and l, pick the neighbouring choice, round from either end and over a
// disabled one, and the focus tube lights the well. Disabled (`enabled: false`), everything dims,
// the pick still shown, and the row takes no press and is no stop for Tab.
//
// A pick sends the lit stretch from the old choice to the new one: its leading edge goes over
// `short`, its trailing one a `micro` later over `medium`, and its core flashes as it goes. With
// reduced motion it is on the new choice at once.
Item {
    id: root

    property list<string> labels
    // A symbol per label, or none.
    property list<string> icons
    // What picking each choice means, on a tooltip over it, or none.
    property list<string> tips
    // Each choice's key, where its surface takes one of its own and shows it nowhere else: its
    // tooltip gives it on the name's line.
    property list<string> keys
    // The choices that alone can't be picked now, by index.
    property list<int> off
    property int currentIndex: 0
    // As wide as its choices need rather than the room it is given: in a row of other things.
    property bool hugs: false
    // Whether the keyboard is on it; Qt's focus by default, or the app's where it owns focus.
    property bool focused: root.activeFocus
    // Whether the list row it ends is lit: its rail lights with no tube of its own.
    property bool lit: false
    // The choice drawn held under the pointer, or -1: a sample's.
    property int held: -1
    // The choice whose tip is drawn shown, or -1: a sample's.
    property int tipShown: -1
    // Every choice's tip drawn shown at once: a sample's, as a table's lit cell draws each pointed.
    property bool tipsShown: false
    // What lies behind its tips' glass in their own window, as `Tooltip.behind`.
    property Item behind: null
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    // The widest the row may grow, offered by its parent.
    property real room: Infinity

    signal picked(int index)

    readonly property bool fillWidth: !root.hugs
    readonly property var probe: ({
            role: "component",
            name: "Tabs",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real inset: Tokens.space.s4
    // The widest choice's words, as laid out.
    property real widest: 0
    // Where the choices' shares start and end along the well: equal, the device pixels left over
    // one each to the first (`kubaos-ui`'s `grid::shares`).
    readonly property var shares: {
        const count = root.labels.length;
        const total = Math.max(0, Math.floor((root.width - 2 * root.inset) * root.dpr + 1e-3));
        const each = Math.floor(total / Math.max(count, 1));
        const spare = total - each * count;
        return Array.from({
            length: count
        }, (_, i) => {
            const taken = i < spare ? each + 1 : each;
            return {
                x: root.inset + (each * i + Math.min(i, spare)) / root.dpr,
                width: taken / root.dpr
            };
        });
    }
    readonly property real dim: root.enabled ? 1 : Tokens.opacity.disabled_content
    // The pick is disabled alone: its stretch dims and burns no glow.
    readonly property bool stranded: root.off.includes(root.currentIndex)
    readonly property bool stretchOff: !root.enabled || root.stranded

    // The choice the stretch is on or on its way to, and where it left from.
    property int landing: -1
    // Whether it is made. A pick it is made on is no flight: its handler would run before the
    // bindings are all set, and the stretch it reads would make them again while they are made.
    property bool made: false
    property var from: ({
            left: 0,
            right: 0
        })
    // How far the leading and the trailing edge have gone, and the core toward its flash, 0 to 1.
    property real lead: 1
    property real trail: 1
    property real flash: 0
    readonly property var to: root.stretch(root.landing)
    readonly property bool rightward: root.to.left >= root.from.left
    readonly property real stretchLeft: K.Look.snap(root.from.left + (root.to.left - root.from.left) * (root.rightward ? root.trail : root.lead), root.dpr)
    readonly property real stretchRight: K.Look.snap(root.from.right + (root.to.right - root.from.right) * (root.rightward ? root.lead : root.trail), root.dpr)
    // How far lit the rail is, 0 to 1.
    property real light: (root.focused || root.lit) && root.enabled ? 1 : 0

    // The stretch of rail under choice `index`: its share less its words' sides.
    function stretch(index: int): var {
        const share = root.shares[index];
        if (!share)
            return {
                left: 0,
                right: 0
            };
        const left = share.x + Tokens.space.s12;
        return {
            left: left,
            right: Math.max(left, share.x + share.width - Tokens.space.s12)
        };
    }

    // The nearest choice from the pick toward `by`'s side that can be picked, or -1.
    function beside(by: int): int {
        const count = root.labels.length;
        const start = root.currentIndex < 0 && by < 0 ? 0 : root.currentIndex;
        for (let step = 1; step <= count; step++) {
            const index = (((start + by * step) % count) + count) % count;
            if (index !== root.currentIndex && !root.off.includes(index))
                return index;
        }
        return -1;
    }

    function step(by: int): void {
        const index = root.beside(by);
        if (index >= 0)
            root.picked(index);
    }

    function relayout(): void {
        for (let i = 0; i < choices.count; i++)
            choices.itemAt(i)?.words.relayout();
        root.measure();
    }

    function measure(): void {
        let widest = 0;
        for (let i = 0; i < choices.count; i++)
            widest = Math.max(widest, choices.itemAt(i)?.words.implicitWidth ?? 0);
        root.widest = widest;
    }

    // Sends the stretch to the pick: from wherever it is, or from under the pick itself where it
    // was on none.
    function fly(): void {
        const start = {
            left: root.stretchLeft,
            right: root.stretchRight
        };
        const none = root.landing < 0;
        root.landing = root.currentIndex;
        root.from = none ? root.to : start;
        leading.stop();
        trailing.stop();
        if (!root.visible || root.landing < 0)
            return;
        flashing.restart();
        if (K.Motion.reduced) {
            root.lead = 1;
            root.trail = 1;
            return;
        }
        leading.start();
        trailing.start();
    }

    implicitWidth: K.Look.snapUp(root.widest + 2 * Tokens.space.s12, root.dpr) * root.labels.length + 2 * root.inset
    implicitHeight: Tokens.size.control_sm
    activeFocusOnTab: root.enabled
    Component.onCompleted: {
        root.landing = root.currentIndex;
        root.made = true;
        root.measure();
    }
    onCurrentIndexChanged: {
        if (root.made && root.landing !== root.currentIndex)
            root.fly();
    }

    Keys.onPressed: event => {
        const k = event.key;
        if (k === Qt.Key_Left || k === Qt.Key_H)
            root.step(-1);
        else if (k === Qt.Key_Right || k === Qt.Key_L)
            root.step(1);
        else
            return;
        event.accepted = true;
    }

    Behavior on light {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    NumberAnimation {
        id: leading

        target: root
        property: "lead"
        from: 0
        to: 1
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.emphasized_decel
    }

    SequentialAnimation {
        id: trailing

        PropertyAction {
            target: root
            property: "trail"
            value: 0
        }

        PauseAnimation {
            duration: Tokens.duration.micro
        }

        NumberAnimation {
            target: root
            property: "trail"
            to: 1
            duration: Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_decel
        }
    }

    SequentialAnimation {
        id: flashing

        NumberAnimation {
            target: root
            property: "flash"
            from: 0
            to: 1
            duration: Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }

        NumberAnimation {
            target: root
            property: "flash"
            to: 0
            duration: K.Motion.reduced ? Tokens.duration.short : Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.full
        color: K.Look.alpha(Tokens.color.surface_container_highest, Tokens.opacity.track * root.dim)
    }

    Repeater {
        id: choices

        model: root.labels
        onItemAdded: Qt.callLater(root.measure)
        onItemRemoved: Qt.callLater(root.measure)

        K.Pressable {
            id: choice

            required property string modelData
            required property int index
            readonly property alias words: words
            readonly property string icon: root.icons[choice.index] ?? ""
            readonly property string tip: root.tips[choice.index] ?? ""
            readonly property bool current: choice.index === root.currentIndex
            readonly property bool usable: root.enabled && !root.off.includes(choice.index)
            // How far picked it is, 0 to 1.
            property real pick: choice.current ? 1 : 0
            readonly property color ink: {
                const ink = K.Look.mix(Tokens.color.on_surface_variant, Tokens.color.primary_lit, Math.max(choice.pick, face.press));
                return choice.usable ? ink : K.Look.alpha(ink, Tokens.opacity.disabled_content);
            }

            x: root.shares[choice.index]?.x ?? 0
            y: root.inset
            width: root.shares[choice.index]?.width ?? 0
            height: root.height - 2 * root.inset
            enabled: choice.usable
            focused: false
            activeFocusOnTab: false
            preview: root.held === choice.index ? "pressed" : ""
            // The tab already picked has nothing new to say.
            onActivated: {
                if (choice.index !== root.currentIndex)
                    root.picked(choice.index);
            }

            Behavior on pick {
                NumberAnimation {
                    duration: Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.standard
                }
            }

            K.ControlFace {
                id: face

                control: choice
                radius: Tokens.radius.full
            }

            K.Row {
                id: words

                x: Math.max(0, K.Look.centre(choice.width - words.width, root.dpr))
                y: K.Look.centre(choice.height - words.height, root.dpr)
                width: implicitWidth
                height: implicitHeight
                gap: Tokens.space.s4
                onImplicitWidthChanged: root.measure()

                K.Icon {
                    visible: choice.icon !== ""
                    name: choice.icon
                    size: Tokens.type.button_small.icon
                    color: choice.ink

                    K.LitContent {
                        shown: choice.current && choice.usable
                        which: "label"
                        signs: root.signs
                        copy: K.Icon {
                            name: choice.icon
                            size: Tokens.type.button_small.icon
                        }
                    }
                }

                K.Text {
                    text: choice.modelData
                    style: Tokens.type.button_small
                    color: choice.ink

                    K.LitContent {
                        shown: choice.current && choice.usable
                        which: "label"
                        signs: root.signs
                        copy: K.Text {
                            text: choice.modelData
                            style: Tokens.type.button_small
                        }
                    }
                }
            }

            Loader {
                id: tipCard

                anchors.fill: parent
                active: choice.tip !== "" || (root.keys[choice.index] ?? "") !== ""
                sourceComponent: K.Tooltip {
                    title: choice.modelData
                    body: choice.tip
                    combination: root.keys[choice.index] ?? ""
                    held: choice.index >= root.labels.length / 2 ? "end" : "start"
                    shown: root.tipsShown || root.tipShown === choice.index || choice.pointerOver || (root.focused && choice.current)
                    behind: root.behind
                }
            }
        }
    }

    K.FocusRing {
        shown: root.focused && root.enabled
        signs: root.signs
        controlRadius: Tokens.radius.full
    }

    // The rail along the well's foot, over the tube.
    Rectangle {
        id: rail

        readonly property real sides: root.height / 2

        x: rail.sides
        y: root.height - rail.height
        width: root.width - 2 * rail.sides
        height: K.Look.stroke(Tokens.mode === "light" ? Tokens.tabs.rail_day : Tokens.tabs.rail, root.dpr)
        color: K.Look.alpha(Tokens.color.primary, (Tokens.opacity.spinner_track + (Tokens.opacity.track_lit - Tokens.opacity.spinner_track) * root.light) * root.dim)
    }

    // The pick's stretch of it.
    Item {
        id: stretch

        readonly property real signs: root.stretchOff ? 0 : root.signs
        readonly property real gain: stretch.signs * (1 + (Tokens.focus.pressed_glow - 1) * root.flash)
        readonly property int bands: Math.ceil(Tokens.focus.far * root.dpr - 1e-3)

        // Its glow `d` logical pixels out: always its tube's own, and lit the keyboard's near and
        // far over it (`tabs/rail.rs`'s `glow`).
        function glow(d: real): real {
            const part = (reach, opacity) => d >= reach ? 1 : 1 - Math.min(1, opacity * Math.pow(1 - d / reach, 2) * stretch.gain);
            return 1 - part(Tokens.focus.content_near, Tokens.focus.content_glow) * part(Tokens.focus.near, Tokens.focus.near_opacity * root.light) * part(Tokens.focus.far, Tokens.focus.far_opacity * root.light);
        }

        function at(i: int): real {
            return i >= stretch.bands ? 0 : stretch.glow((i + 0.5) / root.dpr);
        }

        x: root.stretchLeft
        y: rail.y
        width: Math.max(0, root.stretchRight - root.stretchLeft)
        height: rail.height
        visible: root.landing >= 0

        Repeater {
            model: stretch.signs > 0 ? stretch.bands : 0

            Rectangle {
                required property int index
                // The band's reach outside the stretch.
                readonly property real out: (index + 1) / root.dpr

                x: -out
                y: -out
                width: stretch.width + out * 2
                height: stretch.height + out * 2
                radius: out
                color: "transparent"
                border.width: out
                border.color: K.Look.alpha(Tokens.color.primary, 1 - (1 - stretch.at(index)) / Math.max(1e-6, 1 - stretch.at(index + 1)))
            }
        }

        Rectangle {
            anchors.fill: parent
            color: {
                const core = K.Look.mix(Tokens.color.primary_glass, Tokens.color.primary_core, stretch.signs);
                return K.Look.alpha(K.Look.mix(core, Tokens.color.primary_flash, root.flash), root.stretchOff ? Tokens.opacity.disabled_content : 1);
            }
        }
    }
}
