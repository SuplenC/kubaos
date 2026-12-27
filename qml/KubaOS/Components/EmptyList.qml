import QtQuick
import KubaOS.Components as K

// A list's well with nothing in it: one centred line saying so. `kubaos-ui`'s `list::empty_list`.
Item {
    id: root

    property string text

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "EmptyList",
            variant: "",
            fixed: {
                width: false,
                height: false
            }
        })

    implicitHeight: words.y * 2 + words.implicitHeight

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: K.Look.alpha(Tokens.color.surface_container_low, Tokens.opacity.well)
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.over(K.Look.sunken("soft"), color)
    }

    K.Text {
        id: words

        x: Tokens.space.s8 + K.Look.centre(room - width, root.dpr)
        y: Tokens.space.s8 + Tokens.space.s16
        room: root.width - Tokens.space.s8 * 2
        text: root.text
        style: Tokens.type.body
        maximumLines: 1
        color: Tokens.color.on_surface_variant
    }
}
