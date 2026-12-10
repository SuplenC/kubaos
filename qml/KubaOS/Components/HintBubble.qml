import QtQuick
import KubaOS.Components as K

// A hint's bubble on its own: `kubaos-ui`'s `hint::bubble`. The inverse colours, `label` type, 8 by
// 4 inside, the row radius, on whole device pixels. `Hint` floats one beside its control; a page
// that shows what a hint says, as the specimen does, lays one out.
Rectangle {
    id: bubble

    property string text
    // Whether it floats over the page beside its control, as a `Hint`'s does, or is laid out.
    property bool floats: false
    // How far a floating one has moved aside from where it is held, into the box that cuts its
    // control. The geometry check reads it where it is held, as iced's probe, which knows no such
    // box, reports it.
    property real moved: 0

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "Hint",
            variant: "",
            fixed: {
                width: false,
                height: true
            },
            floats: bubble.floats
        })

    implicitWidth: K.Look.snapUp(label.implicitWidth + Tokens.space.s8 * 2, bubble.dpr)
    implicitHeight: K.Look.snapUp(label.implicitHeight + Tokens.space.s4 * 2, bubble.dpr)
    radius: Tokens.radius.row
    color: Tokens.color.on_surface

    K.Text {
        id: label

        x: Tokens.space.s8
        y: Tokens.space.s4
        // Its box as the bubble's, rounded up to whole device pixels.
        width: bubble.width - Tokens.space.s8 * 2
        text: bubble.text
        style: Tokens.type.label
        color: Tokens.color.surface
    }
}
