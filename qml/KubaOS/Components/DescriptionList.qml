import QtQuick
import KubaOS.Components as K

// Facts beside their labels, as a summary reads them: `kubaos-ui`'s
// `description::description_list`. One under the other, 8 apart: each label in `small` a quarter
// of the width, never narrower than its longest word, its value in `body` the rest, wrapping, the
// two on one baseline, and an optional mono line under the value for a path, an email or a
// version, which break badly wrapped mid-token.
//
// A line may end in an action (a small Text icon button), in a column of its own past the values:
// it shows while the pointer is on its line or the keyboard is on it.
Item {
    id: root

    // `[{ label, value, sub, action, shown }]`: `sub` optional, `action` a Component or none, and
    // `shown` its action shown whatever the pointer does, a sample's.
    property var facts: []
    // The widest it may grow, offered by its parent.
    property real room: Infinity

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool acting: root.facts.some(fact => fact.action)
    // The labels' column: the first of two that split the width 1 to 3, the odd device pixel its.
    readonly property real labelWidth: {
        const gap = Tokens.space.s8;
        const shared = Math.max(Math.floor(root.width * root.dpr + 1e-3) - Math.round(gap * root.dpr), 0);
        const quarter = Math.ceil(shared / 4) / root.dpr;
        const words = root.facts.reduce((all, fact) => all.concat(fact.label.split(" ")), []);
        const longest = words.reduce((widest, word) => Math.max(widest, K.Advances.of(Tokens.type.small, /[^\x00-\x7f]/.test(word), word)), 0);
        return Math.max(quarter, K.Look.snapUp(longest, root.dpr));
    }
    readonly property real valueX: root.labelWidth + Tokens.space.s8
    readonly property real valueWidth: Math.max(0, root.width - root.valueX - (root.acting ? Tokens.size.control_sm + Tokens.space.s8 : 0))
    // How far under its value's top a label starts, the two on one baseline.
    readonly property real drop: (root.baselineOf(Tokens.type.body) - root.baselineOf(Tokens.type.small)) / root.dpr
    readonly property var probe: ({
            role: "component",
            name: "DescriptionList",
            variant: root.acting ? "actions" : "",
            fixed: {
                width: false,
                height: false
            }
        })

    // How far down a line of `style` its baseline is, in whole device pixels: Geist's rounded
    // ascent and descent centred in the line, the odd pixel under them, as the mockups' browser
    // sets a line.
    function baselineOf(style: QtObject): real {
        const size = style.size * root.dpr;
        const ascent = Math.round(1.005 * size);
        const descent = Math.round(0.295 * size);
        return Math.floor((Math.round(style.line * root.dpr) - ascent - descent) / 2) + ascent;
    }

    implicitHeight: lines.implicitHeight

    Column {
        id: lines

        width: root.width
        spacing: Tokens.space.s8

        Repeater {
            model: root.facts

            Item {
                id: fact

                required property var modelData
                readonly property bool acts: over.hovered || fact.modelData.shown === true || (action.item?.focused ?? false)

                width: lines.width
                implicitHeight: {
                    const said = value.implicitHeight + (detail.visible ? Tokens.space.s4 + detail.implicitHeight : 0);
                    return K.Look.snapUp(Math.max(root.drop + label.implicitHeight, said), root.dpr);
                }

                HoverHandler {
                    id: over
                }

                K.Text {
                    id: label

                    y: root.drop
                    room: root.labelWidth
                    text: fact.modelData.label
                    style: Tokens.type.small
                    color: Tokens.color.on_surface_variant
                }

                K.Text {
                    id: value

                    x: root.valueX
                    room: root.valueWidth
                    text: fact.modelData.value
                    style: Tokens.type.body
                }

                K.Text {
                    id: detail

                    visible: !!fact.modelData.sub
                    x: root.valueX
                    y: value.implicitHeight + Tokens.space.s4
                    room: root.valueWidth
                    text: fact.modelData.sub ?? ""
                    style: Tokens.type.mono
                    color: Tokens.color.on_surface_variant
                    maximumLines: 1
                }

                // Clear rather than hidden, so Tab reaches it. A press finds it only under a
                // pointer, which shows it.
                Loader {
                    id: action

                    x: fact.width - width
                    y: K.Look.centre(fact.height - height, root.dpr)
                    active: !!fact.modelData.action
                    sourceComponent: fact.modelData.action ?? null
                    opacity: fact.acts ? 1 : 0

                    Behavior on opacity {
                        NumberAnimation {
                            duration: Tokens.duration.short
                            easing.type: Easing.BezierSpline
                            easing.bezierCurve: Tokens.easing.standard
                        }
                    }
                }
            }
        }
    }
}
