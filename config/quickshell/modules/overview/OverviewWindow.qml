import QtQuick
import Quickshell.Widgets
import KubaOS.Components as K
import qs.services
import qs.components
import "overview.js" as Model

// One window, seen from above: its still (`components/WindowStill.qml`), from the handle the set
// of the whole desk holds (`Stills.everywhere`), taken as it first stands on this screen, at its
// tile on its workspace's miniature, its corner a window's at the scale it is drawn at. Carried, it
// rides under the pointer or sits where its target would put it; let go, it glides to its new
// tile; in the delete slot it waits there. Its workspace's focused window has the lit tube on its
// edge.
Item {
    id: root

    required property string address
    // The surface drawing it: its miniatures, and where its screen stands in the world.
    required property Item surface

    readonly property var desk: Overview.desk
    readonly property var window: root.desk?.windows[root.address] ?? null
    readonly property Item space: root.window ? root.surface.miniOf(root.window.space) : null
    readonly property bool carried: Overview.carry?.kind === "window" && Overview.carry.id === root.address
    readonly property bool waiting: Overview.pending?.kind === "window" && Overview.pending.id === root.address
    readonly property bool binned: Overview.binned?.kind === "window" && Overview.binned.id === root.address
    readonly property bool loose: root.carried || root.waiting || root.binned
    readonly property bool refused: root.carried && Overview.carry.target?.kind === "refused"
    readonly property bool focused: !root.loose && root.window !== null && root.desk.spaces[root.window.space]?.focused === root.address

    // Its tile on its workspace's desktop, which glides there on its own.
    Glider {
        id: tile

        want: (root.window ? Overview.tiles[root.window.space]?.[root.address] : null) ?? root.window?.rect ?? ({
                x: 0,
                y: 0,
                w: 0,
                h: 0
            })
    }

    // Its box in the world: on its miniature, or held loose.
    readonly property var attached: {
        const on = root.space;
        if (!on)
            return null;
        const t = tile.now;
        const s = on.zoom;
        return {
            x: on.drawn.x + t.x * s,
            y: on.drawn.y + t.y * s,
            w: t.w * s,
            h: t.h * s
        };
    }
    readonly property var looseBox: root.carried ? Overview.carriedBox() : root.waiting ? Overview.waitingBox() : null

    Glider {
        id: place

        want: root.loose ? (root.looseBox ?? root.last.box) : (root.attached ?? root.last.box)
    }

    // The last box it was drawn in, where it stays while it has no box of its own to glide to. Kept
    // inside an object no binding watches, so drawing it there never asks for it again.
    readonly property var last: ({
            box: {
                x: 0,
                y: 0,
                w: 0,
                h: 0
            }
        })
    readonly property var drawn: place.now
    // The scale it is drawn at: its miniature's while it rides on it, its loose box's while carried
    // or waiting, each measured against the box it glides to, so it turns from one to the other as
    // it glides; the last of those while it shrinks out of the slot.
    readonly property real zoom: {
        const d = root.drawn.w;
        if (root.loose) {
            const box = root.looseBox;
            return box && box.w > 0 ? d * box.s / box.w : root.lastZoom;
        }
        const t = tile.now.w;
        return root.space && t > 0 ? d / t : root.lastZoom;
    }
    property real lastZoom: 1

    onZoomChanged: root.lastZoom = root.zoom
    readonly property real fly: root.loose ? 0 : root.space?.fly ?? 0
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Whether it has stood on this surface's screen: only then is its picture taken here.
    property bool seen: false
    readonly property bool onScreen: {
        const v = root.surface.view;
        if (!v)
            return false;
        const d = root.drawn;
        return d.x < v.at.x + v.size.w && d.x + d.w > v.at.x && d.y < v.at.y + v.size.h && d.y + d.h > v.at.y;
    }

    onOnScreenChanged: {
        if (root.onScreen)
            root.seen = true;
    }
    onDrawnChanged: {
        if (root.drawn.w > 0)
            root.last.box = root.drawn;
    }
    Component.onCompleted: root.seen = root.onScreen

    Connections {
        target: Overview

        function onMoving(motion: string, subject: string): void {
            const glide = Overview.glideOf(motion);
            if (subject === root.address)
                place.go(glide.duration, glide.curve);
            else
                tile.go(glide.duration, glide.curve);
        }
    }

    x: root.drawn.x
    y: root.drawn.y
    width: root.drawn.w
    height: root.drawn.h
    // Over everything when loose or landing; else on its miniature, a floating one over the tiles.
    z: root.loose || Overview.landing?.id === root.address ? 500 : (root.space?.z ?? 1) * 10 + (root.window?.floating ? 2 : 1)
    opacity: root.binned ? 0 : (root.loose ? 1 : root.space?.opacity ?? 0) * (root.refused ? K.Tokens.opacity.locked : 1) * (Overview.pending?.covered && root.waiting ? 0 : 1)
    visible: root.window !== null && root.opacity > 0 && root.width > 0

    // Deleted from the slot, it shrinks to nothing about its middle as it fades, over `medium`.
    transform: Scale {
        origin.x: root.width / 2
        origin.y: root.height / 2
        xScale: root.binned ? 0 : 1
        yScale: root.binned ? 0 : 1

        Behavior on xScale {
            NumberAnimation {
                duration: K.Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.emphasized_accel
            }
        }

        Behavior on yScale {
            NumberAnimation {
                duration: K.Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.emphasized_accel
            }
        }
    }

    Behavior on opacity {
        enabled: root.binned

        NumberAnimation {
            duration: K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_accel
        }
    }

    // The corner a miniature at the scale it is drawn at gives a window: the miniature's own less
    // the windows' `size.gap` at that scale, never less than a window's on the desktop.
    readonly property real corner: Math.max(K.Tokens.radius.surface * root.zoom, K.Tokens.radius.control * (1 - root.fly) - K.Tokens.size.gap * root.zoom)

    // Whether it is cut to its miniature's card, as it is while it rides on it.
    readonly property bool cut: !root.loose && Overview.landing?.id !== root.address && root.space !== null

    // Off its card, its shadow, which nothing cuts: lifted while carried or waiting, a window's
    // glass shadow as it lands.
    K.Shadowed {
        anchors.fill: parent
        visible: !root.cut
        cast: root.loose ? "lifted" : "glass"
        corner: root.corner
        opaque: true
    }

    // Its card, in its own coordinates, with the card's corner; loose, its own box and corner.
    ClippingRectangle {
        id: card

        x: root.cut ? root.space.x - root.x : 0
        y: root.cut ? root.space.y - root.y : 0
        width: root.cut ? root.space.width : root.width
        height: root.cut ? root.space.height : root.height
        radius: root.cut ? root.space.corner : root.corner
        color: "transparent"

        Item {
            x: -card.x
            y: -card.y
            width: root.width
            height: root.height

            // A window's glass shadow, cut with it where the card ends.
            K.Shadowed {
                anchors.fill: parent
                visible: root.cut
                corner: root.corner
                opaque: true
            }

            // Its own surface under the picture, until the picture comes.
            Rectangle {
                anchors.fill: parent
                radius: root.corner
                color: K.Tokens.color.surface
            }

            Loader {
                anchors.fill: parent
                active: root.seen && Overview.drawn

                sourceComponent: WindowStill {
                    radius: root.corner
                    toplevel: Stills.toplevelOf(root.address)
                }
            }

            // The focused window's lit tube on its edge, as the desktop draws the active window's,
            // at the window's own scale, never under a device pixel: `primary_core` by night,
            // `primary` by day.
            Rectangle {
                anchors.fill: parent
                visible: root.focused
                radius: root.corner
                color: "transparent"
                border.width: K.Look.stroke(K.Tokens.focus.tube * root.zoom, root.dpr)
                border.color: K.Tokens.mode === "light" ? K.Tokens.color.primary : K.Tokens.color.primary_core
            }
        }
    }

    // Carried, the lit line round it, which gives way to the slot's red in the slot.
    K.FocusRing {
        shown: root.carried && Overview.carry.target?.kind !== "bin"
        tone: "accent"
        controlRadius: Math.round(root.corner)
    }
}
