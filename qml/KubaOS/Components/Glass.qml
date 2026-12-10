import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import KubaOS.Components as K

// The glass, drawn under the content its owner lays over it: `kubaos-ui`'s `elevation::glass`.
// `surface` at the glass setting over a blurred, more colourful picture of what is behind it; by
// night a highlight inside its top edge and a ring inside its whole edge, by day the soft hairline
// and no highlight; and the glass's two shadows, left out under it so none shows through.
//
// What is behind it is blurred by whoever can see it. A surface that is a window or a layer of its
// own is left translucent for the compositor, which blurs the desktop under it (Hyprland's
// `decoration:blur` and layer rules). Glass over something in its own window (a dialog over the
// app) blurs that itself: its owner names it as `behind`.
Item {
    id: root

    property int radius: K.Tokens.radius.surface
    // The glass setting, a share up to 1 that a screen sets for every glass on it, held to its
    // floor; under 0, the mode's own.
    property real setting: -1
    // Flush with the screen's edges, as the bar's band lies: an edge of its own would draw a line
    // along the screen's, so it keeps only its shadows.
    property bool flush: false
    // What lies behind it in its own window, which it blurs itself; null where the compositor blurs
    // what is behind the window. It must not hold the glass, which would blur itself.
    property Item behind: null

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool day: K.Tokens.mode === "light"
    readonly property real alpha: K.Look.glassAlpha(root.setting)
    // The corner as drawn: a pill's is half its shorter side.
    readonly property real corner: Math.min(root.radius, root.width / 2, root.height / 2)
    // How far past the glass its shadows reach on every side.
    readonly property real reach: Math.max(K.Tokens.shadow.glass.y + K.Tokens.shadow.glass.blur, K.Tokens.shadow.glass_contact.y + K.Tokens.shadow.glass_contact.blur)

    // The shadows, with the glass's own shape cut out of them.
    Item {
        id: shadows

        x: -root.reach
        y: -root.reach
        width: root.width + 2 * root.reach
        height: root.height + 2 * root.reach
        layer.enabled: true
        layer.effect: MultiEffect {
            maskEnabled: true
            maskInverted: true
            maskSource: cut
        }

        Repeater {
            model: [K.Tokens.shadow.glass, K.Tokens.shadow.glass_contact]

            RectangularShadow {
                required property QtObject modelData

                x: root.reach
                y: root.reach
                width: root.width
                height: root.height
                radius: root.corner
                offset.y: modelData.y
                blur: modelData.blur
                color: K.Look.alpha(K.Tokens.color.shadow, modelData.opacity)
            }
        }
    }

    // The glass's shape in the shadows' box, the part of them left out.
    Item {
        id: cut

        width: shadows.width
        height: shadows.height
        visible: false
        layer.enabled: true

        Rectangle {
            x: root.reach
            y: root.reach
            width: root.width
            height: root.height
            radius: root.corner
        }
    }

    // What is behind, as the glass sees it: blurred `size.glass_blur`, a Gaussian's deviation as
    // CSS's `blur()` takes it, and made `scale.glass_saturate` times as colourful, MultiEffect's
    // saturation being what it adds to 1. MultiEffect's radius, held to the 64 its levels reach,
    // takes two deviations, and its multiplier doubles that: measured against CSS's blur, the two
    // spread a picture alike at every scale.
    // Laid over the glass at no opacity rather than hidden: Qt draws nothing into a hidden source,
    // and the blur would blur nothing.
    ShaderEffectSource {
        id: seen

        anchors.fill: parent
        opacity: 0
        live: true
        sourceItem: root.behind
        // Read again whenever the glass moves or changes size.
        sourceRect: {
            void [root.x, root.y, root.width, root.height];
            return root.behind ? root.mapToItem(root.behind, 0, 0, root.width, root.height) : Qt.rect(0, 0, 0, 0);
        }
    }

    Item {
        id: shape

        anchors.fill: parent
        visible: false
        layer.enabled: true

        Rectangle {
            anchors.fill: parent
            radius: root.corner
        }
    }

    MultiEffect {
        anchors.fill: parent
        visible: root.behind !== null
        source: seen
        blurEnabled: true
        blur: 1
        blurMax: 2 * K.Tokens.size.glass_blur
        blurMultiplier: 1
        saturation: K.Tokens.scale.glass_saturate - 1
        // Held to the glass: padded, the blur would spill past its edge, where the mask doesn't
        // reach.
        autoPaddingEnabled: false
        maskEnabled: true
        maskSource: shape
    }

    Rectangle {
        anchors.fill: parent
        radius: root.corner
        color: K.Look.alpha(K.Tokens.color.surface, root.alpha)
    }

    // The ring, over the fill: a rectangle's own border takes the place of its fill, and the
    // blurred picture would show through the ring without the glass's surface over it.
    Rectangle {
        anchors.fill: parent
        visible: !root.flush
        radius: root.corner
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: root.day ? K.Look.sunken("soft") : K.Look.alpha(K.Tokens.color.on_surface, K.Tokens.opacity.glass_ring)
    }

    // The highlight: the glass's shape less itself moved a device pixel down, so it is a device
    // pixel tall along the top and thins to nothing down the corners' curves.
    Shape {
        id: highlight

        readonly property real r: root.corner
        readonly property real t: K.Look.hairline(root.dpr)

        anchors.fill: parent
        visible: !root.day && !root.flush

        ShapePath {
            fillColor: K.Look.alpha(K.Tokens.color.on_surface, K.Tokens.opacity.glass_highlight)
            strokeColor: "transparent"
            startX: 0
            startY: highlight.r

            PathArc {
                x: highlight.r
                y: 0
                radiusX: highlight.r
                radiusY: highlight.r
            }

            PathLine {
                x: root.width - highlight.r
                y: 0
            }

            PathArc {
                x: root.width
                y: highlight.r
                radiusX: highlight.r
                radiusY: highlight.r
            }

            PathLine {
                x: root.width
                y: highlight.r + highlight.t
            }

            PathArc {
                x: root.width - highlight.r
                y: highlight.t
                radiusX: highlight.r
                radiusY: highlight.r
                direction: PathArc.Counterclockwise
            }

            PathLine {
                x: highlight.r
                y: highlight.t
            }

            PathArc {
                x: 0
                y: highlight.r + highlight.t
                radiusX: highlight.r
                radiusY: highlight.r
                direction: PathArc.Counterclockwise
            }

            PathLine {
                x: 0
                y: highlight.r
            }
        }
    }
}
