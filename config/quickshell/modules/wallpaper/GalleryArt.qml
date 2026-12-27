import QtQuick
import Quickshell.Widgets
import KubaOS.Components as K
import qs.components
import "gallery.js" as Gallery

// One picture on the wallpaper picker's wall (`docs/design/components/wallpaper-picker.md`): its
// frame, the `Lock` template at the screen's size scaled into it, so nothing is laid over a frame
// and every frame is exact; and under it the placard, shown while it is the one in front of you.
// The one in front is at full size with the ladder's top shadow; the others stand back to
// `scale.behind` at `opacity.subdued`. Stepping out takes its corner and shadow as the room grows
// round it (`out`, `zoom`). An empty folder hangs one frame holding an `EmptyState`.
//
// The frame's `Lock` is made only while `live`: the picker keeps the ones near the front.
Item {
    id: root

    // The picture, or "" for an empty folder's frame.
    property string path: ""
    required property int index
    property int count: 0
    // The folder's name on its floor, and where its pictures go.
    property string folderName: ""
    property string folderDir: ""
    property bool front: false
    // How far its city stands ahead of its sky along the wall, -1 to 1.
    property real aside: 0
    property bool live: false
    // The roles the frame draws in (`Lock.scheme`).
    property var scheme: ({})
    // Its depth, as `Wallpapers.depthOf` gives it.
    property var depth: ({
            made: false,
            flat: false,
            cutout: "",
            plate: "",
            tint: ""
        })
    property bool applied: false
    property bool video: false
    // The still the frame draws: the picture, or a video's poster.
    property string still: ""
    // The time and the words the clock draws, the picker's.
    property var clock: ({})
    // The desktop's windows, as `Stills` took them as the gallery opened
    // (`WallpaperPicker.windows`).
    property var windows: []
    // The one capture of each of them every frame draws (`WallpaperPicker`'s bare `WindowStills`).
    property Item captures: null
    // How far the gallery has stepped out to the picture in front of you, and the room's growth.
    property real out: 0
    property real zoom: 1
    property real screenWidth: 0
    property real screenHeight: 0
    readonly property real share: K.Tokens.scale.gallery_picture
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool empty: root.path === ""
    // The template, while it is made.
    readonly property K.Lock lock: lockLoader.item
    // The phase a new frame's template starts in, the picker's view.
    property string phase: "picture"
    // Its picture pushed in, in the Picture view: the one in front, eased as the wall steps.
    property real push: root.front && !K.Motion.reduced ? 1 : 0

    signal clicked
    signal depthToggled
    // Its template has gone: a move it played ends with it.
    signal lockGone

    width: root.screenWidth * root.share
    height: root.screenHeight * root.share

    Behavior on push {
        NumberAnimation {
            duration: K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_decel
        }
    }

    Behavior on aside {
        enabled: !K.Motion.reduced

        NumberAnimation {
            duration: K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.spring
        }
    }

    Item {
        id: frame

        width: root.width
        height: root.height
        scale: root.front ? 1 : K.Tokens.scale.behind
        opacity: root.front ? 1 : K.Tokens.opacity.subdued

        // The surface's corner, going as the frame steps out to the screen and undone by the zoom
        // the wall is drawn at, so it is the surface's on the screen.
        // design-allow(radius): the surface's role, eased out with the step and the zoom
        readonly property real radius: K.Tokens.radius.surface * (1 - root.out) / root.zoom
        readonly property int step: root.front ? 4 : 1

        Behavior on scale {
            enabled: !K.Motion.reduced

            NumberAnimation {
                duration: K.Tokens.duration.long
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.emphasized_decel
            }
        }

        Behavior on opacity {
            NumberAnimation {
                duration: K.Tokens.duration.long
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        K.BoxShadow {
            visible: !root.empty
            corner: frame.radius
            opaque: true
            farY: K.Tokens.elevation.ambient.y + frame.step * K.Tokens.elevation.ambient.y_step
            farBlur: K.Tokens.elevation.ambient.blur + frame.step * K.Tokens.elevation.ambient.blur_step
            farOpacity: K.Tokens.elevation.ambient.opacity * (1 - root.out)
        }

        // The picture's lock laid out and drawn at the screen's size, then scaled into the frame as
        // one texture, sampled smoothly: its words and hairlines are drawn on the screen's own
        // pixels, so they hold at any scale the wall or the full screen puts them at.
        ClippingRectangle {
            width: root.screenWidth
            height: root.screenHeight
            transformOrigin: Item.TopLeft
            scale: root.share
            // The frame's corner, at the screen's size it is drawn at.
            radius: frame.radius / root.share
            color: root.empty ? "transparent" : K.Tokens.color.surface_container
            visible: !root.empty
            layer.enabled: lockLoader.active
            layer.smooth: true
            layer.mipmap: true

            Loader {
                id: lockLoader

                active: root.live && !root.empty
                sourceComponent: K.Lock {
                    id: pictured

                    width: root.screenWidth
                    height: root.screenHeight
                    scaled: true
                    scheme: root.scheme
                    picture: root.still !== "" ? `file://${root.still}` : ""
                    cutout: root.depth.cutout !== "" ? `file://${root.depth.cutout}` : ""
                    plate: root.depth.plate !== "" ? `file://${root.depth.plate}` : ""
                    depth: !root.depth.flat
                    givenTint: root.depth.tint
                    picturePush: root.push
                    // Its city a step ahead of its sky the farther it is along the wall, in its
                    // own pixels.
                    cityLead: root.aside * (root.depth.flat ? 0 : 1) * K.Tokens.space.s24 / root.share
                    time: root.clock.time ?? ""
                    twelve: root.clock.twelve ?? false
                    place: root.clock.place ?? ""
                    date: root.clock.date ?? ""
                    kanji: root.clock.kanji ?? ""
                    barDate: root.clock.barDate ?? ""
                    barDay: root.clock.barDay ?? ""
                    whole: root.clock.whole ?? ""
                    weatherSymbol: root.clock.weatherSymbol ?? ""
                    temperature: root.clock.temperature ?? ""
                    periods: root.clock.periods ?? []
                    Component.onCompleted: phase = root.phase
                    Component.onDestruction: root.lockGone()

                    // The desktop's windows on its own glass over its own picture, each fading
                    // in over `slow` as its capture lands; the desktop the gallery opened from has
                    // them from its first frame, as the live desktop stepping back into it did.
                    // Made only while the desktop view shows them or is stepped to or from.
                    Loader {
                        anchors.fill: parent
                        active: pictured.n.windows > 0

                        sourceComponent: WindowStills {
                            windows: root.windows
                            captures: root.captures
                            behind: pictured.backdrop
                            arrival: root.applied ? 0 : K.Tokens.duration.slow
                        }
                    }
                }
            }
        }

        // An empty folder's frame: the sunken edge round an EmptyState naming its folder.
        Rectangle {
            anchors.fill: parent
            visible: root.empty
            radius: frame.radius
            color: "transparent"
            border.width: K.Look.hairline(root.dpr)
            border.color: K.Look.alpha(K.Tokens.color.outline_variant, K.Tokens.opacity.outline_soft)

            K.EmptyState {
                anchors.centerIn: parent
                width: parent.width
                icon: "wallpaper"
                title: "Nothing here yet"
                body: `Drop pictures or videos in ${root.folderDir}.`
            }
        }

        TapHandler {
            onTapped: root.clicked()
        }
    }

    // The placard: what it is at its start, its depth at its end, `space.s24` under the frame.
    Item {
        id: placard

        y: root.height + K.Tokens.space.s24
        width: root.width
        height: Math.max(words.height, depthRow.height)
        visible: opacity > 0 && !root.empty
        opacity: root.front ? 1 : 0

        Behavior on opacity {
            NumberAnimation {
                duration: K.Tokens.duration.long
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        K.Stack {
            id: words

            y: placard.height - words.height
            width: placard.width - depthRow.width - K.Tokens.space.s24
            gap: K.Tokens.space.s4

            K.Row {
                gap: K.Tokens.space.s8
                align: "centre"

                K.Text {
                    text: "壁紙"
                    style: K.Tokens.type.accent
                    color: K.Tokens.color.cold
                }

                K.Text {
                    text: Gallery.kicker(root.folderName, root.index, root.count)
                    style: K.Tokens.type.label_number
                    color: K.Tokens.color.on_surface_variant
                }
            }

            K.Text {
                text: Gallery.nameOf(root.path)
                style: K.Tokens.type.title
                maximumLines: 1
                room: words.width
            }

            K.Row {
                gap: K.Tokens.space.s8
                align: "centre"

                Repeater {
                    model: Gallery.chips(root.applied, root.video, root.depth.made || root.depth.flat, root.depth.flat, K.Motion.reduced)

                    K.Chip {
                        required property var modelData

                        text: modelData.text
                        kind: modelData.kind
                        icon: modelData.icon
                    }
                }
            }
        }

        K.Row {
            id: depthRow

            x: placard.width - depthRow.width
            y: placard.height - depthRow.height
            gap: K.Tokens.space.s12
            align: "centre"

            K.Switch {
                id: depthSwitch

                checked: root.depth.made && !root.depth.flat
                // Turned off, it can be turned on again whatever is left of its cut-out.
                enabled: root.depth.made || root.depth.flat
                // Qt keeps a Tab stop on the control holding the keys: it goes once the gallery has
                // them.
                activeFocusOnTab: root.front || depthSwitch.activeFocus
                onToggled: root.depthToggled()

                K.Tooltip {
                    title: "Depth"
                    combination: "D"
                    shown: depthSwitch.hovered || depthSwitch.focused
                }
            }

            K.Stack {
                gap: K.Tokens.space.s4

                K.Text {
                    text: "Depth"
                    style: K.Tokens.type.body_strong
                }

                K.Text {
                    text: Gallery.depthWords(root.depth.made || root.depth.flat, root.depth.flat)
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                }
            }
        }
    }
}
