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
    // along the screen's, so it keeps only its shadows, and a corner would show the desktop in the
    // screen's own.
    property bool flush: false
    // Lifted off what it lay on, carried: it casts `shadow.lifted` in place of the glass's two
    // layers.
    property bool lifted: false
    // What lies behind it in its own window, which it blurs itself; null where the compositor blurs
    // what is behind the window. It must not hold the glass, which would blur itself.
    property Item behind: null
    // What `behind` lies on, which the glass sees under it: the glass of the card or window it is
    // drawn on, taken whole. The desktop the compositor shows through that glass is left out, a few
    // points of tint once the glass's own surface lies over it.
    property color under: K.Tokens.color.surface
    // What lies over all of `behind` but under the glass, which the glass sees `behind` through: a
    // dialog's scrim. Transparent for none.
    property color dim: "transparent"

    // How far it has come up out of `from`, the fill of the control that turns to it as it opens (a
    // select grown into its list), 0 to 1.
    property real risen: 1
    property color from: "transparent"
    // The colour roles it draws in, by their names, over the tokens' own: a picture of a desktop in
    // its own wallpaper's scheme (the wallpaper picker's). Empty, the tokens'.
    property var scheme: ({})
    readonly property color surface: root.scheme.surface ?? K.Tokens.color.surface
    readonly property color surfaceInk: root.scheme.on_surface ?? K.Tokens.color.on_surface

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool day: K.Tokens.mode === "light"
    readonly property real alpha: K.Look.glassAlpha(root.setting)
    // The corner as drawn: a pill's is half its shorter side.
    readonly property real corner: root.flush ? 0 : Math.min(root.radius, root.width / 2, root.height / 2)

    // `t` of the way from `a` to `b`, each counting as much as it covers.
    function blended(a: color, b: color, t: real): color {
        const alpha = a.a + (b.a - a.a) * t;
        if (alpha <= 0)
            return "transparent";
        const blend = K.Look.mix(a, b, b.a * t / alpha);
        blend.a = alpha;
        return blend;
    }

    // The shadows, the glass's own shape left out of them.
    BoxShadow {
        opacity: root.risen
        corner: root.corner
        nearY: root.lifted ? 0 : K.Tokens.shadow.glass_contact.y
        nearBlur: root.lifted ? 0 : K.Tokens.shadow.glass_contact.blur
        nearOpacity: root.lifted ? 0 : K.Tokens.shadow.glass_contact.opacity
        farY: root.lifted ? K.Tokens.shadow.lifted.y : K.Tokens.shadow.glass.y
        farBlur: root.lifted ? K.Tokens.shadow.lifted.blur : K.Tokens.shadow.glass.blur
        farOpacity: root.lifted ? K.Tokens.shadow.lifted.opacity : K.Tokens.shadow.glass.opacity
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
    }

    // Where the glass is over `behind`. What moves it is often a part it sits in, whose place is no
    // binding here, so it is read again round each frame: before it, so the glass never trails what
    // it lies in, and after it, for a layout the frame itself settled.
    function readPlace(): void {
        const at = root.mapToItem(root.behind, 0, 0, root.width, root.height);
        if (at !== seen.sourceRect)
            seen.sourceRect = at;
    }

    Connections {
        target: root.behind && root.visible ? root.Window.window : null

        function onAfterAnimating(): void {
            root.readPlace();
        }

        function onFrameSwapped(): void {
            root.readPlace();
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

    // The picture of `behind` holds only what it draws, clear wherever it draws nothing; laid over
    // what it lies on, it hides what is under the glass, as the glass's blur must. Without it, the
    // words under the glass would show through it sharp, between their own blurred copies.
    Rectangle {
        anchors.fill: parent
        visible: root.behind !== null
        radius: root.corner
        color: root.under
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
        maskThresholdMin: 0.5
        maskSpreadAtMin: 1
    }

    // What lies over `behind` between it and the glass, a dialog's scrim, which the glass sees
    // through. One colour laid evenly over a picture and then blurred is the blurred picture under
    // it, so it goes over the blur.
    Rectangle {
        anchors.fill: parent
        visible: root.behind !== null && root.dim.a > 0
        radius: root.corner
        color: root.dim
    }

    // The surface, and its ring laid over it.
    Rectangle {
        readonly property color ring: root.day ? K.Look.sunken("soft") : K.Look.alpha(root.surfaceInk, K.Tokens.opacity.glass_ring)

        anchors.fill: parent
        radius: root.corner
        color: root.blended(root.from, K.Look.alpha(root.surface, root.alpha), root.risen)
        border.width: root.flush ? 0 : K.Look.hairline(root.dpr)
        border.color: K.Look.over(K.Look.alpha(ring, root.risen), color)
    }

    // The highlight: the glass's shape less itself moved a device pixel down, so it is a device
    // pixel tall along the top and thins to nothing down the corners' curves.
    Shape {
        id: highlight

        readonly property real r: root.corner
        readonly property real t: K.Look.hairline(root.dpr)

        anchors.fill: parent
        visible: !root.day && !root.flush
        opacity: root.risen

        ShapePath {
            fillColor: K.Look.alpha(root.surfaceInk, K.Tokens.opacity.glass_highlight)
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
