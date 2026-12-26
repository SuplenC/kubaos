import QtQuick
import KubaOS.Components as K

// One thing to try, ticked once it is done: `kubaos-ui`'s `task::task`. A card
// `size.row_two_line` tall at the least, `space.s12` in above and below and `space.s16` at its
// sides, at the content corner, on `surface_container` with a hairline edge in `outline_variant`:
// a round tick `size.check` wide, `space.s12`, then its title in `body_strong` over a line in
// `small`. Words to type in the title (`typed`) are set in `mono_large` in `primary`, `space.s4`
// after the words before them. Done, the card lights as a picked card is, the tube in `primary`
// with its near glow at night and the accent's tint in it, over `medium` on `standard`; its tick
// fills `primary_fill` and pops in from 0.4 of its size over `medium` on `pop`. Reduce motion
// shows it done at once. It takes no focus: the page's own keys do what it asks.
Item {
    id: root

    // The title's words before what to type, what to type, and the words after it.
    property string before
    property string typed: ""
    property string after: ""
    // The line under the title.
    property string line
    property bool done: false
    // Whether a press on it starts what it asks for.
    property bool pressable: false

    signal pressed

    // How far it is lit, 0 to 1.
    property real lit: root.done ? 1 : 0
    // How large the tick stands as it pops in.
    property real popped: 1
    // Whether it has been made: one made done is lit from its first frame, its tick not popping.
    property bool ready: false

    readonly property bool fillWidth: true
    property real room: Infinity
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real padX: Tokens.space.s16
    readonly property real padY: Tokens.space.s12
    readonly property var probe: ({
            role: "component",
            name: "Task",
            variant: root.done ? "done" : "",
            fixed: {
                width: false,
                height: false
            }
        })

    function relayout(): void {
        words.room = root.width - root.padX * 2 - Tokens.size.check - Tokens.space.s12;
        words.width = words.room;
        words.relayout();
    }

    implicitWidth: root.padX * 2 + Tokens.size.check + Tokens.space.s12 + words.implicitWidth
    implicitHeight: Math.max(Tokens.size.row_two_line, K.Look.snapUp(words.implicitHeight, root.dpr) + root.padY * 2)
    onWidthChanged: root.relayout()
    onDoneChanged: {
        if (root.ready && root.done && !K.Motion.reduced)
            pop.restart();
    }
    Component.onCompleted: root.ready = true

    Behavior on lit {
        enabled: root.ready && !K.Motion.reduced

        NumberAnimation {
            duration: Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    NumberAnimation {
        id: pop

        target: root
        property: "popped"
        from: 0.4
        to: 1
        duration: Tokens.duration.medium
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.pop
    }

    // The near glow at night: bands that all start at the card's edge and reach a device pixel
    // further out each.
    Repeater {
        model: Tokens.mode === "dark" && root.lit > 0 ? Math.ceil(Tokens.focus.near * root.dpr - 1e-3) : 0

        Rectangle {
            required property int index
            readonly property real out: (index + 1) / root.dpr

            x: -out
            y: -out
            width: root.width + out * 2
            height: root.height + out * 2
            radius: K.Look.outset(Tokens.radius.content, out)
            color: "transparent"
            border.width: out
            border.color: K.Look.alpha(Tokens.color.primary, K.Look.nearBand(index, root.dpr) * root.lit)
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: K.Look.alpha(Tokens.color.surface_container, 1 - root.lit)
    }

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: K.Look.alpha(Tokens.color.primary, Tokens.opacity.tint * root.lit)
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.alpha(Tokens.color.outline_variant, 1 - root.lit)
    }

    Rectangle {
        visible: root.lit > 0
        anchors.fill: parent
        radius: Tokens.radius.content
        color: "transparent"
        border.width: K.Look.stroke(Tokens.focus.tube, root.dpr)
        border.color: K.Look.alpha(Tokens.color.primary, root.lit)
    }

    Item {
        id: tick

        x: root.padX
        y: K.Look.centre(root.height - height, root.dpr)
        width: Tokens.size.check
        height: Tokens.size.check

        Item {
            anchors.fill: parent
            scale: root.popped

            Rectangle {
                anchors.fill: parent
                radius: width / 2
                color: root.done ? Tokens.color.primary_fill : "transparent"
                border.width: root.done ? 0 : K.Look.thin(root.dpr)
                border.color: Tokens.color.outline
            }

            K.Icon {
                x: K.Look.snap((tick.width - Tokens.icon.s16) / 2, root.dpr)
                y: x
                name: "check"
                size: Tokens.icon.s16
                color: root.done ? Tokens.color.on_primary_fill : "transparent"
            }
        }
    }

    K.Stack {
        id: words

        x: root.padX + Tokens.size.check + Tokens.space.s12
        y: K.Look.centre(root.height - height, root.dpr)
        fill: true

        K.Row {
            fill: true
            align: "centre"

            K.Text {
                text: root.before
                style: Tokens.type.body_strong
            }

            K.Gap {
                visible: root.typed !== ""
                space: Tokens.space.s4
            }

            K.Text {
                visible: root.typed !== ""
                text: root.typed
                style: Tokens.type.mono_large
                color: Tokens.color.primary
            }

            K.Text {
                visible: root.after !== ""
                text: root.after
                style: Tokens.type.body_strong
            }
        }

        K.Text {
            readonly property bool fillWidth: true

            text: root.line
            style: Tokens.type.small
            color: Tokens.color.on_surface_variant
        }
    }

    MouseArea {
        anchors.fill: parent
        enabled: root.pressable
        cursorShape: root.pressable ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: root.pressed()
    }
}
