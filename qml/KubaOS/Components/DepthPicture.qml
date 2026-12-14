import QtQuick
import KubaOS.Components as K

// A wallpaper with its depth, the size of its box: the picture; its plate, the picture with the
// city painted out a little past its outline; and its city, the picture drawn through the cut-out's
// alpha, so with nothing pushed the three are the picture exactly. Pushed in, the city grows more
// than the sky and comes off it, all of it round the middle of the bottom edge, where the city
// stands, so its roofs only ever grow over the sky.
//
// What is put in it stands between the plate and the city: the lock's clock, behind the roofs.
//
// A picture with no cut-out or no plate, or one whose can't be read, is drawn flat: the picture
// alone, pushed in as it is.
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
    // Whether the city stands off the sky. Turned off, it settles onto it over `long`.
    property bool depth: true
    // How far the city stands ahead of its sky, as the picture slides past.
    property real cityLead: 0
    // What stands between the plate and the city.
    default property alias between: between.data

    // Whether the picture has loaded.
    readonly property bool ready: photo.status === Image.Ready
    readonly property bool layered: root.cutout.toString() !== "" && root.plate.toString() !== "" && alpha.status !== Image.Error && band.status !== Image.Error
    // How far the city stands off the sky, 0 flat on it to 1.
    property real standing: root.depth && root.layered ? 1 : 0
    readonly property real shownPush: K.Motion.reduced ? 0 : root.push
    readonly property real pushed: 1 + (Tokens.scale.push - 1) * root.shownPush
    readonly property real neared: root.pushed + (Tokens.scale.near - Tokens.scale.push) * root.shownPush * root.standing
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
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
        anchors.fill: parent
        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        sourceSize: Qt.size(Math.ceil(root.width * root.dpr), Math.ceil(root.height * root.dpr))
        transformOrigin: Item.Bottom
        scale: root.pushed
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

    Item {
        id: between

        anchors.fill: parent
    }

    Cover {
        id: alpha

        source: root.cutout
        visible: false
    }

    ShaderEffect {
        readonly property var picture: photo
        readonly property var cutout: alpha
        readonly property point pictureShare: root.share(photo)
        readonly property point cutoutShare: root.share(alpha)

        x: root.cityLead
        width: root.width
        height: root.height
        visible: root.standing > 0 && root.ready && alpha.status === Image.Ready
        transformOrigin: Item.Bottom
        scale: root.neared
        fragmentShader: "shaders/city.frag.qsb"
    }
}
