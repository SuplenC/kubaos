import QtQuick
import QtQuick.Shapes
import KubaOS.Components as K
import "gallery.js" as Gallery

// The neon lamp over a picture on the wall, and its light (`docs/design/components/wallpaper-picker.md`,
// "The wall"): a tube `space.s4` thick and `scale.gallery_lamp` of its picture wide, in that
// picture's own primary whether lit or not, so a lamp never changes colour; and round its middle a
// radial light over wall and floor alike, `scale.gallery_light_width` of the screen across and
// `scale.gallery_light_height` down, fallen to a quarter at `scale.gallery_light_falloff` of its
// reach. Only the lamp over the picture in front of you lights, as far as the room is lit
// (`lamp`); while it is off the one in front keeps the dark room's grey. By day, and with the signs
// off, nothing glows: the tube's tone alone.
//
// Its middle is where it is put: the owner places it by `x` and `y` of that point.
Item {
    id: root

    // The picture's primary in the page's mode, or "" for an empty folder's frame.
    property string tone: ""
    // How lit it is, 0 to 1: the room's light over the lamp that lights it, 0 over every other.
    property real lamp: 0
    // Whether it hangs over the picture in front of you.
    property bool front: false
    // The screen's size, which the light's reach is shares of.
    property real screenWidth: 0
    property real screenHeight: 0
    property real pictureWidth: 0

    readonly property bool day: K.Tokens.mode === "light"
    readonly property real glow: K.Look.signs
    readonly property string shownTone: root.tone !== "" ? root.tone : K.Tokens.color.primary.toString()
    // How far it is shown: the subdued neighbours' fade, in its colours' alpha, never an opacity,
    // which would fade its light with them.
    property real shown: root.front ? 1 : K.Tokens.opacity.subdued
    // How far it is the lamp in front of you, carrying the dark room's grey with it.
    property real fronted: root.front ? 1 : 0
    readonly property real lightWidth: root.screenWidth * K.Tokens.scale.gallery_light_width
    readonly property real lightHeight: root.screenHeight * K.Tokens.scale.gallery_light_height
    readonly property real strength: Gallery.lightStrength(root.lamp, root.fronted, K.Tokens.opacity.lamp_dark, K.Tokens.opacity.lamp_light, root.glow)
    readonly property color light: Gallery.lightOf(root.shownTone, K.Tokens.color.on_surface.toString(), root.lamp)

    width: 0
    height: 0

    Behavior on shown {
        NumberAnimation {
            duration: K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    Behavior on fronted {
        NumberAnimation {
            duration: K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    // The light: a circle of the reach across, its gradient fallen to a quarter at the falloff,
    // drawn squashed to the reach down. Nothing draws while it has no strength.
    Shape {
        x: -root.lightWidth
        y: -root.lightWidth
        width: root.lightWidth * 2
        height: root.lightWidth * 2
        visible: root.strength > 0
        preferredRendererType: Shape.CurveRenderer
        transform: Scale {
            origin.x: root.lightWidth
            origin.y: root.lightWidth
            yScale: root.lightWidth > 0 ? root.lightHeight / root.lightWidth : 1
        }

        ShapePath {
            startX: 0
            startY: 0
            // design-allow(size): -1 is Shape's own word for no stroke, not a size
            strokeWidth: -1
            fillGradient: RadialGradient {
                centerX: root.lightWidth
                centerY: root.lightWidth
                centerRadius: root.lightWidth
                focalX: root.lightWidth
                focalY: root.lightWidth

                GradientStop {
                    position: 0
                    color: K.Look.alpha(root.light, root.strength)
                }

                GradientStop {
                    position: K.Tokens.scale.gallery_light_falloff
                    color: K.Look.alpha(root.light, root.strength / 4)
                }

                GradientStop {
                    position: 1
                    color: K.Look.alpha(root.light, 0)
                }
            }

            PathLine {
                x: root.lightWidth * 2
                y: 0
            }

            PathLine {
                x: root.lightWidth * 2
                y: root.lightWidth * 2
            }

            PathLine {
                x: 0
                y: root.lightWidth * 2
            }

            PathLine {
                x: 0
                y: 0
            }
        }
    }

    Item {
        id: tube

        readonly property real fade: root.shown
        readonly property color fill: Gallery.tube(root.shownTone, root.lamp, root.day, K.Look.signsOff, K.Tokens.color.outline_variant.toString())

        x: -tube.width / 2
        y: -tube.height / 2
        width: root.pictureWidth * K.Tokens.scale.gallery_lamp
        height: K.Tokens.space.s4

        K.BoxShadow {
            corner: tube.height / 2
            color: root.shownTone
            nearBlur: K.Tokens.focus.near
            nearOpacity: K.Tokens.focus.near_opacity * root.lamp * root.glow * tube.fade
            farBlur: K.Tokens.focus.far
            farOpacity: K.Tokens.focus.far_opacity * root.lamp * root.glow * tube.fade
            visible: root.lamp * root.glow > 0
        }

        Rectangle {
            anchors.fill: parent
            radius: height / 2
            color: K.Look.alpha(tube.fill, tube.fade)
        }
    }
}
