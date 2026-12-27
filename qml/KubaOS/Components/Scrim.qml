import QtQuick
import KubaOS.Components as K

// The room a dialog is shown in: everything behind it dimmed (`scrim` at `opacity.scrim`), with
// the dialog in its middle on whole device pixels: `kubaos-ui`'s `dialog::scrim`. It takes every
// press, hover and scroll, and a press on it does nothing. Over an app's window it lies to the
// window's rounded corners (`corner`).
//
// Opening (`open`, or shown open), the scrim and the dialog fade in over `long` on
// `emphasized_decel` as the dialog rises `space.s16` into place a whole device pixel at a time; a
// lit kind's tube strikes on once the dialog has landed. Closing, both fade out over `medium` on
// `emphasized_accel`, and `showing` turns false once they have gone. With reduce motion both fade,
// capped at `short`, with no rise.
Item {
    id: root

    default property alias dialog: room.data
    // Whether its dialog is asked; false fades both out.
    property bool open: true
    // Already there when it is made, with nothing to arrive: a picture of a dialog.
    property bool still: false
    // As tall as its dialog with `space.s32` above and below, rather than all the room it is given:
    // a picture of a dialog on a page, as the specimen draws one.
    property bool hugging: false
    // Its corners, over an app's window: the window's radius.
    property int corner: 0
    // Whether the geometry check reads its dim as a part of its own; a `Backdrop`'s is the
    // backdrop's.
    property bool probed: true
    // Whether it is on screen, arriving, open or leaving: what its window's `visible` follows.
    readonly property bool showing: root.open || root.shown > 0

    // How far it has come in, 0 to 1.
    property real shown: root.still ? 1 : 0
    // How far its tube has struck on, 0 to 1, before the flicker or the curve.
    property real struck: root.still ? 1 : 0

    // Where its dialog lies.
    readonly property alias place: room
    readonly property Item asked: room.children.length > 0 ? room.children[0] : null
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // In a layout it takes all the room it is given, as iced's does; a picture of a dialog on a
    // page is as wide as it is set.
    property bool fillWidth: !root.hugging
    // How far under its place the dialog still is, on whole device pixels.
    readonly property real rise: K.Motion.reduced || !root.open ? 0 : K.Look.snap((1 - root.shown) * Tokens.space.s16, root.dpr)

    function relayout(): void {
        if (root.asked && typeof root.asked.relayout === "function")
            root.asked.relayout();
    }

    // How lit a struck tube is: through `neon.strike`'s even steps with the flicker on, else up
    // on `standard`, which the animation's curve already gives.
    function lit(struck: real): real {
        if (K.Motion.reduced || struck >= 1)
            return 1;
        if (!K.Motion.strikes)
            return struck;
        const steps = Tokens.neon.strike;
        return steps[Math.min(steps.length - 1, Math.floor(struck * steps.length))];
    }

    implicitHeight: root.hugging && root.asked ? root.asked.implicitHeight + 2 * Tokens.space.s32 : 0

    onOpenChanged: root.open ? arriving.restart() : leaving.restart()
    Component.onCompleted: {
        if (root.open && !root.still)
            arriving.restart();
    }

    SequentialAnimation {
        id: arriving

        ScriptAction {
            script: {
                leaving.stop();
                root.struck = 0;
            }
        }

        NumberAnimation {
            target: root
            property: "shown"
            to: 1
            duration: K.Motion.reduced ? Tokens.duration.short : Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_decel
        }

        NumberAnimation {
            target: root
            property: "struck"
            from: 0
            to: 1
            duration: K.Motion.reduced ? 0 : Tokens.duration.medium
            easing.type: K.Motion.strikes ? Easing.Linear : Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    NumberAnimation {
        id: leaving

        target: root
        property: "shown"
        to: 0
        duration: K.Motion.reduced ? Tokens.duration.short : Tokens.duration.medium
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.emphasized_accel
        onStarted: arriving.stop()
    }

    Rectangle {
        readonly property var probe: !root.probed ? null : ({
                role: "component",
                name: "Scrim",
                variant: "",
                fixed: {
                    width: false,
                    height: false
                }
            })

        anchors.fill: parent
        radius: root.corner
        color: K.Look.alpha(Tokens.color.scrim, Tokens.opacity.scrim)
        opacity: root.shown
    }

    // Takes every press, hover and scroll over the dimmed screen, so none reaches what is behind;
    // leaving, it lets them through.
    MouseArea {
        anchors.fill: parent
        enabled: root.open
        acceptedButtons: Qt.AllButtons
        hoverEnabled: true
        onWheel: wheel => wheel.accepted = true
    }

    Item {
        id: room

        anchors.fill: parent
        opacity: root.shown
        enabled: root.open
    }

    Binding {
        when: root.asked !== null
        target: root.asked
        property: "x"
        value: root.asked ? K.Look.centre(root.width - root.asked.width, root.dpr) : 0
    }

    Binding {
        when: root.asked !== null
        target: root.asked
        property: "y"
        value: root.asked ? K.Look.centre(root.height - root.asked.height, root.dpr) + root.rise : 0
    }

    Binding {
        when: root.asked !== null && !root.hugging
        target: root.asked
        property: "room"
        value: root.height
    }

    Binding {
        when: root.asked !== null
        target: root.asked
        property: "asking"
        value: root.open
    }

    Binding {
        when: root.asked !== null
        target: root.asked
        property: "lit"
        value: root.lit(root.struck)
    }
}
