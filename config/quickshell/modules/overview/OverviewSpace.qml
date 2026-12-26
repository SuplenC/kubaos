import QtQuick
import KubaOS.Components as K
import "overview.js" as Model

// One workspace's miniature: its card on the shell's glass at its place in the grid, which the
// wallpaper behind the Overview shows through, its line `stroke.thin` of `outline` in place of the
// glass's ring. Its windows ride on it (`OverviewWindow.qml`), drawn by the surface over every
// card.
//
// The screen's shown workspace flies: closed, it is the desktop itself, the screen less the bar's
// band, its card thinned to nothing; as the Overview opens it shrinks into its place over `long`
// while the others grow in from `scale.behind` as they fade in, the nearer ones first. Carried, it
// rides under the pointer; let go, it glides to its new place; in the delete slot it waits there.
Item {
    id: root

    required property string key
    // The surface drawing it, which says where its screen stands in the world.
    required property Item surface
    // What its glass sees through: the Overview's wallpaper.
    required property Item behind

    readonly property var desk: Overview.desk
    readonly property var group: root.desk ? Model.groupOfKey(root.desk, root.key) : null
    readonly property var screen: {
        if (!root.desk)
            return null;
        if (root.group)
            return Model.screenNamed(root.desk, root.group.on);
        const was = Overview.pending?.id === root.key ? Overview.pending : null;
        return was ? Model.screenNamed(root.desk, was.origin) : root.lastScreen;
    }
    property var lastScreen: null
    readonly property var view: root.screen ? Model.viewOf(Overview.views, root.screen.name) : null
    readonly property bool carried: Overview.carry?.kind === "space" && Overview.carry.id === root.key
    readonly property bool waiting: Overview.pending?.kind === "space" && Overview.pending.id === root.key
    readonly property bool binned: Overview.binned?.kind === "space" && Overview.binned.id === root.key
    readonly property bool home: root.group !== null && root.desk.shown[root.group.on] === root.key
    readonly property int rank: root.group ? Model.rankOf(root.desk, root.key) : 3
    readonly property bool refused: root.carried && Overview.carry.target?.kind === "refused"

    // Where its place wants it in the world, `{ x, y, w, h }`.
    readonly property var wanted: {
        if (root.carried)
            return Overview.carriedBox();
        if (root.waiting)
            return Overview.waitingBox();
        const box = Model.worldBox(Overview.views, {
            kind: "space",
            space: root.key
        });
        return box ?? root.lastPlace;
    }
    property var lastPlace: ({
            x: 0,
            y: 0,
            w: 0,
            h: 0
        })

    // The desktop it flies to, the screen less the bar's band, in the world.
    readonly property var desktop: root.view ? {
        x: root.view.at.x,
        y: root.view.at.y + Overview.m.bar,
        w: root.view.size.w,
        h: root.view.size.h - Overview.m.bar
    } : root.wanted

    // How far it has flown back into the desktop, 0 open to 1 closed; only the shown one flies, and
    // reduced motion fades it where it stands instead.
    property real fly: !Overview.open && root.home && !Overview.reduced ? 1 : 0
    // How far it has arrived, 0 gone to 1 in place.
    property real arrive: Overview.open || (root.home && !Overview.reduced) ? 1 : 0

    // Its box as drawn: its glide, flown toward the desktop.
    readonly property var drawn: {
        const at = glider.now;
        const f = root.fly;
        return {
            x: at.x + (root.desktop.x - at.x) * f,
            y: at.y + (root.desktop.y - at.y) * f,
            w: at.w + (root.desktop.w - at.w) * f,
            h: at.h + (root.desktop.h - at.h) * f
        };
    }
    // The scale its desktop is drawn at, from the screen's own size.
    readonly property real zoom: root.screen ? root.drawn.w / root.screen.width : 1
    // How far it is drawn below its own size while loose, as the delete slot shrinks it: its
    // corner, its line and its glass's shadows shrink with the card, as the whole card is scaled,
    // and grow back as it glides out. Fitted into a room or a group's slot, it is drawn smaller
    // with its own corner.
    readonly property var own: root.carried ? Overview.carry.own : root.waiting ? Overview.pending.own : null
    readonly property bool fitted: root.carried && (Overview.carry.target?.kind === "between" || Overview.carry.target?.kind === "plus")
    readonly property real k: root.own && !root.fitted && root.own.w > 0 ? Math.min(1, root.drawn.w / root.own.w) : root.binned ? root.lastK : 1
    property real lastK: 1
    // Held or waiting in the slot, it lies on the slot's red: its glass shows that, not the
    // wallpaper.
    readonly property bool inSlot: root.waiting || root.binned || root.carried && Overview.carry.target?.kind === "bin"

    onKChanged: {
        if (!root.binned)
            root.lastK = root.k;
    }

    // Its card's corner, thinning to the screen's square as it flies.
    readonly property real corner: K.Tokens.radius.control * (1 - root.fly) * root.k
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    onWantedChanged: {
        if (!root.carried && !root.waiting && root.wanted)
            root.lastPlace = root.wanted;
    }
    onScreenChanged: {
        if (root.screen)
            root.lastScreen = root.screen;
    }

    x: root.drawn.x
    y: root.drawn.y
    width: root.drawn.w
    height: root.drawn.h
    // Over the delete slot when carried, waiting or landing; the screen's own desktop over the
    // others.
    z: root.carried || root.waiting || root.binned || Overview.landing?.id === root.key ? 40 : root.home ? 2 : 1
    opacity: (root.binned ? 0 : root.arrive) * (root.refused ? K.Tokens.opacity.locked : 1) * (Overview.pending?.covered && root.waiting ? 0 : 1)
    scale: root.binned ? 0 : K.Tokens.scale.behind + (1 - K.Tokens.scale.behind) * root.arrive
    visible: root.view !== null && root.opacity > 0

    Glider {
        id: glider

        want: root.wanted
    }

    Connections {
        target: Overview

        function onMoving(motion: string, subject: string): void {
            const glide = Overview.glideOf(motion);
            glider.go(glide.duration, glide.curve);
        }
    }

    // Opening: the shown one flies into its place over `long`; reduced, it fades. Closing, it
    // flies back as long.
    Behavior on fly {
        enabled: !Overview.still

        NumberAnimation {
            duration: K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_decel
        }
    }

    // The others arrive over `long` as it opens, each half a `micro` later a place further from
    // the shown one, and leave over `medium` as it closes; reduced, every one fades over `short`.
    Behavior on arrive {
        id: arriving

        enabled: !Overview.still

        SequentialAnimation {
            PauseAnimation {
                duration: Overview.reduced || arriving.targetValue <= 0 || root.home ? K.Tokens.duration.instant : [K.Tokens.duration.instant, K.Tokens.duration.swap_lag, K.Tokens.duration.micro, K.Tokens.duration.micro + K.Tokens.duration.swap_lag][root.rank]
            }

            NumberAnimation {
                duration: Overview.reduced ? K.Tokens.duration.short : arriving.targetValue > 0 ? K.Tokens.duration.long : K.Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Overview.reduced ? K.Tokens.easing.standard : arriving.targetValue > 0 ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.emphasized_accel
            }
        }
    }

    // Deleted from the slot, it shrinks to nothing about its middle as it fades, over `medium`.
    Behavior on scale {
        enabled: root.binned && !Overview.still

        NumberAnimation {
            duration: K.Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_accel
        }
    }

    // As it flies to the screen it becomes the desktop itself: the glass, its line and its shadow
    // thin out with the flight.
    Item {
        width: parent.width / root.k
        height: parent.height / root.k
        opacity: 1 - root.fly

        transform: Scale {
            xScale: root.k
            yScale: root.k
        }

        K.Glass {
            anchors.fill: parent
            radius: Math.round(root.corner / root.k)
            behind: root.inSlot ? null : root.behind
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: root.corner
        color: "transparent"
        border.width: K.Look.thin(root.dpr) * root.k
        border.color: K.Tokens.color.outline
        opacity: 1 - root.fly
    }
}
