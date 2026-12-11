import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// A question over a dimmed screen, headed by who asks, on the glass at the ladder's step 3:
// `kubaos-ui`'s `dialog::dialog` and `dialog::prompt` (`docs/design/components/dialog.md`).
//
// `size.dialog` wide, `space.s32` inside at the top and sides, at the content radius. Everything
// in it starts on that one content edge: its head (who asks: an md `IconTile` beside the caller's
// name in `heading` over what the title says besides, in `body`), the body `space.s16` under it,
// what it lists or asks for (its children, a labelled field) `space.s16` under the body, and its
// `ButtonBar` (`bar`) `space.s24` under the last, set in as one box. Its padding under the bar is
// `space.s32` less the bar's button padding. It is never shorter than `aspect.dialog` of its
// width, the room it gains going above its buttons, nor taller than `aspect.dialog_tallest` of it
// or its `room` less `space.s48` above and below; past either only the middle scrolls. A Warning or
// an Error lights a neon tube inside its start edge; a Danger dialog has an edge of `error` and a
// Danger lead protagonist.
//
// Opening it (making it visible, or loading it visible) moves the keyboard into it: onto what it
// asks for, else the lead antagonist on a Danger dialog or one that makes Cancel the default, else
// the lead protagonist; closing it gives the keyboard back. Tab and Shift+Tab go round what it asks
// for and its buttons and never leave it. Enter in its field and on a button-less spot presses the
// lead protagonist; Esc does what Cancel does; the arrows, the page keys, Home and End scroll a
// middle too tall to show whole.
FocusScope {
    id: root

    // Esc, with no antagonist to press.
    signal dismissed
    // It ran out of time (`timeout`): it closes as on Esc, with neither answer.
    signal timedOut

    // `Normal` or `Danger`.
    property string tone: "Normal"
    // `Info`, `Warning` or `Error`: the last two light the tube, on a `Normal` dialog only.
    property string kind: "Info"
    // Who asks: its name, its app's icon, its own symbol. With no name, no app is known to ask.
    property string caller
    property url picture: ""
    property string glyph: ""
    // The symbol on the tile of a caller with no icon of its own: a program's `--icon-name`.
    property string icon: ""
    property string title
    property string body
    // The body is Pango's markup: `<b>`, `<i>`, `<a href>` and its entities.
    property bool markup: false
    // The body is the caller's own lines and spaces, in `mono`.
    property bool noWrap: false
    // What it is about, a line each under the body: the files it deletes.
    property var lists: []
    // What it asks for, between the body and the buttons: a labelled field.
    default property alias content: asked.data
    // How many seconds until it answers itself, 0 for never: a timed bar under what it asks for,
    // emptying as they run out, its caption counting them.
    property real timeout: 0
    // The seconds it has left.
    property real remaining: root.timeout
    // Whether it still waits for its answer: its scrim's `open`.
    property bool asking: true
    // Whether its time runs. Off for a picture of it.
    property bool counting: root.timeout > 0 && root.visible && root.asking && !root.working
    // Its buttons: a `ButtonBar`, which the dialog sets in as one box, in its tone.
    property Item bar: null
    // What it is doing, once it is answered with something that takes a while: the words, after a
    // spinner, stand where its buttons were, which keep their room, so it keeps its size. Busy, it
    // takes no key and no press.
    property string busy: ""
    // Whether its spinner turns, and how many seconds into its turn it is. Off for a picture of it.
    property bool turning: root.working
    property real turned: 0
    // Lands the keyboard on the lead antagonist, so Enter backs out.
    property bool defaultCancel: false
    // What the keyboard starts on, unless set.
    property Item initialFocus: root.tabStops(asked)[0] ?? ((root.danger || root.defaultCancel) && root.bar?.leadAntagonist ? root.bar.leadAntagonist : root.bar?.lead ?? null)
    // What had the keyboard before it opened, given back when it closes.
    property Item returnFocus: null
    // Whether opening it takes the keyboard. Off only for a picture of a dialog, as in the
    // specimen, which leaves the keyboard where it is.
    property bool takesFocus: true
    // What lies behind its glass in its own window, which the glass blurs as it shows under the
    // scrim; null where the compositor blurs what is behind the window.
    property Item behind: null
    // The height of the room it is shown in, which holds it shorter.
    property real room: Infinity
    // How far its middle is scrolled, and how far it can be: the middle's content's height less
    // the room it shows.
    property alias contentY: flick.contentY
    readonly property real travel: Math.max(0, flick.contentHeight - flick.height)
    // How lit a lit kind's tube is, 0 to 1: its scrim strikes it on once it has landed.
    property real lit: 1

    readonly property bool working: root.busy !== ""
    // Whether it has buttons, or has something in their place.
    readonly property bool answered: root.bar !== null || root.working
    readonly property bool danger: root.tone === "Danger"
    readonly property bool tubeLit: !root.danger && (root.kind === "Warning" || root.kind === "Error")
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property string besides: root.caller === "" ? "" : root.besidesName(root.title, root.caller)
    // Who the head names: who asks, else the title, else what the kind is called.
    readonly property string heading: root.caller || root.title || (root.kind === "Info" ? "Information" : root.kind)
    // How far the head's pair of lines reaches past the tile above it when centred on it, which
    // the padding gives back above them, so the tile's top stays on the content's edge.
    readonly property real lift: root.besides === "" ? 0 : Math.floor((Tokens.type.heading.line + Tokens.type.body.line - Tokens.size.control_md) / 2)
    readonly property real padTop: Tokens.space.s32 - root.lift
    readonly property real padBottom: root.answered ? Tokens.space.s32 - (root.bar?.metrics ?? K.ButtonMetrics.of("Md")).padding : Tokens.space.s32
    // The tallest it may be: `aspect.dialog_tallest` of its width on a device pixel, or its room
    // less `space.s48` above and below.
    readonly property real tallest: Math.min(Math.floor(Tokens.size.dialog * Tokens.aspect.dialog_tallest[1] / Tokens.aspect.dialog_tallest[0] * root.dpr) / root.dpr, root.room - 2 * Tokens.space.s48)
    // The least it is: `aspect.dialog` of its width, on the grid.
    readonly property real least: Math.round(Tokens.size.dialog * Tokens.aspect.dialog[1] / Tokens.aspect.dialog[0] / Tokens.space.s4) * Tokens.space.s4
    readonly property var probe: ({
            role: "component",
            name: "Dialog",
            variant: root.tone,
            fixed: {
                width: true,
                height: false
            }
        })

    // What a program's title says besides its app's name: `kubaos-ui`'s `dialog::besides_name`.
    function besidesName(title: string, name: string): string {
        const said = title.trim();
        const app = name.trim();
        if (app === "")
            return said;
        if (said.toLowerCase() === app.toLowerCase())
            return "";
        if (!said.toLowerCase().startsWith(app.toLowerCase()))
            return said;
        const parted = /^(?: [-–—] |: )/.exec(said.slice(app.length));
        return parted ? said.slice(app.length + parted[0].length).trim() : said;
    }

    function relayout(): void {
        column.relayout();
    }

    onWorkingChanged: {
        column.schedule();
        // Its buttons and its field lose the keyboard as they go out of reach; the dialog keeps it.
        if (root.takesFocus && root.visible)
            (root.working ? root : root.initialFocus ?? root).forceActiveFocus();
    }
    onTallestChanged: column.schedule()
    onLeastChanged: column.schedule()
    onPadTopChanged: column.schedule()
    onPadBottomChanged: column.schedule()

    implicitWidth: Tokens.size.dialog
    implicitHeight: K.Look.snapUp(root.padTop + column.implicitHeight + root.padBottom, root.dpr)

    function takeFocus(): void {
        if (!root.takesFocus)
            return;
        root.returnFocus = root.Window.activeFocusItem;
        if (root.initialFocus)
            root.initialFocus.forceActiveFocus();
        else
            root.forceActiveFocus();
    }

    // The controls inside `item` that Tab stops on, in reading order.
    function tabStops(item: Item): var {
        const stops = [];
        for (const kid of item.children) {
            if (!kid.visible || !kid.enabled)
                continue;
            if (kid.activeFocusOnTab)
                stops.push(kid);
            else
                stops.push(...root.tabStops(kid));
        }
        return stops;
    }

    // Moves the keyboard `step` controls along, from what it asks for to the buttons, round from
    // the last to the first and back, and scrolls what it lands on into view.
    function cycle(step: int): void {
        if (root.working)
            return;
        const stops = [...root.tabStops(asked), ...(root.bar ? root.tabStops(root.bar) : [])];
        if (stops.length === 0)
            return;
        const at = stops.findIndex(item => item.activeFocus);
        const next = at < 0 ? 0 : (at + step + stops.length) % stops.length;
        stops[next].forceActiveFocus(step > 0 ? Qt.TabFocusReason : Qt.BacktabFocusReason);
        middle.reveal(stops[next]);
    }

    function giveFocusBack(): void {
        if (root.returnFocus)
            root.returnFocus.forceActiveFocus();
        root.returnFocus = null;
    }

    // Esc: its lead antagonist, else `dismissed`.
    function back(): void {
        if (root.working)
            return;
        if (root.bar?.leadAntagonist)
            root.bar.back();
        else
            root.dismissed();
    }

    onCountingChanged: {
        if (root.counting)
            root.remaining = root.timeout;
    }

    // HAZARD: timed by the clock and woken only as often as the bar's fill moves a device pixel.
    // An animation would draw every frame for as long as the dialog waits.
    Timer {
        id: clock

        property real opened: 0

        // The bar's pixels, no more often than a frame and often enough for the caption's seconds.
        interval: Math.max(16, Math.min(100, root.timeout * 1000 / Math.max(1, column.width * root.dpr)))
        repeat: true
        running: root.counting
        onRunningChanged: clock.opened = Date.now()
        onTriggered: {
            root.remaining = Math.max(0, root.timeout - (Date.now() - clock.opened) / 1000);
            if (root.remaining > 0)
                return;
            clock.stop();
            root.timedOut();
        }
    }

    onVisibleChanged: root.visible ? root.takeFocus() : root.giveFocusBack()
    Keys.onEscapePressed: root.back()
    Keys.onTabPressed: event => {
        root.cycle(1);
        event.accepted = true;
    }
    Keys.onBacktabPressed: event => {
        root.cycle(-1);
        event.accepted = true;
    }
    Keys.onPressed: event => {
        if (root.working) {
            event.accepted = true;
            return;
        }
        const focus = root.Window.activeFocusItem;
        if (focus && root.isInside(focus, asked)) {
            if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && !event.isAutoRepeat) {
                root.bar?.accept();
                event.accepted = true;
            }
            return;
        }
        event.accepted = middle.scrollByKey(event.key);
    }
    Component.onCompleted: {
        if (root.bar) {
            root.bar.parent = column;
            root.bar.inset = true;
            root.bar.tone = Qt.binding(() => root.tone);
            root.bar.enabled = Qt.binding(() => !root.working);
            root.bar.opacity = Qt.binding(() => root.working ? 0 : 1);
        }
        // A dialog loaded already visible never sees `visible` change. Its loader puts it in the
        // window after this, so it takes focus once that is done.
        if (root.visible)
            Qt.callLater(root.takeFocus);
    }

    // Whether `item` is `ancestor` or inside it.
    function isInside(item: Item, ancestor: Item): bool {
        for (let at = item; at; at = at.parent) {
            if (at === ancestor)
                return true;
        }
        return false;
    }

    K.Glass {
        anchors.fill: parent
        radius: Tokens.radius.content
        behind: root.behind
        dim: K.Look.alpha(Tokens.color.scrim, Tokens.opacity.scrim)
    }

    // A lit kind's tube along the start edge between its corners' curves, and the light it casts
    // inward over the head as far as the tile and the gap beyond it, at `opacity.tint`; the
    // dialog's edge cuts it. By day the tube is the kind's unlit glass and casts nothing.
    Item {
        id: neon

        readonly property bool warning: root.kind === "Warning"
        readonly property real burn: K.Look.signs * root.lit
        readonly property real reach: Tokens.space.s32 + Tokens.size.control_md + Tokens.space.s16

        anchors.fill: parent
        visible: root.tubeLit
        clip: true

        Rectangle {
            anchors.fill: parent
            radius: Tokens.radius.content
            visible: neon.burn > 0
            gradient: Gradient {
                orientation: Gradient.Horizontal

                GradientStop {
                    position: 0
                    color: K.Look.alpha(neon.warning ? Tokens.color.burn_warning : Tokens.color.burn_error, Tokens.opacity.tint * neon.burn)
                }

                GradientStop {
                    position: Math.min(1, neon.reach / Math.max(1, root.width))
                    color: "transparent"
                }
            }
        }

        Rectangle {
            readonly property color glass: neon.warning ? Tokens.color.warning_glass : Tokens.color.error_glass
            readonly property color core: neon.warning ? Tokens.color.warning_core : Tokens.color.error_core

            x: K.Look.hairline(root.dpr)
            y: Tokens.radius.content
            width: K.Look.stroke(Tokens.focus.tube, root.dpr)
            height: Math.max(0, root.height - 2 * Tokens.radius.content)
            radius: width / 2
            color: K.Look.mix(glass, core, neon.burn)
        }
    }

    // The head, the middle and the buttons on the content's edge: at least `least` tall, the room
    // that gains above the buttons, and at most `tallest`, the middle alone shorter than it needs
    // and scrolling.
    K.Layout {
        id: column

        x: Tokens.space.s32
        y: root.padTop
        width: Tokens.size.dialog - 2 * Tokens.space.s32
        fill: true
        probe: ({
                role: "layout",
                axis: "y",
                gap: 0,
                align: "start"
            })

        function arrange(kids: list<Item>): void {
            const dpr = column.dpr;
            const snapUp = v => K.Look.snapUp(v, dpr);
            const inner = column.width;
            const foot = kids.find(kid => kid === root.bar) ?? null;
            column.fit(head, inner, snapUp(inner));
            head.height = snapUp(head.implicitHeight);
            column.fit(headGap, inner, NaN);
            headGap.height = snapUp(headGap.implicitHeight);
            if (foot) {
                column.fit(foot, inner, snapUp(inner));
                foot.height = snapUp(foot.implicitHeight);
            }
            const footHeight = foot ? foot.height : root.working ? Tokens.size.control_md : 0;
            const fixed = root.padTop + head.height + headGap.height + footHeight + root.padBottom;
            const natural = middle.measure();
            middle.width = inner;
            middle.height = Math.min(natural, Math.max(0, root.tallest - fixed));
            spare.width = inner;
            spare.height = Math.max(0, root.least - fixed - middle.height);
            let y = 0;
            for (const kid of [head, headGap, middle, spare, ...(foot ? [foot] : [])]) {
                kid.x = 0;
                kid.y = y;
                y += kid.height;
            }
            if (root.working) {
                const at = foot ? foot.y : y;
                column.fit(work, inner, snapUp(inner));
                work.y = at;
                work.height = footHeight;
                y = at + footHeight;
            }
            column.implicitWidth = inner;
            column.implicitHeight = snapUp(y);
        }

        // Who asks: its tile beside its name, over what the title says besides.
        K.Row {
            id: head

            gap: Tokens.space.s12
            align: root.besides === "" ? "centre" : "start"

            // The tile, held at the top of a slot `lift` taller than it when the head's pair of
            // lines is centred on it.
            Item {
                implicitWidth: Tokens.size.control_md
                implicitHeight: Tokens.size.control_md + root.lift

                K.IconTile {
                    y: root.lift
                    size: "Md"
                    onDialog: true
                    name: root.caller
                    icon: root.icon || root.glyph || (root.caller === "" ? "app_window" : "")
                    source: root.picture
                }
            }

            K.Text {
                readonly property bool fillWidth: true

                visible: root.besides === ""
                text: root.heading
                style: Tokens.type.heading
                color: Tokens.color.on_surface
            }

            K.Stack {
                visible: root.besides !== ""
                fill: true

                K.Text {
                    text: root.caller
                    style: Tokens.type.heading
                    color: Tokens.color.on_surface
                }

                K.Text {
                    // All its room once it wraps.
                    readonly property bool fillWidth: lines.length > 1

                    text: root.besides
                    style: Tokens.type.body
                    color: Tokens.color.on_surface_variant
                }
            }
        }

        K.Gap {
            id: headGap

            space: Tokens.space.s16
        }

        // The body and what follows it, scrolling with no bar of its own when the dialog is
        // capped. Its room is on the content edge; what scrolls in it reaches out to the dialog's
        // sides, so a lit field's glow in it is never cut, and holds the `space.s24` above the
        // buttons under its end.
        Item {
            id: middle

            // Where the last key sent it, while it is still on its way there.
            property real heading: NaN

            // As tall as it would be whole: a note or a longer body lays the dialog out again.
            implicitHeight: words.implicitHeight

            // Lays the middle's content out across the dialog and gives its natural height.
            function measure(): real {
                words.room = Tokens.size.dialog;
                words.width = Tokens.size.dialog;
                words.relayout();
                flick.contentHeight = words.implicitHeight;
                return K.Look.snapUp(words.implicitHeight, column.dpr);
            }

            // Scrolls `item` into view, clear of the fades.
            function reveal(item: Item): void {
                if (!middle.isAncestorOf(item))
                    return;
                const at = item.mapToItem(words, 0, 0);
                const fade = Tokens.space.s16;
                if (at.y - fade < flick.contentY)
                    flick.contentY = Math.max(0, at.y - fade);
                else if (at.y + item.height + footRoom + fade > flick.contentY + flick.height)
                    flick.contentY = Math.min(flick.contentHeight - flick.height, at.y + item.height + footRoom + fade - flick.height);
            }

            readonly property real footRoom: root.answered ? Tokens.space.s24 : 0

            // Scrolls by a line, a page less a line, or to an end, from where the last key sent
            // it, so keys pressed quickly add up. Whether the key scrolled it.
            function scrollByKey(key: int): bool {
                const travel = flick.contentHeight - flick.height;
                if (travel <= 0)
                    return false;
                const line = Tokens.type.body.line;
                const from = isNaN(middle.heading) ? flick.contentY : middle.heading;
                let to;
                switch (key) {
                case Qt.Key_Up:
                    to = from - line;
                    break;
                case Qt.Key_Down:
                    to = from + line;
                    break;
                case Qt.Key_PageUp:
                    to = from - (flick.height - line);
                    break;
                case Qt.Key_PageDown:
                    to = from + (flick.height - line);
                    break;
                case Qt.Key_Home:
                    to = 0;
                    break;
                case Qt.Key_End:
                    to = travel;
                    break;
                default:
                    return false;
                }
                middle.heading = Math.min(travel, Math.max(0, to));
                glide.to = middle.heading;
                glide.restart();
                return true;
            }

            Item {
                id: scroller

                readonly property var probe: ({
                        role: "scroll"
                    })

                x: -Tokens.space.s32
                width: Tokens.size.dialog
                height: middle.height
                clip: true

                Flickable {
                    id: flick

                    anchors.fill: parent
                    contentWidth: width
                    boundsBehavior: Flickable.StopAtBounds
                    interactive: contentHeight > height
                    onMovementStarted: middle.heading = NaN

                    NumberAnimation {
                        id: glide

                        target: flick
                        property: "contentY"
                        duration: K.Motion.reduced ? 0 : Tokens.duration.medium
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Tokens.easing.standard
                        onFinished: middle.heading = NaN
                    }

                    K.Stack {
                        id: words

                        fill: true
                        leftPadding: Tokens.space.s32
                        rightPadding: Tokens.space.s32
                        bottomPadding: middle.footRoom

                        K.Text {
                            readonly property bool fillWidth: true

                            visible: !root.markup
                            text: root.body
                            style: root.noWrap ? Tokens.type.mono : Tokens.type.body
                            color: Tokens.color.on_surface_variant
                        }

                        K.Markup {
                            readonly property bool fillWidth: true

                            visible: root.markup
                            words: root.markup ? root.body : ""
                            color: Tokens.color.on_surface_variant
                        }

                        K.Gap {
                            visible: root.lists.length > 0
                            space: Tokens.space.s16
                        }

                        K.Stack {
                            visible: root.lists.length > 0
                            fill: true

                            Repeater {
                                model: root.lists

                                K.Text {
                                    required property string modelData

                                    text: modelData
                                    style: Tokens.type.body
                                    color: Tokens.color.on_surface
                                }
                            }
                        }

                        K.Gap {
                            visible: asked.children.length > 0
                            space: Tokens.space.s16
                        }

                        K.Slot {
                            id: asked

                            enabled: !root.working
                            visible: asked.children.length > 0
                        }

                        K.Gap {
                            visible: root.timeout > 0
                            space: Tokens.space.s16
                        }

                        K.CaptionedBar {
                            visible: root.timeout > 0
                            timed: true
                            value: root.timeout > 0 ? root.remaining / root.timeout : 0
                            icon: "timer"
                            caption: `Closes in ${Math.ceil(root.remaining)} s`
                        }
                    }
                }

                // The fades at an edge with more beyond it: the content fades in over `space.s16` under
                // the top while more is above, and out over the `space.s16` above the `space.s24` it
                // keeps clear of the buttons while more is below, each lifting over `micro` as that
                // end is reached. Only a middle that scrolls is drawn through the mask, which reads the
                // opacity of its colours alone.
                layer.enabled: flick.contentHeight > flick.height + 0.5
                layer.effect: MultiEffect {
                    maskEnabled: true
                    maskSource: fades
                    maskThresholdMin: 0.5
                    maskSpreadAtMin: 1
                }

                Item {
                    id: fades

                    property real above: flick.contentY > 0.5 ? 1 : 0
                    property real below: flick.contentY < flick.contentHeight - flick.height - 0.5 ? 1 : 0

                    width: scroller.width
                    height: scroller.height
                    visible: false
                    layer.enabled: true

                    Behavior on above {
                        NumberAnimation {
                            duration: Tokens.duration.micro
                        }
                    }

                    Behavior on below {
                        NumberAnimation {
                            duration: Tokens.duration.micro
                        }
                    }

                    Rectangle {
                        width: parent.width
                        height: Tokens.space.s16
                        gradient: Gradient {
                            GradientStop {
                                position: 0
                                color: K.Look.alpha(Tokens.color.scrim, 1 - fades.above)
                            }

                            GradientStop {
                                position: 1
                                color: Tokens.color.scrim
                            }
                        }
                    }

                    Rectangle {
                        y: Tokens.space.s16
                        width: parent.width
                        height: Math.max(0, parent.height - 2 * Tokens.space.s16 - middle.footRoom)
                        color: Tokens.color.scrim
                    }

                    Rectangle {
                        y: parent.height - Tokens.space.s16 - middle.footRoom
                        width: parent.width
                        height: Tokens.space.s16
                        gradient: Gradient {
                            GradientStop {
                                position: 0
                                color: Tokens.color.scrim
                            }

                            GradientStop {
                                position: 1
                                color: K.Look.alpha(Tokens.color.scrim, 1 - fades.below)
                            }
                        }
                    }

                    Rectangle {
                        y: parent.height - middle.footRoom
                        width: parent.width
                        height: middle.footRoom
                        color: K.Look.alpha(Tokens.color.scrim, 1 - fades.below)
                    }
                }
            }
        }

        // What the dialog's least height leaves over, above the buttons.
        Item {
            id: spare

            readonly property var probe: ({
                    role: "spacer",
                    fill: true
                })
        }

        // What a busy dialog is doing, at the start of its buttons' room and centred down it.
        Item {
            id: work

            readonly property bool fillWidth: true

            function relayout(): void {
                doing.relayout();
            }

            visible: root.working

            K.Row {
                id: doing

                y: K.Look.centre(work.height - doing.height, root.dpr)
                width: doing.implicitWidth
                height: doing.implicitHeight
                gap: Tokens.space.s12
                align: "centre"

                K.Spinner {
                    size: Tokens.icon.s20
                    running: root.turning
                    seconds: root.turned
                    color: root.danger ? Tokens.color.error : Tokens.color.primary
                }

                K.Text {
                    text: root.busy
                    style: Tokens.type.body
                    color: Tokens.color.on_surface_variant
                }
            }
        }
    }

    // A Danger dialog's edge: `error` at `opacity.danger_edge`, a device pixel inside its edge,
    // over the glass's ring.
    Rectangle {
        anchors.fill: parent
        visible: root.danger
        radius: Tokens.radius.content
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.alpha(Tokens.color.error, Tokens.opacity.danger_edge)
    }
}
