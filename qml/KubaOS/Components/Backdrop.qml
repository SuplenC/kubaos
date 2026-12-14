import QtQuick
import KubaOS.Components as K

// A full-screen moment: a picture, a scrim over it and one thing in its middle on whole device
// pixels, the odd one after it. `kubaos-ui`'s `layout::backdrop`, a template
// (`docs/design/components/backdrop.md`).
//
// The scrim is one of three. `band`, behind words: `surface` at `opacity.backdrop` across the
// screen, solid behind the thing and fading to nothing over the `space.s64` above and below it.
// `dim`, behind a dialog or a panel: a `Scrim`, which the dialog lies in as it does anywhere.
// `glass`, behind a flow of questions: nothing, and the thing fills a card of the shell's glass over
// the picture, blurred.
//
// Opening, behind words or glass, the picture and its scrim fade in over `scene` on
// `emphasized_decel` as the thing fades in and rises `space.s24` into place; closing, all of it
// fades over `scene` on `emphasized_accel` as the thing rises `space.s24` on, and `showing` turns
// false once it has gone. A dialog keeps its own times. With reduce motion it fades, capped at
// `short`, with no rise.
//
// Where the screen is shorter than the words and `space.s32` above and below them, the parts in a
// `GivesWay` go, one after another, until it isn't.
Item {
    id: root

    // The one thing in the middle.
    default property Item thing
    // `band`, `dim` or `glass`.
    property string scrim: "band"
    // Its picture, covering the screen and fading in over `slow` once it has loaded; none for a
    // prompt over the desktop.
    property url picture
    // `surface_container_lowest` under the picture, but not behind a dialog, which lies over the
    // desktop. Off where this backdrop hands over to one under it, which shows as the picture fades.
    property bool base: root.scrim !== "dim"
    // What a prompt lies over in its own window, the desktop in a picture of one, which its dialog's
    // glass blurs; null where the backdrop is a layer of its own, which the compositor blurs behind.
    property Item behind: null
    // How far the picture has come toward you: 0 at 1:1, 1 grown to `scale.push` round the middle
    // of its bottom edge.
    property real push: 0
    // How dark the picture has gone: 0 as it is, 1 all `surface_container_lowest`.
    property real dark: 0
    // Whether it is there; false lifts it off what is under it.
    property bool open: true
    // Already there when it is made, with nothing to arrive: a picture of a backdrop.
    property bool still: false
    // Whether it is on screen, arriving, open or lifting: what its window's `visible` follows.
    readonly property bool showing: root.dims ? dim.showing : root.open || root.shown > 0

    readonly property bool dims: root.scrim === "dim"
    readonly property bool glazed: root.scrim === "glass"
    // How far it has come in, 0 to 1.
    property real shown: root.still ? 1 : 0
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // How far under its place the thing is, over it as it lifts, on whole device pixels.
    readonly property real rise: K.Motion.reduced ? 0 : K.Look.snap((root.open ? 1 : -1) * (1 - root.shown) * K.Tokens.space.s24, root.dpr)
    // Where the questions' glass stands: `space.s32` in from the screen's top and sides,
    // `space.s16` where it is under two columns wide, and `space.s12` off its foot, no wider than a
    // rail and two columns with `space.s40` beside each.
    readonly property int margin: root.width >= 2 * K.Tokens.size.column ? K.Tokens.space.s32 : K.Tokens.space.s16
    readonly property rect card: {
        const widest = K.Tokens.size.rail + 2 * K.Tokens.space.s40 + 2 * K.Tokens.size.column;
        const wide = Math.max(Math.min(root.width - 2 * root.margin, widest), 0);
        return Qt.rect(K.Look.centre(root.width - wide, root.dpr), root.margin, wide, Math.max(root.height - root.margin - K.Tokens.space.s12, 0));
    }
    readonly property var probe: ({
            role: "component",
            name: "Backdrop",
            variant: root.scrim,
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    function relayout(): void {
        if (root.dims)
            dim.relayout();
        else if (root.glazed)
            root.thing?.relayout?.();
        else
            words.relayout();
    }

    // The parts of `item` that give way, in their order.
    function givingWay(item: Item): var {
        const found = [];
        for (const kid of item.children) {
            if (kid.givesWay === true)
                found.push(kid);
            else
                found.push(...root.givingWay(kid));
        }
        return found;
    }

    // Drops the parts that give way, the first first, while the words are taller than their room.
    // What is gone is counted back in, so the same room always drops the same parts.
    function giveWay(): void {
        const parts = root.givingWay(words);
        const tall = part => K.Look.snapUp(part.implicitHeight, root.dpr);
        const whole = parts.reduce((sum, part) => sum + (part.gone ? tall(part) : 0), words.implicitHeight);
        let over = whole - (root.height - 2 * K.Tokens.space.s32);
        for (const part of parts) {
            const goes = over > 0;
            if (goes)
                over -= tall(part);
            part.gone = goes;
        }
    }

    clip: true

    onHeightChanged: root.giveWay()
    onOpenChanged: root.open ? arriving.restart() : lifting.restart()
    Component.onCompleted: {
        if (root.open && !root.still)
            arriving.restart();
        root.giveWay();
    }

    NumberAnimation {
        id: arriving

        target: root
        property: "shown"
        to: 1
        duration: K.Motion.reduced ? K.Tokens.duration.short : K.Tokens.duration.scene
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.emphasized_decel
        onStarted: lifting.stop()
    }

    NumberAnimation {
        id: lifting

        target: root
        property: "shown"
        to: 0
        duration: K.Motion.reduced ? K.Tokens.duration.short : K.Tokens.duration.scene
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.emphasized_accel
        onStarted: arriving.stop()
    }

    Rectangle {
        anchors.fill: parent
        visible: root.base
        color: K.Tokens.color.surface_container_lowest
    }

    // The picture and what lies over it, fading as one.
    Item {
        id: layers

        readonly property real opacityNow: root.dims ? 1 : root.shown

        anchors.fill: parent
        opacity: layers.opacityNow
        layer.enabled: layers.opacityNow > 0 && layers.opacityNow < 1

        Image {
            id: wallpaper

            readonly property bool ready: wallpaper.status === Image.Ready

            anchors.fill: parent
            source: root.picture
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            // Decoded at the size it covers, in device pixels, as large as it is pushed to.
            sourceSize: Qt.size(Math.ceil(root.width * root.dpr * K.Tokens.scale.push), Math.ceil(root.height * root.dpr * K.Tokens.scale.push))
            scale: 1 + (K.Tokens.scale.push - 1) * root.push
            transformOrigin: Item.Bottom
            opacity: wallpaper.ready ? 1 : 0

            Behavior on opacity {
                enabled: !root.still

                NumberAnimation {
                    duration: K.Motion.reduced ? K.Tokens.duration.short : K.Tokens.duration.slow
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        Rectangle {
            anchors.fill: parent
            visible: root.picture.toString() !== "" && root.dark > 0
            color: K.Look.alpha(K.Tokens.color.surface_container_lowest, root.dark)
        }

        // The band behind the words, where they rest, whether they have risen into place or not.
        Rectangle {
            id: band

            readonly property color solid: K.Look.alpha(K.Tokens.color.surface, K.Tokens.opacity.backdrop)
            readonly property color none: K.Look.alpha(K.Tokens.color.surface, 0)
            readonly property real fade: K.Tokens.space.s64 / Math.max(band.height, 1)

            visible: root.scrim === "band"
            y: words.y - root.rise - K.Tokens.space.s64
            width: root.width
            height: words.height + 2 * K.Tokens.space.s64

            gradient: Gradient {
                GradientStop {
                    position: 0
                    color: band.none
                }

                GradientStop {
                    position: band.fade
                    color: band.solid
                }

                GradientStop {
                    position: 1 - band.fade
                    color: band.solid
                }

                GradientStop {
                    position: 1
                    color: band.none
                }
            }
        }
    }

    // Takes every press, hover and scroll over the screen, so none reaches what is under it;
    // lifting, it lets them through. A dialog's scrim takes its own.
    MouseArea {
        anchors.fill: parent
        visible: !root.dims
        enabled: root.open
        acceptedButtons: Qt.AllButtons
        hoverEnabled: true
        onWheel: wheel => wheel.accepted = true
    }

    // The words or the questions, with their glass, fading as one.
    Item {
        id: front

        anchors.fill: parent
        visible: !root.dims
        enabled: root.open
        opacity: root.shown
        layer.enabled: root.shown > 0 && root.shown < 1

        K.Glass {
            visible: root.glazed
            x: root.card.x
            y: root.card.y + root.rise
            width: root.card.width
            height: root.card.height
            radius: K.Tokens.radius.surface
            behind: root.glazed ? layers : null
        }

        Item {
            id: questions

            x: root.card.x
            y: root.card.y + root.rise
            width: root.card.width
            height: root.card.height
        }

        K.Slot {
            id: words

            room: root.width
            // Words that fill take the screen's width, as iced's do: nothing lays the slot out.
            width: words.fillWidth ? root.width : words.implicitWidth
            x: K.Look.centre(root.width - words.width, root.dpr)
            y: K.Look.centre(root.height - words.height, root.dpr) + root.rise
            onImplicitHeightChanged: root.giveWay()
        }
    }

    K.Scrim {
        id: dim

        anchors.fill: parent
        visible: root.dims
        open: root.open
        still: root.still
        probed: false
    }

    Binding {
        when: root.thing !== null
        target: root.thing
        property: "parent"
        value: root.dims ? dim.place : root.glazed ? questions : words
    }

    Binding {
        when: root.thing !== null && root.dims
        target: root.thing
        property: "behind"
        value: root.behind
    }

    Binding {
        when: root.thing !== null && root.glazed
        target: root.thing
        property: "width"
        value: root.card.width
    }

    Binding {
        when: root.thing !== null && root.glazed
        target: root.thing
        property: "height"
        value: root.card.height
    }
}
