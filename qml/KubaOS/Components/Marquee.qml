import QtQuick
import KubaOS.Components as K

// Words in a room of fixed width that scroll when they run past it, so nothing beside them moves
// when they change: `kubaos-ui`'s `marquee::marquee`. Words that fit sit still at the room's start.
// Words that run past it hold at their start for `marquee_hold`, then scroll left at `space.s32`
// per `marquee_pace`, a copy `space.s32` behind them, until the copy stands where they began: the
// first frame again, so the loop never jumps, and it holds again. A soft fade `space.s16` wide is
// drawn only at an edge where words are cut. Held, they glide to the nearer start over `medium`
// and stay there. New words come in as the old ones fade where they stand. With reduce motion
// nothing scrolls: the words that cross the room's edge end in an ellipsis.
Item {
    id: root

    // The runs of words, one after another: `{ words, style, color }` each.
    property var parts: []
    // The size token the room is as wide as.
    property string size: "now_playing"
    // Held at its start: nothing scrolls until it is let go.
    property bool held: false
    // Still this many `space.s32` along its pass, a sample of one under way; below 0, it plays.
    property int pinned: -1

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real across: Tokens.size[root.size]
    readonly property real step: Tokens.space.s32
    // Each run where it starts, and how wide they are together.
    readonly property var line: root.laid(root.shown)
    readonly property bool runs: root.line.width > root.across && !K.Motion.reduced
    // How far a pass travels, from the words' start to their copy's, and how far along it they are.
    readonly property real travel: root.line.width + root.step
    property real along: 0
    readonly property real scrolled: root.runs ? K.Look.snap(root.pinned >= 0 ? root.pinned * root.step : root.along, root.dpr) : 0
    // The words shown, and the line of words leaving and how far it had scrolled.
    property var shown: []
    property var leaving: null
    property real leftAt: 0
    // How much of the words leaving still shows, how far the new have faded in, and risen.
    property real lasting: 0
    property real faded: 1
    property real risen: 1
    // How far below their line the new words still are.
    readonly property real drop: K.Look.snap(Tokens.space.s8 - Tokens.space.s8 * root.risen, root.dpr)
    readonly property var probe: ({
            role: "component",
            name: "Marquee",
            variant: root.size,
            fixed: {
                width: true,
                height: true,
                holds: true
            }
        })

    // The runs one after another, each box rounded up to a whole device pixel. With reduce motion
    // the one that crosses the room's edge ends there, and those after it go.
    function laid(parts: var): var {
        let width = 0;
        const runs = [];
        for (const part of parts) {
            const natural = K.Advances.of(part.style, part.style.tabular || /[^\x00-\x7f]/.test(part.words), part.words);
            if (K.Motion.reduced && width >= root.across)
                break;
            runs.push({
                words: part.words,
                style: part.style,
                color: part.color,
                x: width,
                width: K.Look.snapUp(natural, root.dpr)
            });
            width += runs[runs.length - 1].width;
        }
        return {
            runs,
            width
        };
    }

    function take(): void {
        const said = parts => parts.map(part => `${part.style.name}|${part.words}`).join("\n");
        const same = said(root.parts) === said(root.shown);
        // A colour changes with the theme, where the words stand.
        if (same || root.shown.length === 0 || K.Motion.reduced) {
            root.shown = root.parts;
            return;
        }
        root.leaving = {
            line: root.line,
            travel: root.runs ? root.travel : 0
        };
        root.leftAt = root.scrolled;
        pass.stop();
        glide.stop();
        root.along = 0;
        root.shown = root.parts;
        arrival.restart();
    }

    // Runs its pass from its hold, where its words may scroll.
    function play(): void {
        pass.stop();
        glide.stop();
        root.along = 0;
        if (root.runs && root.visible && !root.held && root.pinned < 0 && !arrival.running)
            pass.start();
    }

    implicitWidth: root.across
    implicitHeight: root.parts.reduce((most, part) => Math.max(most, part.style.line), 0)
    Accessible.role: Accessible.StaticText
    Accessible.name: root.parts.map(part => part.words).join("")

    Component.onCompleted: root.take()
    onPartsChanged: root.take()
    onTravelChanged: root.play()
    onRunsChanged: root.play()
    onVisibleChanged: root.play()
    onHeldChanged: {
        if (!root.held) {
            root.play();
            return;
        }
        pass.stop();
        // The copy at its start is the words at theirs: past halfway, going on is shorter.
        glide.to = root.along > root.travel / 2 ? root.travel : 0;
        glide.restart();
    }

    SequentialAnimation {
        id: pass

        loops: Animation.Infinite

        PropertyAction {
            target: root
            property: "along"
            value: 0
        }

        PauseAnimation {
            duration: Tokens.duration.marquee_hold
        }

        NumberAnimation {
            target: root
            property: "along"
            from: 0
            to: root.travel
            duration: root.travel / root.step * Tokens.duration.marquee_pace
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.linear
        }
    }

    NumberAnimation {
        id: glide

        target: root
        property: "along"
        duration: Tokens.duration.medium
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard
        onFinished: root.along = 0
    }

    ParallelAnimation {
        id: arrival

        onFinished: {
            root.leaving = null;
            root.play();
        }

        NumberAnimation {
            target: root
            property: "lasting"
            from: 1
            to: 0
            duration: Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard_accel
        }

        SequentialAnimation {
            PropertyAction {
                target: root
                properties: "faded,risen"
                value: 0
            }

            PauseAnimation {
                duration: Tokens.duration.micro
            }

            ParallelAnimation {
                NumberAnimation {
                    target: root
                    property: "faded"
                    to: 1
                    duration: Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.standard
                }

                NumberAnimation {
                    target: root
                    property: "risen"
                    to: 1
                    duration: Tokens.duration.medium
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.emphasized_decel
                }
            }
        }
    }

    Item {
        readonly property var probe: root.runs ? ({
                role: "scroll",
                across: true
            }) : undefined

        anchors.fill: parent
        clip: true
        layer.enabled: root.runs
        layer.effect: ShaderEffect {
            readonly property real across: root.across
            // The start fades as far as the words have moved, and back down as the copy lands.
            readonly property real start: Math.max(0, Math.min(Tokens.space.s16, root.scrolled, root.travel - root.scrolled))
            readonly property real end: Tokens.space.s16

            fragmentShader: "shaders/sidefade.frag.qsb"
        }

        Line {
            runs: root.line.runs
            across: root.across
            scrolled: root.scrolled
            y: root.drop
            opacity: root.faded
        }

        Loader {
            active: root.runs

            sourceComponent: Line {
                runs: root.line.runs
                across: root.across
                scrolled: root.scrolled
                start: root.travel
                y: root.drop
                opacity: root.faded
            }
        }

        Repeater {
            model: root.leaving ? [0, ...(root.leaving.travel > 0 ? [root.leaving.travel] : [])] : []

            Line {
                required property real modelData

                runs: root.leaving ? root.leaving.line.runs : []
                across: root.across
                scrolled: root.leftAt
                start: modelData
                opacity: root.lasting
            }
        }
    }

    // One line of runs from `start`, `scrolled` out of a room `across` wide; once it has moved,
    // only what shows in the room.
    component Line: Item {
        id: line

        property var runs: []
        property real across: 0
        property real scrolled: 0
        property real start: 0

        Repeater {
            model: line.runs

            K.Text {
                id: run

                required property var modelData
                readonly property real leaves: line.across - run.x

                x: line.start - line.scrolled + run.modelData.x
                visible: line.scrolled === 0 || (run.x < line.across && run.x + run.width > 0)
                text: run.modelData.words
                style: run.modelData.style
                color: run.modelData.color
                room: K.Motion.reduced ? run.leaves : Infinity
                maximumLines: 1
            }
        }
    }
}
