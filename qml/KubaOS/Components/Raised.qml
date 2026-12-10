import QtQuick
import KubaOS.Components as K

// A part raised on the ladder, drawn under the content its owner lays over it: `kubaos-ui`'s
// `elevation::raised`. Its fill is its day container role, the one above it at night; it casts the
// step's two layers of `shadow`, a contact layer the same at every step and an ambient one falling
// further and softer with each, measured from its plane's surface whatever it lies on; and its rim
// is a hairline inside its edge in the colour its words are in, at `elevation.rim`.
Item {
    id: root

    // Its step over its plane's surface, 1 to `Tokens.elevation.steps`.
    property int step: 2
    // Its fill by day, by its role's name in `Tokens.color`.
    property string fill: "surface_container"
    // On the inverse fill, `on_surface` by day and night, its words and rim in `surface`: a toast.
    property bool inverse: false
    property int radius: K.Tokens.radius.control

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The colour of the words on it.
    readonly property color ink: root.inverse ? K.Tokens.color.surface : K.Tokens.color.on_surface

    BoxShadow {
        corner: surface.radius
        opaque: true
        nearY: K.Tokens.elevation.contact.y + root.step * K.Tokens.elevation.contact.y_step
        nearBlur: K.Tokens.elevation.contact.blur + root.step * K.Tokens.elevation.contact.blur_step
        nearOpacity: K.Tokens.elevation.contact.opacity
        farY: K.Tokens.elevation.ambient.y + root.step * K.Tokens.elevation.ambient.y_step
        farBlur: K.Tokens.elevation.ambient.blur + root.step * K.Tokens.elevation.ambient.blur_step
        farOpacity: K.Tokens.elevation.ambient.opacity
    }

    Rectangle {
        id: surface

        anchors.fill: parent
        radius: root.radius
        color: root.inverse ? K.Tokens.color.on_surface : K.Tokens.color[K.Look.lifted(root.fill)]
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.over(K.Look.rim(root.ink), color)
    }
}
