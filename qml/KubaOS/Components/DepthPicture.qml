import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// A wallpaper with its depth, the size of its box: the picture; its plate, the picture with the
// city painted out a little past its outline; and its city, the picture drawn through the cut-out's
// alpha, so with nothing pushed the three are the picture exactly. Pushed in, the city grows more
// than the sky and comes off it, all of it round the middle of the bottom edge, where the city
// stands, so its roofs only ever grow over the sky.
//
// What is put in it stands between the plate and the city: the lock's clock, behind the roofs.
// Its owner may blur the picture and its city alike and dim them, as the awake lock does, the dim
// laid over the picture and under what stands between, the city darkened by as much.
//
// A picture with no cut-out, or one whose can't be read, is drawn flat: the picture alone, pushed
// in as it is. One with a cut-out and no plate, as the cut-outs made of your own pictures are, has
// its city in front of what stands between, pushed in with the picture rather than off it, since
// nothing would fill what it uncovered.
Item {
    id: root

    property url picture: ""
    // The city's cut-out, of which only the alpha is drawn, and the plate behind it, both the
    // picture's shape.
    property url cutout: ""
    property url plate: ""
    // How far it is pushed in, 0 the picture at 1:1 to 1. Whoever holds it moves it; reduce motion
    // holds it at 1:1.
    property real push: 0
    // How far the picture grows pushed all the way in, `scale.push` unless its owner's settings say
    // otherwise; over its plate the city grows by as much again (`scale.near` at the token's).
    property real pushedIn: Tokens.scale.push
    // Whether the city stands off the sky. Turned off, it settles onto it over `long`.
    property bool depth: true
    // How far the city stands ahead of its sky, as the picture slides past.
    property real cityLead: 0
    // How far the picture and its city are blurred, in logical pixels: a Gaussian's deviation, as
    // CSS's `blur()` takes it.
    property real blur: 0
    // How far the dim over the picture has come, 0 to 1: `scrim` at `opacity.panel_scrim`, and the
    // city's brightness lowered by as much, since `scrim` is black.
    property real dim: 0
    // Whether it says what it is to a geometry dump: a template drawing its layers (the Lock's)
    // reports its own parts instead.
    property bool probed: true
    // What stands between the plate and the city.
    default property alias between: between.data
    // The city as it stands in front, the box's size: what a part drawn over it all takes the city
    // out of, so it stays behind the roofs.
    readonly property alias front: front

    // Whether the picture has loaded.
    readonly property bool ready: photo.shows
    // Whether it has a city: a cut-out that reads, depth on or off.
    readonly property bool layered: root.cutout.toString() !== "" && alpha.status !== Image.Error
    // Whether a plate stands behind the city, to fill what it uncovers as it comes off the sky.
    readonly property bool plated: root.layered && root.plate.toString() !== "" && band.status !== Image.Error
    // How far the city stands off the sky, 0 flat on it to 1.
    property real standing: root.depth && root.plated ? 1 : 0
    // Whether the city is drawn: with depth on, and while it is still settling onto the sky.
    readonly property bool cityShown: root.depth && root.layered || root.standing > 0
    readonly property real shownPush: K.Motion.reduced ? 0 : root.push
    readonly property real pushed: 1 + (root.pushedIn - 1) * root.shownPush
    readonly property real neared: root.pushed + (root.pushedIn - 1) * (Tokens.scale.near - Tokens.scale.push) / (Tokens.scale.push - 1) * root.shownPush * root.standing
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: !root.probed ? null : ({
            role: "component",
            name: "DepthPicture",
            variant: [root.layered ? "" : "flat", root.depth ? "" : "off"].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: false
            }
        })

    clip: true

    // Browsed onto from `side` (1 its end, -1 its start), the city starts ahead of its sky and
    // catches up as the picture lands.
    function slidePast(side: int): void {
        slide.stop();
        if (K.Motion.reduced || root.standing === 0) {
            root.cityLead = 0;
            return;
        }
        slide.from = side * Tokens.space.s24;
        slide.start();
    }

    // How much of `image` the box shows across and down, laid as `cover` lays it.
    function share(image: Image): point {
        const wide = image.implicitWidth * root.height;
        const tall = image.implicitHeight * root.width;
        return wide > 0 && tall > 0 ? Qt.point(Math.min(1, tall / wide), Math.min(1, wide / tall)) : Qt.point(1, 1);
    }

    Behavior on standing {
        enabled: !K.Motion.reduced

        NumberAnimation {
            duration: Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_decel
        }
    }

    NumberAnimation {
        id: slide

        target: root
        property: "cityLead"
        to: 0
        duration: Tokens.duration.long
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.spring
    }

    // Each is decoded at the size it is shown at 1:1, in device pixels, as the desktop decodes its
    // wallpaper, so the swap between the two shows nothing.
    component Cover: Image {
        id: cover

        // The picture it last had in. Decoded again at a new size or a new screen's scale, it
        // keeps showing it and saying so: a status that fell back for a moment would let go of
        // what is drawn on it, and on a new scale that happens while Qt is still telling each
        // item of it, which then reaches one already gone.
        property string had: ""
        readonly property bool shows: cover.status === Image.Ready || cover.status === Image.Loading && cover.had === cover.source.toString()

        anchors.fill: parent
        asynchronous: true
        retainWhileLoading: true
        fillMode: Image.PreserveAspectCrop
        sourceSize: Qt.size(Math.ceil(root.width * root.dpr), Math.ceil(root.height * root.dpr))
        transformOrigin: Item.Bottom
        scale: root.pushed
        onStatusChanged: {
            if (cover.status === Image.Ready)
                cover.had = cover.source.toString();
        }
    }

    // The picture and its plate, blurred together so the plate's band stays the picture's.
    Item {
        id: sky

        anchors.fill: parent
        layer.enabled: root.blur > 0
        layer.effect: Blurred {
            radius: root.blur
        }

        Cover {
            id: photo

            source: root.picture
        }

        Cover {
            id: band

            source: root.plate
            opacity: root.shownPush * root.standing
            visible: opacity > 0 && root.ready
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: root.dim > 0
        color: K.Look.alpha(Tokens.color.scrim, Tokens.opacity.panel_scrim * root.dim)
    }

    Item {
        id: between

        anchors.fill: parent
    }

    Cover {
        id: alpha

        source: root.cutout
        visible: false
    }

    Item {
        id: front

        anchors.fill: parent
        visible: root.cityShown && root.ready && alpha.shows

        ShaderEffect {
            readonly property var picture: photo
            readonly property var cutout: alpha
            readonly property point pictureShare: root.share(photo)
            readonly property point cutoutShare: root.share(alpha)
            readonly property real brightness: 1 - Tokens.opacity.panel_scrim * root.dim

            x: root.cityLead
            width: root.width
            height: root.height
            transformOrigin: Item.Bottom
            scale: root.neared
            fragmentShader: "shaders/city.frag.qsb"
            // Blurred before it is pushed in, so by less, to blur as far as the picture under it.
            layer.enabled: root.blur > 0
            layer.effect: Blurred {
                radius: root.blur / root.neared
            }
        }
    }

    // A blur of `radius` logical pixels, a Gaussian's deviation as CSS's `blur()` takes it, as near
    // as MultiEffect comes to it (`blurs.js`), its edges held so a blurred picture still reaches
    // the box's.
    component Blurred: MultiEffect {
        property real radius: 0

        blurEnabled: true
        blur: 1
        blurMax: K.Blurs.maxFor(radius)
        blurMultiplier: 1
        autoPaddingEnabled: false
    }
}
