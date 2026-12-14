import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// A picture that never moves what is around it: `kubaos-ui`'s `media::media`. As wide as it is
// given and as tall as `aspect` makes it, down to the 4 px grid, whether or not the picture has
// loaded; until it has, the box holds the placeholder, a block skeleton of the high container.
//
// The picture is `source`, cut to cover the box at `radius`; or the content put in it, laid over
// the placeholder to fill it (a video, a picture that clips itself, fading in over it). A `caption`
// sits under the box and wraps in its width.
Item {
    id: root

    // Width to height: one of `Tokens.aspect`.
    property list<int> aspect: Tokens.aspect.wallpaper
    property url source: ""
    property int radius: Tokens.radius.control
    default property alias content: slot.data
    // A line about the picture under its box, or none.
    property string caption: ""
    // Drawn for a control that can't be used now: the picture and its caption at the disabled
    // opacity, and the placeholder the disabled container.
    property bool dimmed: false

    // Whether `source` has loaded, and covers the placeholder.
    readonly property bool ready: picture.status === Image.Ready

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool captioned: root.caption !== ""
    // With a caption it is a stack of the box and the words; without one the box alone.
    readonly property var probe: root.captioned ? {
        role: "layout",
        axis: "y",
        gap: Tokens.space.s8,
        align: "start"
    } : null

    implicitHeight: box.height + (root.captioned ? Tokens.space.s8 + words.height : 0)

    // The box's height at `width`, down to the 4 px grid: whole device pixels at every scale, and
    // one height for boxes side by side whose widths differ by a device pixel.
    function heightAt(width: real): real {
        const [across, down] = root.aspect;
        return Math.floor(width * down / across / Tokens.rules.grid) * Tokens.rules.grid;
    }

    Item {
        id: box

        readonly property var probe: ({
                role: "component",
                name: "Media",
                variant: "",
                fixed: {
                    width: false,
                    height: false
                }
            })

        width: root.width
        height: root.heightAt(root.width)

        // The placeholder: a block skeleton, the box's own, so it breathes until the picture covers
        // it, then stops.
        K.Skeleton {
            anchors.fill: parent
            bone: "block"
            radius: root.radius
            reported: false
            loading: picture.status === Image.Loading
            visible: !root.ready && !root.dimmed
        }

        Rectangle {
            anchors.fill: parent
            visible: !root.ready && root.dimmed
            radius: root.radius
            color: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_container)
        }

        Image {
            id: picture

            anchors.fill: parent
            visible: false
            source: root.source
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            // Decoded at the size it is shown, in device pixels: crisp, and no larger than it must be.
            sourceSize: Qt.size(Math.ceil(box.width * root.dpr), Math.ceil(box.height * root.dpr))
        }

        // HAZARD: the mask's texture exists from the moment there is a source, not from the moment
        // it has loaded. Made in the same frame as the effect starts drawing, the effect kept an
        // empty mask, and a page that didn't move again showed no picture.
        Rectangle {
            id: corners

            anchors.fill: parent
            radius: root.radius
            visible: false
            layer.enabled: root.source.toString() !== ""
        }

        MultiEffect {
            anchors.fill: parent
            visible: picture.status === Image.Ready
            opacity: root.dimmed ? Tokens.opacity.disabled_content : 1
            source: picture
            maskEnabled: true
            maskSource: corners
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        Item {
            id: slot

            anchors.fill: parent
        }
    }

    K.Text {
        id: words

        y: box.height + Tokens.space.s8
        visible: root.captioned
        room: root.width
        text: root.caption
        style: Tokens.type.small
        color: root.dimmed ? K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content) : Tokens.color.on_surface_variant
    }
}
