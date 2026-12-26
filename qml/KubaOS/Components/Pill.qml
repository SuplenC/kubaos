import QtQuick
import KubaOS.Components as K

// An item in the bar, lying flat on its glass: `kubaos-ui`'s `pill::pill`. A row `size.bar_row`
// tall, its content `space.s8` apart, centred on device pixels, with no fill and no ends of its own
// (`space.s4` round a lone symbol). Only what must be seen across the room (a recording, the screen
// shared, the camera in use) sits in a filled capsule inside it, `size.bar_capsule` tall, the
// content taking its `ink`; one thing in a flat pill can sit in a `PillCapsule` of its own. What
// comes and goes as the content changes is a `PillRoom`, and words that change a `PillWords`.
//
// With `interactive` it takes the pointer and sends clicked(), rightClicked() and scrolled(steps):
// a control in the state model, though never a stop for Tab, so a panel's keyboard focus never
// wanders into the bar. Its capsules take the state layer, and its content dips as it is pressed;
// a flat one's hover is the bar's edge light. `tooltip` shows in a hint under it.
Item {
    id: root

    default property alias content: row.data
    // `neutral` (the bar's own) and `preview` (a preview build) lie flat; `recording`, `sharing`
    // (the screen shared) and `camera` sit in a capsule.
    property string tone: "neutral"
    // Holds a lone symbol, with room round it.
    property bool lone: false
    // Room at each end, where a pill sets its own.
    property int padding: root.capsule ? K.Tokens.space.s8 : root.lone ? K.Tokens.space.s4 : 0
    property alias spacing: row.gap
    property bool interactive: false
    // It opens a card or a menu, so the bar's edge light goes to full under it as it is pressed.
    property bool opens: false
    property string tooltip
    // Its hint above it whatever the room.
    property bool hintAbove: false
    // A state shown whatever the pointer does, `hovered` or `pressed`: the specimen's view of them.
    property alias preview: pointer.preview
    // What takes its pointer, whose state a `PillCapsule` in it shows.
    readonly property alias pointer: pointer
    readonly property alias hovered: pointer.hovered
    readonly property alias down: pointer.down
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The colour of its words and symbols.
    readonly property color ink: root.tone === "preview" ? K.Tokens.color.cold : root.tone === "sharing" ? K.Tokens.color.on_sharing_container : root.capsule ? K.Tokens.color.on_error_container : K.Tokens.color.on_surface
    readonly property bool capsule: ["recording", "sharing", "camera"].includes(root.tone)
    // The words the hint shows: `tooltip` while the pointer is over the pill, kept as it fades
    // out. Bound to `tooltip` itself, a hint that changes every sample (the system monitor's)
    // would lay its words out every sample unseen.
    property string hintText
    readonly property var probe: ({
            role: "component",
            name: "Pill",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })

    signal clicked
    signal rightClicked
    signal scrolled(int steps)

    implicitWidth: K.Look.snapUp(row.implicitWidth + root.padding * 2, root.dpr)
    implicitHeight: K.Tokens.size.bar_row
    onHoveredChanged: {
        if (root.hovered)
            root.hintText = root.tooltip;
    }
    onTooltipChanged: {
        if (root.hovered)
            root.hintText = root.tooltip;
    }

    // Under the content, so a press target inside a pill takes its own pointer.
    K.Pressable {
        id: pointer

        anchors.fill: parent
        enabled: root.interactive
        activeFocusOnTab: false
        onActivated: root.clicked()

        // Right clicks and the wheel, which a `Pressable` leaves alone.
        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.RightButton
            cursorShape: Qt.PointingHandCursor
            onClicked: root.rightClicked()
            onWheel: wheel => root.scrolled(wheel.angleDelta.y > 0 ? 1 : -1)
        }
    }

    Item {
        id: dipped

        // How far its content is dipped: what a geometry dump lays it out without.
        readonly property real drawnScale: dipped.scale

        width: root.width
        height: root.height
        scale: pointer.down ? K.Tokens.scale.press_dip : 1

        Behavior on scale {
            NumberAnimation {
                duration: K.Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        CapsuleFace {
            y: K.Look.centre(root.height - height, root.dpr)
            width: root.width
            visible: root.capsule
            control: pointer
            fill: root.tone === "sharing" ? K.Tokens.color.sharing_container : K.Tokens.color.error_container
        }

        K.Row {
            id: row

            // Whether something in it is coming or going, when no gap is whole: a room part way
            // open, or one a sample holds as its change begins. A room settled shut is no change.
            readonly property bool changing: Array.from(row.children).some(kid => kid.open !== undefined && (kid.caught === true || (kid.open > 0 && kid.open < 1)))

            x: root.padding
            y: K.Look.centre(root.height - row.implicitHeight, root.dpr)
            gap: K.Tokens.space.s8
            align: "centre"
            probe: ({
                    role: row.changing ? "box" : "layout",
                    axis: "x",
                    gap: row.gap,
                    align: row.align
                })
        }
    }

    Loader {
        anchors.fill: parent
        active: root.interactive && root.tooltip !== ""

        sourceComponent: K.Hint {
            text: root.hintText || root.tooltip
            shown: root.hovered || root.preview !== ""
            above: root.hintAbove
        }
    }
}
