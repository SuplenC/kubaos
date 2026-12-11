import QtQuick
import KubaOS.Components as K

// A reading split into parts: `kubaos-ui`'s `meter::meter`. Each part is a 0..1 share and a
// colour (memory as used and cache, a disk as used, a core as busy); what is left is the track.
// It has a progress bar's look: 8 tall, a pill, the track in the progress bar's colour.
//
// A `live` one, `meter::live_meter`, is a microphone's `level` as it comes, in the accent with no
// easing, and a tick at its latest peak: it holds there for `duration.peak_hold`, then falls the
// whole bar per `duration.peak_fall`, never under the level. The same with reduced motion: it is a
// reading. `muted`, it is empty and starts again from nothing; disabled (`enabled: false`), with no
// microphone, it is empty and its track dimmed.
Rectangle {
    id: root

    // [{ value, color }], left to right.
    property var parts: []
    property bool live: false
    // What a live one hears, 0 to 1.
    property real level: 0
    property bool muted: false
    // Its tick held where a sample puts it, 0 to 1, or -1.
    property real heldPeak: -1
    // A small control wide, for the bar's pill beside its symbol: `meter::compact_meter`.
    property bool compact: false
    // Whether it takes the room a `K.Row` or `K.Stack` gives it.
    property bool fillWidth: !root.compact
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "Meter",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitWidth: root.compact ? Tokens.size.control_sm : 0
    implicitHeight: Tokens.size.progress
    radius: Tokens.radius.full
    color: K.Look.alpha(Tokens.color.surface_container_highest, Tokens.opacity.track * (root.live && !root.enabled ? Tokens.opacity.disabled_content : 1))

    // Where each part ends, last first.
    readonly property var ends: {
        let end = 0;
        return parts.map(p => end = Math.min(1, end + Math.max(0, p.value))).reverse();
    }

    // Whether a live one hears anything, and how loud it is.
    readonly property bool hears: root.live && root.enabled && !root.muted
    readonly property real heard: root.hears ? Math.max(0, Math.min(1, root.level)) : 0
    // The highest level lately, on its way down once it has held.
    property real fallen: 0
    readonly property real peak: root.hears ? Math.max(root.heard, root.heldPeak >= 0 ? Math.min(1, root.heldPeak) : root.fallen) : 0

    // A level as high as the tick stands takes it up and holds it there.
    function hear(): void {
        if (root.heldPeak >= 0)
            return;
        if (!root.hears) {
            holding.stop();
            falling.stop();
            root.fallen = 0;
        } else if (root.heard >= root.fallen) {
            falling.stop();
            root.fallen = root.heard;
            holding.restart();
        } else if (!holding.running && !falling.running) {
            root.fall();
        }
    }

    function fall(): void {
        falling.duration = Tokens.duration.peak_fall * root.fallen;
        falling.restart();
    }

    onHeardChanged: root.hear()
    onHearsChanged: root.hear()
    // Down at the level, which it never goes under, it draws no more frames.
    onFallenChanged: {
        if (falling.running && root.fallen <= root.heard)
            falling.stop();
    }

    // A clock of its own rather than a pause in the fall, which would draw frames as it waits.
    Timer {
        id: holding

        interval: Tokens.duration.peak_hold
        onTriggered: root.fall()
    }

    NumberAnimation {
        id: falling

        target: root
        property: "fallen"
        to: 0
        duration: Tokens.duration.peak_fall
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.linear
    }

    // Each part is drawn from the left edge to the end of its share, the last first, so every part
    // keeps the rounded ends of the bar. The bars follow the parts' count, not their array, which
    // a new reading replaces: a rebuilt bar would grow from 0 again.
    Repeater {
        model: root.live ? 0 : root.parts.length

        Rectangle {
            id: part

            required property int index
            // How far it reaches, on its way to a new reading; a bar that changes width has its
            // parts with it at once.
            property real reach: root.ends[index] ?? 0

            width: K.Look.snapUp(root.width * part.reach, root.dpr)
            height: root.height
            radius: Tokens.radius.full
            color: root.parts[root.parts.length - 1 - index]?.color ?? "transparent"
            visible: width > 0

            // A reading moves the fill over `short`, as a progress bar follows its work.
            Behavior on reach {
                NumberAnimation {
                    duration: Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.linear
                }
            }
        }
    }

    // The level and its tick, cut by the bar's own round ends: the part of a whole bar in a window
    // as wide as each.
    component Cut: Item {
        id: cut

        height: root.height
        clip: true

        Rectangle {
            x: -cut.x
            width: root.width
            height: root.height
            radius: Tokens.radius.full
            color: Tokens.color.primary
        }
    }

    Item {
        anchors.fill: parent
        visible: root.live

        Rectangle {
            id: level

            // Too short to hold both round ends, it is cut by the bar's instead.
            readonly property bool whole: width >= height

            visible: level.whole
            width: K.Look.snapUp(root.width * root.heard, root.dpr)
            height: root.height
            radius: Tokens.radius.full
            color: Tokens.color.primary
        }

        Cut {
            visible: !level.whole && width > 0
            width: level.width
        }

        Cut {
            visible: root.peak > 0
            x: Math.max(0, K.Look.snap(root.width * root.peak, root.dpr) - width)
            width: K.Look.thin(root.dpr)
        }
    }
}
