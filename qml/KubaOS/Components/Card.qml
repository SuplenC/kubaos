import QtQuick
import KubaOS.Components as K

// A surface inside the page: `kubaos-ui`'s `card::card`, and `pressable_card` while `pressable`.
// It lies flat on what it sits on: one container role above it, the sunken soft hairline inside its
// edge, at the content radius, 16 inside, or `inset`. What it holds stands 16 apart: a header (`CardHeader`),
// a body and a button bar (`CardActions`).
//
// A pressable one is one press target as a whole, a control in the state model (`ControlFace`),
// and holds no controls: its fill takes the state layer, and lit it draws the accent's tube.
// Disabled, it keeps its fill and edge and dims what it holds.
Item {
    id: root

    // Pressed by a click, Enter or Space: a pressable card's.
    signal activated

    default property alias content: slot.data
    property alias room: slot.room
    // The colour role of the surface it sits on, a window's unless it says otherwise.
    property string on: "surface"
    property bool pressable: false
    // How far in what it holds is, at every side.
    property int inset: Tokens.space.s16
    // Whether the keyboard is on a pressable card; Qt's focus by default, or the app's.
    property bool focused: body.activeFocus
    // A state shown whatever the pointer does, `hovered` or `pressed`: the specimen's view of them.
    property alias preview: body.preview
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property bool fillWidth: true
    readonly property bool lit: root.pressable && root.focused && root.enabled
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property color fill: Tokens.color[K.Look.above(root.on)]
    readonly property var probe: ({
            role: "component",
            name: "Card",
            variant: "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    function relayout(): void {
        slot.relayout();
    }

    implicitHeight: slot.implicitHeight

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: root.fill
    }

    K.Pressable {
        id: body

        anchors.fill: parent
        visible: root.pressable
        focused: root.focused
        activeFocusOnTab: root.pressable && body.enabled
        Accessible.role: Accessible.Button
        onActivated: root.activated()

        K.ControlFace {
            control: body
            radius: Tokens.radius.content
            lit: root.lit
            signs: root.signs
        }
    }

    // Over the state layer, so the edge stands as it does at rest.
    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.sunken("soft")
    }

    K.Slot {
        id: slot

        width: root.width
        fill: true
        opacity: root.pressable && !root.enabled ? Tokens.opacity.disabled_content : 1
        leftPadding: root.inset
        rightPadding: root.inset
        topPadding: root.inset
        bottomPadding: root.inset
    }

    K.FocusRing {
        shown: root.lit
        hot: true
        pressed: body.keyDown
        signs: root.signs
        controlRadius: Tokens.radius.content
    }
}
