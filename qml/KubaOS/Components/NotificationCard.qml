import QtQuick
import KubaOS.Components as K

// One notification, the same card in the popup stack, the bell's peek and the notifications panel,
// from plain values: what feeds it a notification and runs its actions is the shell's.
//
// A header band says who it is from and when: the app's icon (or the notification's image) on a
// small icon tile, an accent dot on its corner while unread, its name, the stack's count, and the
// day and time it came; at the band's far corner the dismiss button, shown while the pointer is on
// the card or the keyboard is, and before it a chevron while the text is cut off. Under it, across
// the whole card, the summary, two lines of the body, then the buttons: the main action filled,
// the others as text after it, and Mark read while it is unread, unless the sender offers its own.
//
// A click, Enter or Space unfolds cut-off text to the whole of it (`unfoldRequested`), or asks for
// a stack to open where a stack opens (`expandRequested`); Esc folds it again. Its owner keeps
// `unfolded`, one card at a time. A card with nothing to unfold takes no click, and a click never
// runs an action: the buttons do, and Shift+Enter runs the main one (`runMain`).
//
// As a `popup` it runs its time left down along its foot while it is `counting`, held while the
// pointer is on it, and says when it is up (`timedOut`).
Item {
    id: root

    property string appName
    // The tile's symbol, and the app's icon and the notification's image drawn over it.
    property string icon: "notifications"
    property string appIcon
    property string photo
    // The day and time it came.
    property string when
    // How many notifications the card stands for; past one it is a stack.
    property int count
    readonly property bool stacked: root.count > 1
    property bool unread: false
    // Whether its tile carries the unread dot: where read and unread sit side by side. A popup is new
    // by being one.
    property bool dot: !root.popup
    property bool critical: false
    property bool selected: false
    property bool popup: false
    property string summary
    // The body as plain words.
    property string body
    // The main action's label, "" for none, and the other actions' labels, in order.
    property string mainAction
    property var otherActions: []
    // Whether a click asks for the stack to open rather than unfolding its newest.
    property bool opens: false
    // Whether the whole text shows; the owner keeps it.
    property bool unfolded: false
    // How far it is unfolded (0 -> 1), moved by `unfolded`; a sample pins it part way.
    property alias unfolding: words.progress
    // Whether a click on it is its own; in a popup that opened into it, one on its words is the
    // popup's (`wordsClicked`) and only its chevron unfolds it.
    property bool takesClicks: true
    // Nothing of its own behind its words: the popup it opened in is its surface.
    property bool clear: false
    // How far it has risen from lying flat to the ladder's step 2 (0 -> 1), as a group's preview
    // lifts it; the group casts its shadow.
    property real lift: 0
    // What its focus ring is drawn in when not itself, a box as big as the card: a stack's, under
    // the edges tucked behind the card, so a lit card's glow never washes over them.
    property Item glow: null
    // A state shown whatever the pointer does, `hovered` or `pressed`: the specimen's view of them.
    property string preview: ""
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    // A popup's timer: whether it runs, whether something besides the pointer holds it (its open
    // menu), how long it takes in ms, and the share of it left.
    property bool counting: false
    property bool held: false
    property alias timeout: left.duration
    property alias remaining: left.remaining

    // Whether it has a Mark read button of its own: while unread, unless the sender offers one,
    // as a chat app does, whose action tells the app too, so two never sit side by side.
    readonly property bool marksRead: root.unread && ![root.mainAction, ...root.otherActions].some(text => /^mark (as )?read$/i.test(text.trim()))

    // The lines of the summary and of the body shown while folded.
    readonly property int foldedLines: 2
    readonly property bool foldable: words.fullHeight > words.foldedHeight
    readonly property bool clickable: (root.opens && root.stacked) || root.foldable
    // The pointer is on the card, its buttons included, which take their own hover.
    readonly property bool pointed: hover.hovered
    readonly property string ground: root.critical ? "error_container" : "surface_container"
    readonly property color fill: root.clear ? "transparent" : K.Look.mix(K.Tokens.color[root.ground], K.Tokens.color[K.Look.lifted(root.ground)], root.lift)
    readonly property color fg: root.critical ? K.Tokens.color.on_error_container : K.Tokens.color.on_surface
    readonly property color fgMuted: root.critical ? K.Look.alpha(K.Tokens.color.on_error_container, K.Tokens.opacity.subdued_text) : K.Tokens.color.on_surface_variant
    readonly property real radius: K.Look.nested(K.Tokens.radius.surface, K.Tokens.space.s8)
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The band's inset from the card's top and from its corner: the dismiss button sits as close
    // to the corner as the curve lets it, so the words below keep the room.
    readonly property int band: K.Tokens.space.s8
    readonly property var probe: ({
            role: "component",
            name: "NotificationCard",
            variant: [root.critical ? "critical" : "", root.stacked ? "stack" : "", root.popup ? "popup" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    // A right-click on the card asks for its menu, at the pointer in the window's coordinates.
    signal menuRequested(point at)
    signal expandRequested
    signal unfoldRequested(bool open)
    // A click under its band, where it takes none of its own.
    signal wordsClicked
    signal dismissRequested
    signal mainPicked
    signal otherPicked(int index)
    signal markReadPicked
    // The popup's time is up.
    signal timedOut

    // What a click, Enter or Space does.
    function press(): void {
        if (root.opens && root.stacked)
            root.expandRequested();
        else if (root.foldable)
            root.unfoldRequested(!root.unfolded);
    }

    // What Shift+Enter does: runs the main action. Whether there was one.
    function runMain(): bool {
        if (root.mainAction === "")
            return false;
        root.mainPicked();
        return true;
    }

    // What Esc does: folds the card if it is unfolded. Whether it did, so Esc goes on to close what
    // holds the card otherwise.
    function foldBack(): bool {
        if (!root.unfolded)
            return false;
        root.unfoldRequested(false);
        return true;
    }

    // The popup's time from the whole again, as for a newer notification taking the card.
    function restart(): void {
        left.restart();
    }

    // Every height here is a binding, never a layout pass: a list places the cards after this one
    // by its height as it arrives, and doesn't move them for a change while they slide in.
    implicitHeight: K.Look.snapUp(words.y + words.height + K.Tokens.space.s12, root.dpr)
    Accessible.role: root.clickable ? Accessible.Button : Accessible.Grouping
    Accessible.name: root.summary

    Keys.onPressed: event => {
        const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space;
        if (enter && event.key !== Qt.Key_Space && (event.modifiers & Qt.ShiftModifier)) {
            event.accepted = true;
            if (!event.isAutoRepeat)
                root.runMain();
        } else if (enter) {
            event.accepted = true;
            if (!event.isAutoRepeat)
                root.press();
        } else if (event.key === Qt.Key_Escape) {
            event.accepted = root.foldBack();
        }
    }

    HoverHandler {
        id: hover

        cursorShape: root.clickable ? Qt.PointingHandCursor : Qt.ArrowCursor
    }

    // Flat, its fill alone; risen, the step's rim inside its edge.
    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: root.fill
        border.width: root.lift > 0 ? K.Look.hairline(root.dpr) : 0
        border.color: K.Look.over(K.Look.alpha(K.Look.rim(root.fg), root.lift), root.fill)
    }

    // The state layer of a card a click does something on. Its own buttons take the pointer
    // instead, and leave the card at rest under them.
    K.Pressable {
        id: face

        readonly property bool over: (root.pointed && !dismiss.hovered && !buttonsHover.hovered) || root.preview === "hovered"

        anchors.fill: parent
        enabled: root.clickable
        activeFocusOnTab: false

        K.ControlFace {
            control: face
            radius: root.radius
            hover: root.clickable && face.over ? 1 : 0
            press: root.clickable && ((pointer.pressed && (pointer.pressedButtons & Qt.LeftButton) !== 0) || root.preview === "pressed") ? 1 : 0
        }
    }

    // Under the card's buttons, which take their own clicks.
    MouseArea {
        id: pointer

        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: mouse => {
            if (mouse.button === Qt.RightButton)
                root.menuRequested(mapToItem(null, mouse.x, mouse.y));
            else if (root.takesClicks)
                root.press();
            else if (mouse.y >= words.y)
                root.wordsClicked();
        }
    }

    // The header band, a small control tall: who it is from and when.
    K.IconTile {
        id: tile

        x: K.Tokens.space.s12
        y: root.band
        size: "Sm"
        icon: root.critical ? "warning" : root.icon
        source: root.appIcon
        photo: root.photo
        danger: root.critical
        lift: root.critical ? 0 : root.lift
    }

    K.Badge {
        objectName: "dot"
        x: K.Look.snap(tile.x + tile.width - width / 2, root.dpr)
        y: K.Look.snap(tile.y - height / 2, root.dpr)
        visible: root.unread && root.dot
        accent: true
    }

    // One line, cut where the band's room ends.
    K.Text {
        id: app

        x: tile.x + tile.width + K.Tokens.space.s8
        y: root.band + K.Look.centre(K.Tokens.size.control_sm - height, root.dpr)
        room: Math.max(0, chevron.x - K.Tokens.space.s8 - x - (count.visible ? count.width + K.Tokens.space.s8 : 0) - (time.visible ? time.width + K.Tokens.space.s8 : 0))
        maximumLines: 1
        text: root.appName || "Notification"
        style: K.Tokens.type.label
        color: root.fg
    }

    // How many the stack holds.
    K.Chip {
        id: count

        x: app.x + app.width + K.Tokens.space.s8
        y: root.band + K.Look.centre(K.Tokens.size.control_sm - height, root.dpr)
        visible: root.stacked
        text: String(root.count)
        lift: root.critical ? 0 : root.lift
    }

    K.Text {
        id: time

        x: (count.visible ? count.x + count.width : app.x + app.width) + K.Tokens.space.s8
        y: root.band + K.Look.centre(K.Tokens.size.control_sm - height, root.dpr)
        visible: text !== ""
        text: root.when
        style: K.Tokens.type.small
        color: root.fgMuted
    }

    // Down while folded, up while unfolded, in a box as big as the dismiss button's beside it,
    // which keeps its room with nothing to unfold, so a name is cut at one place on every card. It
    // says the card unfolds; the click is the card's, or its own where the card takes none.
    Item {
        id: chevron

        objectName: "chevron"
        x: dismiss.x - width
        y: root.band
        width: K.Tokens.size.control_sm
        height: K.Tokens.size.control_sm
        visible: root.foldable

        K.Icon {
            x: K.Look.centre(chevron.width - width, root.dpr)
            y: K.Look.centre(chevron.height - height, root.dpr)
            name: root.unfolded ? "expand_less" : "expand_more"
            size: K.ButtonMetrics.of("Sm").icon
            color: root.fgMuted
        }

        MouseArea {
            anchors.fill: parent
            enabled: !root.takesClicks
            onClicked: root.unfoldRequested(!root.unfolded)
        }
    }

    // Shown while the pointer is on the card or the keyboard is, its room kept at rest so the band
    // never moves.
    K.IconButton {
        id: dismiss

        x: root.width - root.band - width
        y: root.band
        visible: root.pointed || root.selected || root.preview !== ""
        icon: "close"
        label: root.stacked ? qsTr("Dismiss all %1").arg(root.count) : qsTr("Dismiss")
        kind: "Text"
        size: "Sm"
        activeFocusOnTab: false
        onActivated: root.dismissRequested()
    }

    // Under the band, across the card: the summary, the body, then the buttons.
    Item {
        id: words

        // The text's height with each part cut at `lines`.
        function textHeight(lines: real): real {
            const summaryHeight = summary.text !== "" ? Math.min(summary.laid.length, lines) * summary.style.line : 0;
            const bodyHeight = body.text !== "" ? Math.min(body.laid.length, lines) * body.style.line : 0;
            return summaryHeight + words.between + bodyHeight;
        }

        // The gap between the summary and the body, where it has both.
        readonly property int between: summary.text !== "" && body.text !== "" ? K.Tokens.space.s4 : 0
        readonly property real foldedHeight: words.textHeight(root.foldedLines)
        readonly property real fullHeight: words.textHeight(Infinity)
        // How far it is unfolded (0 -> 1). Only a fold or an unfold moves it, so a card that
        // arrives, or whose words change, takes its height at once.
        property real progress: root.unfolded ? 1 : 0
        // The whole text is laid out from the moment it starts unfolding until it has folded.
        readonly property bool open: words.progress > 0
        readonly property real textShown: words.foldedHeight + (words.fullHeight - words.foldedHeight) * words.progress
        readonly property bool hasButtons: root.mainAction !== "" || root.otherActions.length > 0 || root.marksRead
        readonly property real buttonsHeight: words.hasButtons ? K.Tokens.space.s12 + K.Tokens.size.control_sm : 0

        x: K.Tokens.space.s12
        y: root.band + K.Tokens.size.control_sm + K.Tokens.space.s8
        width: Math.max(0, root.width - K.Tokens.space.s12 * 2)
        height: words.textShown + words.buttonsHeight

        Behavior on progress {
            NumberAnimation {
                duration: K.Motion.reduced ? K.Tokens.duration.instant : root.unfolded ? K.Tokens.duration.medium : K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: root.unfolded ? K.Tokens.easing.standard_decel : K.Tokens.easing.standard_accel
            }
        }

        // The text, cut to what has unfolded so far while it moves.
        Item {
            id: wording

            width: words.width
            height: words.textShown
            clip: words.progress > 0 && words.progress < 1

            K.Text {
                id: summary

                visible: text !== ""
                room: words.width
                text: root.summary
                style: K.Tokens.type.body_strong
                color: root.fg
                maximumLines: words.open ? Math.max(summary.laid.length, 1) : root.foldedLines
            }

            K.Text {
                id: body

                objectName: "body"
                y: (summary.text !== "" ? summary.height : 0) + words.between
                visible: text !== ""
                room: words.width
                text: root.body
                style: K.Tokens.type.body
                color: root.fgMuted
                maximumLines: words.open ? Math.max(body.laid.length, 1) : root.foldedLines
            }
        }

        // With reduce motion the room takes its height at once and the words fade in.
        Connections {
            target: root

            function onUnfoldedChanged() {
                if (K.Motion.reduced)
                    faded.restart();
            }
        }

        NumberAnimation {
            id: faded

            target: wording
            property: "opacity"
            from: 0
            to: 1
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        // A filled main action's box starts on the text's edge; a row of text buttons starts its
        // first label there instead, its box reaching out into the padding as the peek's footer's.
        K.Row {
            id: buttons

            x: root.mainAction !== "" ? 0 : -K.ButtonMetrics.of("Sm").textPadding
            y: words.textShown + K.Tokens.space.s12
            visible: words.hasButtons
            gap: K.Tokens.space.s8
            probe: null

            HoverHandler {
                id: buttonsHover
            }

            K.Button {
                objectName: "main"
                visible: root.mainAction !== ""
                text: root.mainAction
                kind: root.critical ? "Danger" : "Filled"
                size: "Sm"
                activeFocusOnTab: false
                onActivated: root.mainPicked()
            }

            Repeater {
                model: root.otherActions

                delegate: K.Button {
                    required property string modelData
                    required property int index

                    objectName: `other${index}`
                    text: modelData
                    kind: "Text"
                    size: "Sm"
                    activeFocusOnTab: false
                    onActivated: root.otherPicked(index)
                }
            }

            K.Button {
                objectName: "markRead"
                visible: root.marksRead
                text: "Mark read"
                kind: "Text"
                size: "Sm"
                activeFocusOnTab: false
                onActivated: root.markReadPicked()
            }
        }
    }

    // A critical one stays until it is acted on, so it has no time left.
    TimeLeft {
        id: left

        objectName: "timeLeft"
        x: K.Tokens.space.s12
        y: root.height - height
        visible: root.popup && !root.critical
        whole: root.width - K.Tokens.space.s12 * 2
        running: root.counting
        held: root.held || root.pointed
        onFinished: root.timedOut()
    }

    // A ring drawn in `glow` lies under the card, which hides its line: the card draws that itself,
    // as the ring shows it.
    Rectangle {
        anchors.fill: parent
        visible: root.glow !== null && ring.visible
        opacity: ring.opacity
        radius: root.radius
        color: "transparent"
        border.width: K.Look.stroke(K.Tokens.focus.tube, root.dpr)
        border.color: ring.shownLine
    }

    K.FocusRing {
        id: ring

        parent: root.glow ?? root
        shown: root.selected
        hot: root.clickable
        signs: root.signs
        controlRadius: root.radius
    }
}
