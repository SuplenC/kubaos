import QtQuick
import KubaOS.Components as K

// A row of days to pick one of, each its forecast at a glance: the clock's week of weather. The
// days share the row's width equally, `space.s4` apart, each its name over its weather's symbol
// over its high over its low. A day has no surface until it is picked; every one is a control in
// the state model (`ControlFace`).
//
// The owner keeps the state: bind `currentIndex` and handle `picked()`. The row is one stop for
// Tab, on the picked day: Left and Right, or h and l, pick the day beside, stopping at either end,
// and Home and End the first and the last. A pick fades over `short`.
Item {
    id: root

    // The days, `[{ name, symbol, high, low }]`: "Wed", "rainy", "14°", "7°".
    property var days: []
    property int currentIndex: 0
    // Whether the keyboard is on it; Qt's focus by default, or the app's where it owns focus.
    property bool focused: root.activeFocus
    // The day drawn `hovered` or `pressed` whatever the pointer does, and which: a sample's.
    property string preview: ""
    property int previewIndex: -1
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    signal picked(int index)

    readonly property bool fillWidth: true
    readonly property var probe: ({
            role: "component",
            name: "DayStrip",
            variant: String(root.days.length),
            fixed: {
                width: false,
                height: true
            }
        })
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Where each day starts and how wide it is: equal, the device pixels left over one each to
    // the first (`kubaos-ui`'s `grid::shares`).
    readonly property var shares: {
        const count = root.days.length;
        const gap = Math.round(Tokens.space.s4 * root.dpr);
        const room = Math.max(0, Math.floor(root.width * root.dpr + 1e-3) - gap * (count - 1));
        const each = Math.floor(room / Math.max(count, 1));
        const spare = room - each * count;
        const share = i => i < spare ? each + 1 : each;
        return root.days.map((_, i) => ({
                    x: ((each + gap) * i + Math.min(i, spare)) / root.dpr,
                    width: share(i) / root.dpr
                }));
    }

    implicitHeight: 2 * Tokens.space.s8 + Tokens.type.label.line + Tokens.type.body.icon + Tokens.type.body_strong.line + Tokens.type.small.line + 3 * Tokens.space.s4
    activeFocusOnTab: root.enabled

    function pick(index: int): void {
        if (index >= 0 && index < root.days.length && index !== root.currentIndex)
            root.picked(index);
    }

    function relayout(): void {
        for (let i = 0; i < cells.count; i++)
            cells.itemAt(i)?.words.relayout();
    }

    Keys.onPressed: event => {
        const k = event.key;
        if (k === Qt.Key_Left || k === Qt.Key_H)
            root.pick(root.currentIndex - 1);
        else if (k === Qt.Key_Right || k === Qt.Key_L)
            root.pick(root.currentIndex + 1);
        else if (k === Qt.Key_Home)
            root.pick(0);
        else if (k === Qt.Key_End)
            root.pick(root.days.length - 1);
        else
            return;
        event.accepted = true;
    }

    Repeater {
        id: cells

        model: root.days

        K.Pressable {
            id: cell

            required property var modelData
            required property int index
            readonly property alias words: words
            readonly property bool current: cell.index === root.currentIndex
            // How far picked it is, 0 to 1.
            property real pick: cell.current ? 1 : 0
            readonly property color ink: K.Look.mix(Tokens.color.on_surface, Tokens.color.on_secondary_container, cell.pick)
            readonly property color quiet: K.Look.mix(Tokens.color.on_surface_variant, Tokens.color.on_secondary_container, cell.pick)
            // The state layer's faint shape, or as far as it is picked, the picked container.
            readonly property var fill: {
                const rest = K.Look.mix(K.Look.alpha(Tokens.color.on_surface, 0), Tokens.color.secondary_container, cell.pick);
                return {
                    rest: rest,
                    lit: rest,
                    litOff: rest,
                    pressed: K.Look.mix(K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.press), Tokens.color.secondary_container_pressed, cell.pick)
                };
            }

            x: root.shares[cell.index]?.x ?? 0
            width: root.shares[cell.index]?.width ?? 0
            height: root.height
            focused: false
            activeFocusOnTab: false
            preview: root.previewIndex === cell.index ? root.preview : ""
            onActivated: root.pick(cell.index)

            Behavior on pick {
                NumberAnimation {
                    duration: Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.standard
                }
            }

            K.ControlFace {
                control: cell
                radius: Tokens.radius.control
                fill: cell.fill
            }

            K.Stack {
                id: words

                probe: null
                x: K.Look.centre(cell.width - width, root.dpr)
                y: Tokens.space.s8
                width: Math.max(name.implicitWidth, symbol.implicitWidth, high.implicitWidth, low.implicitWidth)
                height: implicitHeight
                centred: true
                gap: Tokens.space.s4

                K.Text {
                    id: name

                    text: cell.modelData.name
                    style: Tokens.type.label
                    color: cell.quiet
                }

                K.Icon {
                    id: symbol

                    name: cell.modelData.symbol
                    size: Tokens.type.body.icon
                    color: cell.ink
                }

                K.Text {
                    id: high

                    text: cell.modelData.high
                    style: Tokens.type.body_strong
                    color: cell.ink
                }

                K.Text {
                    id: low

                    text: cell.modelData.low
                    style: Tokens.type.small
                    color: cell.quiet
                }
            }

            K.FocusRing {
                shown: root.focused && cell.current
                controlRadius: Tokens.radius.control
                pressed: cell.keyDown
                signs: root.signs
            }
        }
    }
}
