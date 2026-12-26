import QtQuick
import KubaOS.Components as K

// A picture to pick: `kubaos-ui`'s `picture::picture_choice`. The picture covers the whole tile,
// edge to edge in its rounded shape (a `Media` box at the control radius, held before the picture
// loads), with no frame round it. Picked, the accent's line burns inside its edge and `mark` shows
// over its top right corner, fading in and out; where the keyboard is, the cold tube takes that
// line's place, since the accent already means picked. Hovered and pressed, the state layer lies
// over the picture, which has no surface to lighten, and under the words on it. The name sits under
// the picture, or over its foot on a dark scrim.
//
// The picture is `source`, or content put in the tile, laid over the placeholder and under the
// name and the chips (a video).
//
// Disabled (`enabled: false`), the picture is at the disabled opacity (its placeholder the
// disabled container), its name and chips dim, the line is off, and it takes no press, hover or
// focus.
Item {
    id: root

    signal activated

    property url source: ""
    property list<int> aspect: Tokens.aspect.wallpaper
    property string name
    // `under` the picture, or `over` its foot.
    property string namePlace: "under"
    property bool picked: false
    // What says it is picked, over the top right corner while it is: a symbol and a word.
    property string markIcon: ""
    property string markText: ""
    // A fact about the picture whatever its state, over the top left corner.
    property string badgeIcon: ""
    property string badgeText: ""
    // Whether the keyboard is on it; Qt's focus by default, or the app's where it owns focus.
    property bool focused: tile.activeFocus
    // Whether a key the app reads holds it down; its own Enter and Space always do.
    property bool pressed: false
    // A state shown whatever the pointer does, `hovered` or `pressed`: the specimen's view of them.
    property alias preview: tile.preview
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    default property alias content: media.content

    readonly property bool over: root.namePlace === "over"
    readonly property bool lit: root.focused && root.enabled
    // How far picked it is, 0 to 1.
    property real checked: root.picked ? 1 : 0
    // How much shows of its foot and its name over it.
    readonly property real footing: root.enabled ? 1 : Tokens.opacity.disabled_content
    // Whether the pointer is over the tile.
    readonly property bool hovered: tile.hovered

    readonly property bool fillWidth: true
    readonly property var probe: ({
            role: "component",
            name: "PictureChoice",
            variant: root.over ? "name-over" : "name-under",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    implicitHeight: tile.height + (root.over ? 0 : Tokens.space.s8 + name.height)

    Behavior on checked {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    K.Pressable {
        id: tile

        width: root.width
        height: media.implicitHeight
        onActivated: root.activated()

        K.Media {
            id: media

            width: tile.width
            source: root.source
            aspect: root.aspect
            radius: Tokens.radius.control
            dimmed: !root.enabled
        }

        K.ControlFace {
            control: tile
            radius: Tokens.radius.control
        }

        // Over a photo the name is always light on a dark foot, whatever the mode: the scrim's
        // colour at the backdrop's opacity, from nothing 40% down the tile.
        Rectangle {
            anchors.fill: parent
            visible: root.over
            radius: Tokens.radius.control
            gradient: Gradient {
                GradientStop {
                    position: 0.4
                    color: K.Look.alpha(Tokens.color.scrim, 0)
                }
                GradientStop {
                    position: 1
                    color: K.Look.alpha(Tokens.color.scrim, Tokens.opacity.backdrop * root.footing)
                }
            }
        }

        K.Text {
            x: Tokens.space.s12
            y: tile.height - Tokens.space.s12 - height
            visible: root.over
            room: tile.width - Tokens.space.s12 * 2
            maximumLines: 1
            text: root.name
            style: Tokens.type.small
            color: K.Look.alpha(Tokens.palette.dark.on_surface, root.footing)
        }

        K.Chip {
            x: Tokens.space.s8
            y: Tokens.space.s8
            visible: root.badgeText !== ""
            icon: root.badgeIcon
            text: root.badgeText
        }

        K.Chip {
            x: tile.width - Tokens.space.s8 - width
            y: Tokens.space.s8
            opacity: root.checked
            visible: opacity > 0 && root.markText !== ""
            kind: "Selected"
            icon: root.markIcon
            text: root.markText
        }

        K.FocusRing {
            shown: root.picked && root.enabled && !root.lit
            controlRadius: Tokens.radius.control
            signs: root.signs
        }

        K.FocusRing {
            shown: root.lit
            tone: "cold"
            hot: true
            pressed: tile.keyDown || root.pressed
            controlRadius: Tokens.radius.control
            signs: root.signs
        }
    }

    K.Text {
        id: name

        y: tile.height + Tokens.space.s8
        visible: !root.over
        room: root.width
        maximumLines: 1
        text: root.name
        style: Tokens.type.small
        color: root.enabled ? K.Look.mix(Tokens.color.on_surface_variant, Tokens.color.on_surface, root.checked) : K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    }
}
