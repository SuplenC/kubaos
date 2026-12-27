import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// A card floating on the desktop: `kubaos-ui`'s `sheet::sheet`, and every shell panel. It is the
// shell's glass, as large as its content, which keeps its own padding. It opens `size.gap` under
// the bar, centred under the bar item that opened it (`under`) and stopped `size.gap` from the
// screen's sides; with no item it stands at the screen's right, or in its middle (`middle`). With
// `edge` "bottom" it stands `size.gap` above the middle of the screen's bottom edge instead. Its
// glass and its light lie in its desk's layers (`Desk`), its content here.
//
// The item carries the bar's edge light while the card is open, and the card echoes it along its
// top edge, between its corners. Moved to another part of the item while the card is open (`lit`:
// the clock's other half), the light travels there, its leading edge over `medium` and its
// trailing one over `long`, both on emphasized decelerate.
//
// Opening animates `progress` 0 -> 1 over `long` on emphasized decelerate: the card fades in as it
// settles `space.s8` into place, its content riding with it; closing goes back over `medium` on
// emphasized accelerate. With reduce motion nothing moves: the card stands where it goes and fades
// in over `short` on emphasized decelerate, and out over `short` on emphasized accelerate.
//
// Cards that open from each other are twins, as the system monitor, the notifications panel and
// the control center are. One asked for while a twin is open takes the card over: the card moves
// and resizes to its place under the new item over `long`, the light travelling with it, its
// leading edge over `medium` and its trailing one over `long`. The twin's content slides away from
// this one's button and fades over `micro`, and this one's slides in from its button's side over
// `short`, `duration.swap_lag` later, and fades in once the twin's is gone, so the two are never
// drawn over each other. With reduce motion the content swaps at once, in the new one's place.
//
// Open and at rest it cuts nothing, so a lit control's glow or a hint over its top row shows
// whole; while it opens or closes and while twins swap, it cuts at its edge.
FocusScope {
    id: root

    required property K.Desk desk
    // Which edge of the screen it stands by: `top`, under the bar, or `bottom`.
    property string edge: "top"
    // The bar item it opened from; one that isn't shown counts as none.
    property Item under: null
    // The part of `under` its light lies under: the half of the clock whose view is open.
    property Item lit: root.under
    // Where it stands with no item: in the screen's middle, or at its right.
    property bool middle: root.edge === "bottom"
    // How much further down than `size.gap` under the bar it starts: a stack under another card.
    property real start: 0
    property bool shown: false
    // Whether it takes the keyboard when shown.
    property bool takesFocus: true
    // The content's size, from its implicit size. The card is no taller than its `room`.
    property real contentWidth: 0
    property real contentHeight: 0
    // Whether content that grows or shrinks while it is open settles into its new size.
    property bool animateSize: true
    // The sheets that open in this one's place, and where this one's button is along the bar
    // against theirs: a twin with a lower `side` has its button further left.
    property var twins: []
    property int side: 0
    // The twin this one is taking the card over from, and which way this one's content moves in: 1
    // from the right, -1 from the left.
    property K.Sheet from: null
    readonly property int toward: root.from ? Math.sign(root.side - root.from.side) : 0
    // Handing the card over to its twin, `heir`: the content is on its way out, riding in the
    // twin's card, and the twin draws the glass and the light.
    property bool leaving: false
    property K.Sheet heir: null
    // How far the content is moved sideways, and how much of it shows, while it is swapped.
    property real shift: 0
    property real presence: 1
    // How much of the whole card shows with reduce motion, which fades it in place of `progress`.
    property real fade: 1
    // How much of it its owner lets show, open and in place: the power menu's card fades with the
    // room going dark. 1 unless its owner fades it.
    property real showing: 1
    // What lies behind the card in its own window, which its glass blurs itself; null where the
    // compositor blurs what is under the window. It must not hold the card.
    property Item behind: null
    readonly property int travel: Tokens.space.s24
    default property alias content: body.data

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real gap: K.Look.snap(Tokens.size.gap, root.dpr)
    readonly property bool atTop: root.edge !== "bottom"
    // Where the card starts under the bar, and the height it may take: to `size.gap` above the
    // screen's bottom edge, or under the bar for a card that stands there.
    readonly property real topEdge: root.desk.barFoot + root.gap + root.start
    readonly property real room: Math.max(0, root.desk.height - root.gap - root.topEdge)

    // The item it stands under, or null.
    readonly property Item opener: root.atTop && root.under && root.under.visible && root.under.width > 0 ? root.under : null
    // The middle it stands under, and the edges of what its light lies under, kept from when it was
    // last shown: the item may go as the card closes, which stays where it is.
    property real centre: 0
    property real itemStart: 0
    property real itemEnd: 0
    // How much of the light there is: none under a card with no item.
    property real lamp: 0

    // The card's width and height, which its content's reach at once or ease to.
    property real span: root.contentWidth
    property real depth: Math.min(root.contentHeight, root.room)

    // A twin's card on its way here: how far the card has come from `origin`, and the light's
    // leading edge, which arrives first. 1 at rest.
    property real moved: 1
    property real led: 1
    property var origin: null

    // The card as it is drawn now.
    readonly property real centreNow: root.between(root.origin?.centre, root.centre, root.moved)
    readonly property real spanNow: K.Look.snap(root.between(root.origin?.span, root.span, root.moved), root.dpr)
    readonly property real depthNow: K.Look.snap(root.between(root.origin?.depth, root.depth, root.moved), root.dpr)
    readonly property real startNow: root.between(root.origin?.start, root.itemStart, root.toward < 0 ? root.led : root.moved)
    readonly property real endNow: root.between(root.origin?.end, root.itemEnd, root.toward < 0 ? root.moved : root.led)

    property real progress: 0
    readonly property bool active: root.progress > 0.001
    // Whether it is between two states, and so cuts at its edge.
    readonly property bool moving: root.progress < 1 || root.fade < 1 || root.leaving || root.moved < 1 || root.presence < 1 || root.shift !== 0 || root.showing < 1
    // The rectangle the card covers once fully open, in the desk's coordinates.
    readonly property rect area: Qt.rect(root.leftFor(root.centre, root.span), root.atTop ? root.topEdge : root.desk.height - root.gap - root.depth, root.span, root.depth)
    // How much of the card shows, its content with it.
    readonly property real contentOpacity: root.progress * root.fade * root.showing
    readonly property var probe: ({
            role: "component",
            name: "Sheet",
            variant: "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    // Emitted once the sheet starts opening; give keyboard focus here.
    signal opened

    // `t` of the way from `a`, if there is one, to `b`.
    function between(a: var, b: real, t: real): real {
        return t >= 1 || a === undefined ? b : a + (b - a) * t;
    }

    // Where a card `span` wide centred on `centre` starts: on a whole device pixel, an odd spare
    // one after it, and `size.gap` from the screen's sides at least.
    function leftFor(centre: real, span: real): real {
        const most = K.Look.snap(root.desk.width - root.gap - span, root.dpr);
        return Math.max(root.gap, Math.min(most, K.Look.centre(2 * centre - span, root.dpr)));
    }

    // The twin on screen to take the card over from: the one drawing it, else one on its way out
    // with it, or null.
    function holder(): K.Sheet {
        return root.twins.find(twin => twin.active && !twin.leaving) ?? root.twins.find(twin => twin.active) ?? null;
    }

    // Takes the card over from `twin`, which is open or on its way in or out: the card carries on
    // from where the twin's was, and the twin's content leaves as this one's arrives. A third still
    // leaving from the switch before goes at once, so only two ever swap.
    function takeOver(twin: K.Sheet): void {
        // Asked for again before the twin's content has begun to show: this one's content turns
        // back from where it is instead of leaving the screen empty for a beat.
        const turningBack = root.leaving && twin.presence === 0;
        root.still();
        for (const other of root.twins) {
            if (other !== twin && other.leaving)
                other.settle();
        }
        root.from = twin;
        root.origin = {
            centre: twin.centreNow,
            span: twin.spanNow,
            depth: twin.depthNow,
            start: twin.startNow,
            end: twin.endNow
        };
        root.leaving = false;
        root.heir = null;
        root.progress = twin.progress;
        root.lamp = twin.lamp;
        if (K.Motion.reduced) {
            twin.yieldTo(root);
            twin.settle();
            root.shift = 0;
            root.presence = 1;
            return;
        }
        root.moved = 0;
        root.led = 0;
        twin.yieldTo(root);
        travelling.start();
        if (turningBack) {
            twin.settle();
            back.start();
            return;
        }
        root.shift = root.toward * root.travel;
        root.presence = 0;
        swap.start();
    }

    // Hands the card over to `to`, which runs the swap: this sheet stays as open as `to` is while
    // its content leaves.
    function yieldTo(to: K.Sheet): void {
        root.still();
        opening.stop();
        root.leaving = true;
        root.heir = to;
        root.progress = Qt.binding(() => to.progress);
    }

    // Ends a hand-over to the twin: the content is gone, and so is this sheet.
    function settle(): void {
        root.still();
        root.leaving = false;
        root.heir = null;
        root.progress = 0;
        root.shift = 0;
        root.presence = 1;
        fading.stop();
        root.fade = 1;
    }

    // Stops a swap part-way, the card where its place is.
    function still(): void {
        swap.stop();
        back.stop();
        travelling.stop();
        root.moved = 1;
        root.led = 1;
    }

    // With reduce motion: stands where it goes and fades in, or fades out and then closes. A twin's
    // card taken over is already there, so it shows at once.
    function fadeTo(shown: bool, takenOver: bool): void {
        opening.stop();
        fading.stop();
        if (shown) {
            if (takenOver)
                root.fade = 1;
            else if (root.progress < 1)
                root.fade = 0;
            root.progress = 1;
        }
        fading.to = shown ? 1 : 0;
        fading.easing.bezierCurve = shown ? Tokens.easing.emphasized_decel : Tokens.easing.emphasized_accel;
        fading.start();
    }

    onShownChanged: {
        // A twin taking over has already set this one leaving; it goes when its content has.
        if (!shown && leaving)
            return;
        const twin = shown ? holder() : null;
        if (twin)
            takeOver(twin);
        if (K.Motion.reduced) {
            fadeTo(shown, twin !== null);
        } else {
            fading.stop();
            root.fade = 1;
            opening.stop();
            opening.to = shown ? 1 : 0;
            opening.duration = shown ? Tokens.duration.long : Tokens.duration.medium;
            opening.easing.bezierCurve = shown ? Tokens.easing.emphasized_decel : Tokens.easing.emphasized_accel;
            opening.start();
        }
        if (shown) {
            if (takesFocus)
                body.forceActiveFocus();
            opened();
        }
    }

    x: root.heir ? root.heir.x : root.leftFor(root.centreNow, root.spanNow)
    y: {
        if (root.heir)
            return root.heir.y;
        const off = K.Look.snap((1 - root.progress) * Tokens.space.s8, root.dpr);
        return root.atTop ? root.topEdge - off : root.desk.height - root.gap - root.depthNow + off;
    }
    width: root.heir ? root.heir.width : root.spanNow
    height: root.heir ? root.heir.height : root.depthNow
    visible: root.active
    // What leaves lies under what arrives, so a press lands on the one arriving.
    z: root.leaving ? -1 : 0

    // Where its light lies on the bar.
    K.EdgeStretch {
        id: place

        item: root.lit && root.lit.visible ? root.lit : root.opener
        host: root.desk
    }

    // Its place, followed while it is shown.
    Binding {
        target: root
        property: "centre"
        value: root.opener ? place.leftOf(root.opener) + root.opener.width / 2 : root.middle ? root.desk.width / 2 : root.desk.width
        when: root.shown
        restoreMode: Binding.RestoreNone
    }

    Binding {
        target: root
        property: "itemStart"
        value: place.start
        when: root.shown && root.opener !== null
        restoreMode: Binding.RestoreNone
    }

    Binding {
        target: root
        property: "itemEnd"
        value: place.end
        when: root.shown && root.opener !== null
        restoreMode: Binding.RestoreNone
    }

    Binding {
        target: root
        property: "lamp"
        value: root.opener ? 1 : 0
        when: root.shown
        restoreMode: Binding.RestoreNone
    }

    // Open, the card settles into a new size or under an item that moved over `medium`, as a list
    // reordering does. Opening, or taking a twin's card over, it takes them at once.
    component Settling: NumberAnimation {
        duration: Tokens.duration.medium
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard_decel
    }

    readonly property bool settles: root.active && !root.leaving && root.moved === 1 && !K.Motion.reduced

    Behavior on span {
        enabled: root.settles && root.animateSize

        Settling {}
    }

    Behavior on depth {
        enabled: root.settles && root.animateSize

        Settling {}
    }

    Behavior on centre {
        enabled: root.settles

        Settling {}
    }

    Behavior on lamp {
        enabled: root.active && !root.leaving

        Settling {}
    }

    // Which way the light is travelling along the bar, to another part of its item: 1 to the
    // right, -1 to the left.
    property int lightWay: 0
    readonly property bool lightTravels: root.settles && root.lit !== root.under

    component Travel: NumberAnimation {
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.emphasized_decel
    }

    Behavior on itemStart {
        id: startTravel

        enabled: root.lightTravels

        Travel {
            duration: root.lightWay < 0 ? Tokens.duration.medium : Tokens.duration.long
        }
    }

    Behavior on itemEnd {
        id: endTravel

        enabled: root.lightTravels

        Travel {
            duration: root.lightWay > 0 ? Tokens.duration.medium : Tokens.duration.long
        }
    }

    // Whichever edge is told first says the way, before its move starts.
    Connections {
        target: startTravel

        function onTargetValueChanged(): void {
            root.lightWay = Math.sign(startTravel.targetValue - root.itemStart);
        }
    }

    Connections {
        target: endTravel

        function onTargetValueChanged(): void {
            root.lightWay = Math.sign(endTravel.targetValue - root.itemEnd);
        }
    }

    NumberAnimation {
        id: opening

        target: root
        property: "progress"
        easing.type: Easing.BezierSpline
    }

    // Reduce motion's fade, in or out; faded out, the sheet closes.
    NumberAnimation {
        id: fading

        target: root
        property: "fade"
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        onFinished: {
            if (!root.shown && root.fade === 0) {
                root.progress = 0;
                root.fade = 1;
            }
        }
    }

    // The card and the light coming from the twin's place to this one's.
    ParallelAnimation {
        id: travelling

        NumberAnimation {
            target: root
            property: "moved"
            to: 1
            duration: Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_decel
        }

        NumberAnimation {
            target: root
            property: "led"
            to: 1
            duration: Tokens.duration.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_decel
        }
    }

    // The content swap, run by the sheet taking over: the twin's content leaves away from this
    // one's button, then this one's comes in from it.
    //
    //   0    swap_lag  micro        swap_lag + short = micro + swap_fade
    //   |----------------|                         the twin's content moves out and fades
    //        |-------------------------------------| this one's moves in
    //                    |-------------------------| and fades in
    ParallelAnimation {
        id: swap

        onFinished: root.from.settle()

        SequentialAnimation {
            ParallelAnimation {
                NumberAnimation {
                    target: root.from
                    property: "shift"
                    to: -root.toward * root.travel
                    duration: Tokens.duration.micro
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.emphasized_accel
                }

                NumberAnimation {
                    target: root.from
                    property: "presence"
                    to: 0
                    duration: Tokens.duration.micro
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.standard_accel
                }
            }

            NumberAnimation {
                target: root
                property: "presence"
                to: 1
                duration: Tokens.duration.swap_fade
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }
        }

        SequentialAnimation {
            PauseAnimation {
                duration: Tokens.duration.swap_lag
            }

            NumberAnimation {
                target: root
                property: "shift"
                to: 0
                duration: Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.emphasized_decel
            }
        }
    }

    // This sheet's content returning to rest from part-way out, when it is asked for again before
    // its twin's has begun to show.
    ParallelAnimation {
        id: back

        NumberAnimation {
            target: root
            property: "shift"
            to: 0
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_decel
        }

        NumberAnimation {
            target: root
            property: "presence"
            to: 1
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    K.Glass {
        parent: root.desk.glass
        x: root.x
        y: root.y
        width: root.width
        height: root.height
        visible: root.active && !root.leaving
        opacity: root.contentOpacity
        behind: root.behind
    }

    // The light under the item, on the bar's lower edge.
    K.EdgeLight {
        parent: root.desk.lights
        x: K.Look.snap(root.startNow - root.gap, root.dpr)
        y: root.desk.barFoot - height
        width: Math.max(0, K.Look.snap(root.endNow + root.gap, root.dpr) - x)
        visible: root.active && !root.leaving && root.lamp > 0
        opacity: root.contentOpacity * root.lamp
    }

    // Swallow clicks on the card so they don't reach the click-away catcher, while it shows.
    MouseArea {
        anchors.fill: parent
        enabled: root.showing > 0
    }

    Item {
        id: shape

        anchors.fill: parent
        visible: false
        layer.enabled: root.moving

        Rectangle {
            anchors.fill: parent
            radius: Tokens.radius.surface
        }
    }

    // What it holds, cut to the card and faded as one while it moves.
    Item {
        anchors.fill: parent
        opacity: root.contentOpacity
        layer.enabled: root.moving && root.active
        layer.effect: MultiEffect {
            autoPaddingEnabled: false
            maskEnabled: true
            maskSource: shape
        }

        FocusScope {
            id: body

            focus: true
            x: K.Look.snap(root.shift, root.dpr)
            width: root.span
            height: root.depth
            opacity: root.presence
        }

        // The card's echo of the light, under its item and never into its rounded corners.
        K.EdgeLight {
            readonly property real start: Math.max(K.Look.snap(root.startNow - root.gap, root.dpr) - root.x, Tokens.radius.surface)
            readonly property real end: Math.min(K.Look.snap(root.endNow + root.gap, root.dpr) - root.x, root.width - Tokens.radius.surface)

            x: start
            width: Math.max(0, end - start)
            visible: root.atTop && !root.leaving && root.lamp > 0 && width > 0
            opacity: root.lamp
        }
    }
}
