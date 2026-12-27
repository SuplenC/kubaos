import QtQuick
import KubaOS.Components as K

// Words in a `Pill` that change: the old fade out as their room closes and the new fade in as
// theirs opens, over `medium` on `standard_decel`, so the pill's width eases from the one to the
// other. With reduce motion they change at once.
Item {
    id: root

    property string text
    property QtObject style: K.Tokens.type.button_small
    property color color: K.Tokens.color.on_surface
    // The words it is caught changing from, at the start of the change: a sample of one.
    property string from: ""
    // The words shown, and those leaving.
    property string said: ""
    property string was: ""
    // How far the change has gone, 0 to 1.
    property real open: 1
    readonly property real shut: 1 - root.open
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    function take(): void {
        if (root.text === root.said)
            return;
        if (root.from !== "") {
            root.was = root.from;
            root.said = root.text;
            root.open = 0;
            return;
        }
        const atOnce = root.said === "" || !root.visible || K.Motion.reduced;
        root.was = atOnce ? "" : root.said;
        root.said = root.text;
        if (atOnce) {
            swap.stop();
            root.open = 1;
        } else {
            swap.restart();
        }
    }

    implicitWidth: leaving.width + arriving.width
    implicitHeight: words.implicitHeight
    Component.onCompleted: root.take()
    onTextChanged: root.take()

    NumberAnimation {
        id: swap

        target: root
        property: "open"
        from: 0
        to: 1
        duration: K.Tokens.duration.medium
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard_decel
        onFinished: root.was = ""
    }

    Item {
        id: leaving

        // The gap before the words closes with the old ones' room as it opens with the new ones',
        // but for the row's first.
        x: root.x > 0 ? -(root.parent?.gap ?? 0) * root.open : 0
        visible: root.was !== ""
        width: visible ? K.Look.snapUp(old.implicitWidth * root.shut, root.dpr) : 0
        height: root.height
        clip: true
        opacity: root.shut

        K.Text {
            id: old

            text: root.was
            style: root.style
            color: root.color
        }
    }

    Item {
        id: arriving

        x: leaving.width
        visible: root.open > 0
        width: K.Look.snapUp(words.implicitWidth * root.open, root.dpr)
        height: root.height
        clip: root.open < 1
        opacity: root.open

        K.Text {
            id: words

            text: root.said
            style: root.style
            color: root.color
        }
    }
}
