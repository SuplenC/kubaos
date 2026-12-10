import QtQuick
import KubaOS.Components as K

// The shape of what is loading, held in its place until it arrives, so what arrives moves nothing:
// `kubaos-ui`'s `skeleton::skeleton`. Glass of the accent with no edge, `opacity.skeleton` of it
// (`skeleton_light` by day), that breathes while it shows, as a sign's gas warms up before it
// lights: it rises to `skeleton_peak` and falls back with every other bone (`Breath`), and at
// night a faint glow comes and goes with the peak. With reduce motion it holds still at rest.
Item {
    id: root

    // `line` (a line of text in `style`), `circle` (an icon `size` across) or `block` (`size`
    // tall, at `radius`).
    property string bone: "line"
    property QtObject style: Tokens.type.body
    property int size: Tokens.icon.s24
    property int radius: Tokens.radius.control
    // Whether the geometry check sees it: a `Media` box's placeholder is the box's own.
    property bool reported: true
    // Whether what it stands in for is on its way. A picture that failed or has no source keeps
    // its placeholder still, so nothing animates for good.
    property bool loading: true

    readonly property bool circle: root.bone === "circle"
    readonly property bool fillWidth: !root.circle
    readonly property var probe: root.reported ? {
        role: "component",
        name: "Skeleton",
        variant: root.bone,
        fixed: {
            width: false,
            height: false
        }
    } : null

    readonly property bool night: Tokens.mode === "dark"
    readonly property real rest: root.night ? Tokens.opacity.skeleton : Tokens.opacity.skeleton_light
    readonly property real peak: root.night ? Tokens.opacity.skeleton_peak : Tokens.opacity.skeleton_light_peak
    readonly property bool breathes: root.visible && root.loading && Window.window !== null && Window.window.visible
    readonly property real warm: root.breathes ? K.Breath.warm : 0
    // Whether `Breath` counts it.
    property bool counted: false

    implicitWidth: root.circle ? root.size : 0
    implicitHeight: root.bone === "line" ? root.style.line : root.size

    function count(breathes: bool): void {
        if (breathes === root.counted)
            return;
        root.counted = breathes;
        K.Breath.bones += breathes ? 1 : -1;
    }

    onBreathesChanged: root.count(root.breathes)
    Component.onCompleted: root.count(root.breathes)
    Component.onDestruction: root.count(false)

    K.BoxShadow {
        visible: root.night && root.warm > 0
        corner: shape.radius
        color: Tokens.color.primary
        nearBlur: Tokens.focus.near
        nearOpacity: Tokens.opacity.skeleton_glow * root.warm
    }

    Rectangle {
        id: shape

        anchors.fill: parent
        radius: root.bone === "line" ? Tokens.radius.small : root.circle ? Tokens.radius.full : root.radius
        color: K.Look.alpha(Tokens.color.primary, root.rest + (root.peak - root.rest) * root.warm)
    }
}
