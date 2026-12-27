import QtQuick
import KubaOS.Components as K

// A control's name in a small bubble beside it, while the pointer is over it or the keyboard is on
// it: `kubaos-ui`'s `hint::placed_hint`. A `HintBubble`, 8 below the control on whole device pixels: centred under it, held to its start for a
// control that starts something wider than itself (a row's name), or held at its end for one at
// the window's end. It opens 8 above instead where `above` asks for it (a toolbar at a well's foot)
// or where the box that cuts its control has no room for it below; and where it would run past a
// side of that box (a clipping pane, the window) it moves along that side until it is whole inside,
// 8 from the edge. It fades in and out over `short` on `standard` and never flickers.
//
// The bubble floats over the whole window, as iced's overlay does: it is drawn on the window's
// own content item, so neither a clipping panel nor what is laid out after the control covers it.
// It shows only while its control shows whole: a control a scroll has cut, or taken out of view,
// takes its bubble with it. It is made the first time it shows, not with its control, and one made
// as the pointer or the keyboard arrives fades in from hidden. It is no part of the page's layout;
// leave it room beside the control, as the specimen's rows do.
Item {
    id: root

    property string text
    property bool shown: false
    // Where the bubble sits across its control: "centre", "start", its left edge on the control's,
    // or "end", its right edge on the control's. Or "beside" it, 8 past its end, for a strip taller
    // than its bubble (a collapsible's rail): centred `at` down it, or at its middle while that is
    // negative, and kept within it.
    property string held: "centre"
    property real at: -1
    // Above its control whatever the room.
    property bool above: false
    // Whether the control shows whole where it is: one scrolled out of its view, even part way,
    // shows no bubble, which would float over whatever is there instead. Read as it is placed.
    property bool inView: true
    // Whether the bubble has been made: the first time it shows.
    property bool made: false
    // Whether it was made as the pointer or the keyboard arrived, so it fades in from hidden.
    property bool arriving: false

    // What a geometry dump leaves out: the bubble floats, as iced's overlay does; the dump reads
    // the bubble itself, as part of its control, while it shows.
    readonly property bool overlay: true
    readonly property Item floated: bubbles.item ? bubbles.item.bubble : null
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Where the bubble floats: the window's content item, or the control when there is no window.
    readonly property Item host: Window.window ? Window.window.contentItem : null

    // The box that cuts the control, in the host's coordinates: the nearest ancestor that clips,
    // within the window.
    function cut(): rect {
        const window = Qt.rect(0, 0, root.host.width, root.host.height);
        for (let clipper = root.parent; clipper && clipper !== root.host; clipper = clipper.parent) {
            if (!clipper.clip)
                continue;
            const at = clipper.mapToItem(root.host, 0, 0);
            const left = Math.max(at.x, 0);
            const top = Math.max(at.y, 0);
            return Qt.rect(left, top, Math.min(at.x + clipper.width, window.width) - left, Math.min(at.y + clipper.height, window.height) - top);
        }
        return window;
    }

    // Puts the floating box over the control, on whole device pixels, the bubble on the side and
    // at the place across that the box cutting the control leaves it. A place in the window isn't
    // a binding, so it is worked out after each frame drawn while the bubble shows: it follows a
    // panel sliding in, and costs nothing while nothing moves.
    function place(): void {
        const floating = bubbles.item;
        if (!root.host || !root.shown || !floating)
            return;
        // A strip with its bubble beside it is as long as what it closes, so it is cut more often
        // than not, and its bubble stands by the pointer, which is on the part that shows.
        root.inView = root.held === "beside" || K.Look.unclipped(root);
        const at = root.mapToItem(root.host, 0, 0);
        floating.x = K.Look.snap(at.x, root.dpr);
        floating.y = K.Look.snap(at.y, root.dpr);
        const box = root.cut();
        const apart = Tokens.space.s8;
        const bubble = floating.bubble;
        if (root.held === "beside") {
            floating.shift = 0;
            return;
        }
        floating.up = root.above || floating.y + floating.height + apart + bubble.height > box.y + box.height;
        const left = floating.x + bubble.across;
        const start = box.x + apart - left;
        const end = box.x + box.width - apart - (left + bubble.width);
        floating.shift = start > 0 ? K.Look.snap(start, root.dpr) : end < 0 ? K.Look.snap(end, root.dpr) : 0;
    }

    anchors.fill: root.parent
    z: 1
    onShownChanged: {
        if (root.shown && !root.made) {
            root.arriving = true;
            root.made = true;
        }
        root.place();
    }
    Component.onCompleted: {
        root.made = root.shown;
        Qt.callLater(root.place);
    }

    Connections {
        target: root.shown ? root.Window.window : null

        function onFrameSwapped() {
            root.place();
        }
    }

    Loader {
        id: bubbles

        active: root.made
        sourceComponent: floatingBubble
        onLoaded: root.place()
    }

    Component {
        id: floatingBubble

        Item {
            id: floating

            readonly property bool overlay: true
            readonly property alias bubble: bubble
            // How far the bubble moves aside from where it is held to stay inside the box that cuts
            // its control.
            property real shift: 0
            // Whether it opens above the control.
            property bool up: root.above

            parent: root.host ?? root
            z: 1
            width: root.width
            height: root.height
            // Its control's visibility, which it no longer inherits on the window's content item. It
            // reads the bubble's opacity, not its `visible`: that is the bubble's own and this item's
            // together, so once hidden it would keep this item hidden for good.
            visible: bubble.opacity > 0 && root.visible

            K.HintBubble {
                id: bubble

                // From the control's start: centred on it, a tie rounded up as the mockups' is, or
                // held to its start or its end.
                readonly property real across: root.held === "start" ? 0 : root.held === "beside" ? floating.width + Tokens.space.s8 : root.held === "end" ? floating.width - width : Math.floor((floating.width - width) * root.dpr / 2 + 0.5 + 1e-3) / root.dpr

                x: bubble.across + bubble.moved
                // Beside it, nearest to the pointer's height, a tie rounded up as the mockups' is.
                readonly property real down: Math.floor(((root.at < 0 ? floating.height / 2 : root.at) - height / 2) * root.dpr + 0.5 + 1e-3) / root.dpr

                y: root.held === "beside" ? Math.max(0, Math.min(floating.height - height, bubble.down)) : floating.up ? -Tokens.space.s8 - height : floating.height + Tokens.space.s8
                text: root.text
                floats: true
                moved: floating.shift
                opacity: root.arriving ? 0 : root.shown && root.inView ? 1 : 0
                visible: opacity > 0

                Component.onCompleted: {
                    if (root.arriving)
                        bubble.opacity = Qt.binding(() => root.shown && root.inView ? 1 : 0);
                }

                Behavior on opacity {
                    NumberAnimation {
                        duration: Tokens.duration.short
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                    }
                }
            }
        }
    }
}
