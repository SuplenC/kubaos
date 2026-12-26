import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// One step of a stepper or a checklist: `kubaos-ui`'s `step::step`. An optional symbol, a
// `body_strong` title and a `small` subtitle that wraps to as many lines as it needs, then where
// the step stands: to do a plain chip, done a tonal one with a check, an action (Reboot) the
// accent with its symbol, since it is what to do next; the current step is the selected row, on
// `secondary_container`. A narrow rail shows a `mark` instead: a check when done, the action's
// symbol in the accent, other words' symbol muted. Where the row is too narrow for the chip beside
// the title's first word, the chip goes under the words.
//
// `size.row` tall at the least; with a subtitle `space.s8` above and below, so
// `size.row_two_line` with its first line and a line taller for each line more; `space.s12` in at
// the sides, its parts centred down it. Its corner is its box's less the box's padding: a list
// well's `radius.row`, or Kōbō's rail's (`radius.surface` less `space.s12`).
//
// In a rail the symbol is a bead: unlit in the muted ink until its step is reached, then
// `primary`, glowing near and far at night while the signs are on, the current one humming while
// its work runs (down to `opacity.hum` and back over `hum` each way on `standard`, still with
// reduce motion); the current row there is a quiet fill, `on_surface` at `opacity.hover`, its
// words as they rest. A step that failed shows `error` in `error` for its symbol, unlit. A
// `pressable` step is a control: focused from the keyboard, the accent's tube inside its edge with
// the glow outside at night; hovered and pressed, the state layer over its fill.
K.Pressable {
    id: root

    property string title
    property string subtitle
    property string icon: ""
    // `todo`, `current`, `done` or `action`.
    property string status: "todo"
    // The action's label and symbol, while the step waits on one.
    property string actionLabel: ""
    property string actionIcon: ""
    // Other words on the state's chip, in the state's look ("Waiting", "Not here"), and their
    // symbol.
    property string words: ""
    property string wordsIcon: ""
    // The state as a mark at the end in place of a chip.
    property bool mark: false
    // The box it sits in: a list's `well`, or Kōbō's `rail`.
    property string box: "well"
    // The row picked.
    property bool selected: false
    // The step failed: its symbol is `error`, in `error`.
    property bool failed: false
    // The current step's work is running: in a rail, its symbol hums.
    property bool running: false
    // Whether it takes a press.
    property bool pressable: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    // Whether the chip stands under the words. Steps one under the other keep their chips in one
    // column: a list of them sets it on every one while any is `narrow`.
    property bool under: root.narrow

    // Whether the row leaves the title less than its first word beside the chip.
    readonly property bool narrow: root.hasChip && root.width > 0 && root.width - Tokens.space.s12 * 3 - beside.implicitWidth - (root.symbolName === "" ? 0 : symbol.implicitWidth + Tokens.space.s12) < K.Look.snapUp(K.Advances.of(Tokens.type.body_strong, /[^\x00-\x7f]/.test(root.firstWord), root.firstWord), root.dpr)
    readonly property string firstWord: root.title.trim().split(/\s+/)[0]
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool hasChip: !root.mark && root.status !== "current"
    readonly property bool fillWidth: true
    readonly property bool rail: root.box === "rail"
    readonly property bool picked: root.selected || root.status === "current"
    readonly property bool reached: root.status === "done" || root.status === "current"
    readonly property bool lit: root.pressable && root.focused && root.enabled
    readonly property bool tinted: root.picked && !root.rail
    readonly property color main: root.tinted ? Tokens.color.on_secondary_container : Tokens.color.on_surface
    readonly property color muted: root.tinted ? K.Look.alpha(Tokens.color.on_secondary_container, Tokens.opacity.subdued_text) : Tokens.color.on_surface_variant
    readonly property color fill: !root.picked ? "transparent" : root.rail ? K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.hover) : Tokens.color.secondary_container
    readonly property real corner: root.rail ? K.Look.nested(Tokens.radius.surface, Tokens.space.s12) : Tokens.radius.row
    readonly property string symbolName: root.failed ? "error" : root.icon
    readonly property real padY: root.subtitle === "" ? 0 : Tokens.space.s8
    readonly property var probe: ({
            role: "component",
            name: "Step",
            variant: [root.status, root.icon === "" ? "" : "icon", root.subtitle === "" ? "" : "two-line", root.mark ? "mark" : "", root.failed ? "failed" : "", root.running ? "running" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: false
            }
        })

    component StateChip: K.Chip {
        // On a selected row done is plain with its check: the accent's tint over the row's
        // secondary container leaves its label under 4.5:1.
        kind: root.status === "done" && !root.picked ? "Accent" : root.status === "action" ? "Filled" : "Neutral"
        icon: root.words !== "" ? root.wordsIcon : root.status === "done" ? "check" : root.status === "action" ? root.actionIcon : ""
        text: root.words !== "" ? root.words : root.status === "done" ? "Done" : root.status === "action" ? root.actionLabel : "To do"
    }

    function relayout(): void {
        line.width = root.width - Tokens.space.s12 * 2;
        line.room = line.width;
        line.relayout();
    }

    implicitHeight: Math.max(Tokens.size.row, K.Look.snapUp(line.implicitHeight, root.dpr) + root.padY * 2)
    activeFocusOnTab: root.pressable && root.enabled
    Accessible.role: root.pressable ? Accessible.Button : Accessible.NoRole
    takesPress: root.pressable
    onWidthChanged: root.relayout()

    K.ControlFace {
        control: root
        radius: root.corner
        visible: root.pressable
        lit: root.lit
        signs: root.signs
        layerOver: root.picked ? 1 : 0
        fill: root.picked ? {
            rest: root.fill,
            lit: root.fill,
            litOff: root.fill,
            pressed: root.fill
        } : null
    }

    Rectangle {
        anchors.fill: parent
        visible: !root.pressable
        radius: root.corner
        color: root.fill
    }

    K.Row {
        id: line

        x: Tokens.space.s12
        y: K.Look.centre(root.height - line.height, root.dpr)
        fill: true
        gap: Tokens.space.s12
        align: "centre"

        Item {
            id: symbol

            readonly property int size: root.subtitle === "" ? Tokens.type.body_strong.icon : Tokens.icon.two_line
            readonly property color ink: root.failed ? Tokens.color.error : !root.rail ? root.main : root.reached ? Tokens.color.primary : root.muted
            // A reached step's bead glows at night, as a lit control does.
            readonly property real glow: root.rail && root.reached && !root.failed ? root.signs : 0

            visible: root.symbolName !== ""
            implicitWidth: symbol.size
            implicitHeight: symbol.size

            K.Icon {
                id: glyph

                name: root.symbolName
                size: symbol.size
                color: symbol.ink
                // The current step's bead hums while its work runs.
                SequentialAnimation on opacity {
                    running: root.rail && root.running && root.status === "current" && !K.Motion.reduced
                    loops: Animation.Infinite
                    onStopped: glyph.opacity = 1

                    NumberAnimation {
                        to: Tokens.opacity.hum
                        duration: Tokens.duration.hum
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }

                    NumberAnimation {
                        to: 1
                        duration: Tokens.duration.hum
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }

                layer.enabled: symbol.glow > 0
                // The near glow and the far one, as CSS's two drop shadows: at multiplier 1,
                // MultiEffect spreads a shadow as far as CSS's of the same radius.
                layer.effect: MultiEffect {
                    shadowEnabled: true
                    shadowColor: Tokens.color.primary
                    shadowOpacity: Tokens.focus.near_opacity * symbol.glow
                    shadowBlur: 1
                    blurMax: Tokens.focus.near
                    blurMultiplier: 1
                    shadowHorizontalOffset: 0
                    shadowVerticalOffset: 0
                    layer.enabled: true
                    layer.effect: MultiEffect {
                        shadowEnabled: true
                        shadowColor: Tokens.color.primary
                        shadowOpacity: Tokens.focus.far_opacity * symbol.glow
                        shadowBlur: 1
                        blurMax: Tokens.focus.far
                        blurMultiplier: 1
                        shadowHorizontalOffset: 0
                        shadowVerticalOffset: 0
                    }
                }
            }
        }

        K.Stack {
            fill: true
            gap: Tokens.space.s4

            K.Text {
                text: root.title
                style: Tokens.type.body_strong
                maximumLines: 1
                color: root.main
            }

            K.Text {
                visible: root.subtitle !== ""
                text: root.subtitle
                style: Tokens.type.small
                color: root.muted
            }

            StateChip {
                visible: root.hasChip && root.under
            }
        }

        StateChip {
            id: beside

            visible: root.hasChip && !root.under
        }

        Item {
            visible: root.mark
            implicitWidth: Tokens.type.body_strong.icon
            implicitHeight: Tokens.type.body_strong.icon

            K.Icon {
                visible: root.status === "done" || root.status === "action" || root.wordsIcon !== ""
                name: root.status === "done" ? "check" : root.status === "action" ? root.actionIcon : root.wordsIcon
                size: Tokens.type.body_strong.icon
                color: root.status === "action" ? Tokens.color.primary : root.status === "done" ? root.main : root.muted
            }
        }
    }

    K.FocusRing {
        shown: root.lit
        hot: true
        pressed: root.keyDown
        signs: root.signs
        controlRadius: root.corner
    }
}
