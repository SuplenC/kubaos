import QtQuick
import QtQuick.Effects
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

    RectangularShadow {
        anchors.fill: surface
        radius: surface.radius
        offset.y: K.Tokens.elevation.contact.y + root.step * K.Tokens.elevation.contact.y_step
        blur: K.Tokens.elevation.contact.blur + root.step * K.Tokens.elevation.contact.blur_step
        color: K.Look.alpha(K.Tokens.color.shadow, K.Tokens.elevation.contact.opacity)
    }

    RectangularShadow {
        anchors.fill: surface
        radius: surface.radius
        offset.y: K.Tokens.elevation.ambient.y + root.step * K.Tokens.elevation.ambient.y_step
        blur: K.Tokens.elevation.ambient.blur + root.step * K.Tokens.elevation.ambient.blur_step
        color: K.Look.alpha(K.Tokens.color.shadow, K.Tokens.elevation.ambient.opacity)
    }

    Rectangle {
        id: surface

        anchors.fill: parent
        radius: root.radius
        color: root.inverse ? K.Tokens.color.on_surface : K.Tokens.color[K.Look.lifted(root.fill)]
    }

    // The rim, over the fill: a rectangle's own border takes the place of its fill, and the rim
    // would then tint the shadow under it rather than the fill.
    Rectangle {
        anchors.fill: surface
        radius: surface.radius
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.rim(root.ink)
    }
}
