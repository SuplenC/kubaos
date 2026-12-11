import QtQuick
import KubaOS.Components as K

// A new notification in the popup stack, two lines and quiet, on the shell's glass: the app's symbol
// on a small icon tile (or, for several from one app, their count in the symbol's place), the title
// over one line of the body, and the app and the time at its end. It has no unread dot: a popup is
// new by being one.
//
// Under the pointer it stays two lines and only its dismiss appears, over the app and the time. A
// click or Enter opens it in place into the `NotificationCard` it stands for (`openRequested`); a
// second click on its words or Esc folds it, its chevron unfolds text that is cut off, and Delete
// dismisses it. Its owner keeps `open`, one
// popup at a time, and folds it at a click anywhere else.
//
// Its time left runs down along its foot while it is `counting`, held while the pointer is on it
// or it is open, and it says when it is up (`timedOut`).
Item {
    id: root

    property string appName
    // The tile's symbol, and the app's icon over it. The notification's image is its card's.
    property string icon: "notifications"
    property string appIcon
    property string photo
    // The day and time it came.
    property string when
    // How many notifications it stands for; past one, the count takes the symbol's place.
    property int count: 1
    property bool unread: false
    property string summary
    // The body as plain words.
    property string body
    // The main action's label, "" for none, and the other actions' labels, in order.
    property string mainAction
    property var otherActions: []
    // Whether it is its card; the owner keeps it.
    property bool open: false
    // Whether the keyboard is on it.
    property bool selected: root.activeFocus
    // `hovered`: the pointer's look whatever the pointer does, the specimen's view of it.
    property string preview: ""
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    // Its timer: whether it runs, whether something besides the pointer holds it (the pointer on
    // another popup of its stack), how long it takes in ms, and the share of it left.
    property bool counting: false
    property bool held: false
    property alias timeout: left.duration
    property alias remaining: left.remaining

    // Whether the card it opened into shows its whole text; folding the popup folds it too.
    property bool unfolded: false
    readonly property bool pointed: hover.hovered
    // Its dismiss in the app and the time's place.
    readonly property bool dismissable: root.pointed || root.selected || root.preview === "hovered"
    readonly property real radius: K.Look.nested(K.Tokens.radius.surface, K.Tokens.space.s8)
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // How far it has opened (0 -> 1).
    property real opening: root.open ? 1 : 0
    // With reduce motion it takes its height at once and what it shows fades in.
    property real faded: 1
    readonly property var probe: ({
            role: "component",
            name: "NotificationPopup",
            variant: root.count > 1 ? "count" : "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    // A right-click asks for its menu, at the pointer in the window's coordinates.
    signal menuRequested(point at)
    signal openRequested(bool open)
    signal dismissRequested
    signal mainPicked
    signal otherPicked(int index)
    signal markReadPicked
    // Its time is up.
    signal timedOut

    // What Esc does: folds it if it is open. Whether it did, so Esc goes on to what holds it.
    function foldBack(): bool {
        if (!root.open)
            return false;
        root.openRequested(false);
        return true;
    }

    // Its time from the whole again, as for a newer notification taking it.
    function restart(): void {
        left.restart();
    }

    implicitHeight: K.Look.snap(face.height + (card.implicitHeight - face.height) * root.opening, root.dpr)
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: `${root.appName || "Notification"}: ${root.summary}`

    onOpenChanged: {
        if (!root.open)
            root.unfolded = false;
        if (K.Motion.reduced)
            fade.restart();
    }

    Keys.onPressed: event => {
        if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
            event.accepted = true;
            if (!event.isAutoRepeat)
                root.openRequested(!root.open);
        } else if (event.key === Qt.Key_Delete) {
            event.accepted = true;
            if (!event.isAutoRepeat)
                root.dismissRequested();
        } else if (event.key === Qt.Key_Escape) {
            event.accepted = root.foldBack();
        }
    }

    Behavior on opening {
        NumberAnimation {
            duration: K.Motion.reduced ? K.Tokens.duration.instant : root.open ? K.Tokens.duration.medium : K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: root.open ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.standard_accel
        }
    }

    NumberAnimation {
        id: fade

        target: root
        property: "faded"
        from: 0
        to: 1
        duration: K.Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard
    }

    HoverHandler {
        id: hover

        cursorShape: root.open ? Qt.ArrowCursor : Qt.PointingHandCursor
    }

    K.Glass {
        anchors.fill: parent
        radius: root.radius
    }

    // Under the dismiss and the card it opens into, which take their own clicks. While the card
    // fades in, its words fold it here: the band is the card's.
    MouseArea {
        readonly property real wordsTop: K.Tokens.space.s8 + K.Tokens.size.control_sm + K.Tokens.space.s8

        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: mouse => {
            if (mouse.button === Qt.RightButton)
                root.menuRequested(mapToItem(null, mouse.x, mouse.y));
            else if (!root.open || mouse.y >= wordsTop)
                root.openRequested(!root.open);
        }
    }

    // What it shows, cut to its height as that moves.
    Item {
        anchors.fill: parent
        clip: root.opening > 0 && root.opening < 1

        // The two lines, which give way to the card in the first quarter of the opening. Faded as
        // one picture, so nothing shows through what it lies on.
        Item {
            id: face

            width: root.width
            height: K.Tokens.space.s8 * 2 + Math.max(K.Tokens.size.control_sm, lines.height)
            opacity: Math.max(0, 1 - root.opening * 4) * root.faded
            visible: opacity > 0
            layer.enabled: opacity > 0 && opacity < 1

            K.IconTile {
                id: tile

                x: K.Tokens.space.s12
                y: K.Look.centre(face.height - height, root.dpr)
                size: "Sm"
                icon: root.icon
                source: root.appIcon
                count: root.count
            }

            Item {
                id: lines

                readonly property real room: Math.max(0, end.x - K.Tokens.space.s12 - x)

                x: tile.x + tile.width + K.Tokens.space.s12
                y: K.Look.centre(face.height - height, root.dpr)
                width: room
                height: K.Tokens.type.label.line + K.Tokens.type.small.line

                K.Text {
                    room: lines.room
                    maximumLines: 1
                    text: root.summary
                    style: K.Tokens.type.label
                }

                K.Text {
                    y: K.Tokens.type.label.line
                    room: lines.room
                    maximumLines: 1
                    text: root.body
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                }
            }

            // The app and the time, or the dismiss in their place.
            Item {
                id: end

                x: face.width - K.Tokens.space.s8 - width
                y: K.Look.centre(face.height - height, root.dpr)
                width: Math.max(K.Tokens.size.control_sm, meta.width)
                height: K.Tokens.size.control_sm

                K.Text {
                    id: meta

                    x: end.width - width
                    y: K.Look.centre(end.height - height, root.dpr)
                    text: `${root.appName || "Notification"} · ${root.when}`
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                    opacity: 1 - dismiss.opacity
                }

                K.IconButton {
                    id: dismiss

                    objectName: "dismiss"
                    x: end.width - width
                    icon: "close"
                    label: root.count > 1 ? qsTr("Dismiss all %1").arg(root.count) : qsTr("Dismiss")
                    kind: "Text"
                    size: "Sm"
                    activeFocusOnTab: false
                    opacity: root.dismissable ? 1 : 0
                    visible: opacity > 0
                    onActivated: root.dismissRequested()

                    Behavior on opacity {
                        NumberAnimation {
                            duration: K.Tokens.duration.short
                            easing.type: Easing.BezierSpline
                            easing.bezierCurve: K.Tokens.easing.standard
                        }
                    }
                }
            }
        }

        // The card it opens into, on its own glass, shown from the opening's first quarter on.
        K.NotificationCard {
            id: card

            objectName: "card"
            width: root.width
            height: implicitHeight
            opacity: Math.max(0, Math.min(1, (root.opening - 0.25) / 0.5)) * root.faded
            visible: opacity > 0
            layer.enabled: opacity > 0 && opacity < 1
            clear: true
            dot: false
            takesClicks: false
            unfolded: root.unfolded
            appName: root.appName
            icon: root.icon
            appIcon: root.appIcon
            photo: root.photo
            when: root.when
            count: root.count
            unread: root.unread
            summary: root.summary
            body: root.body
            mainAction: root.mainAction
            otherActions: root.otherActions
            onMenuRequested: at => root.menuRequested(at)
            onWordsClicked: root.openRequested(false)
            onUnfoldRequested: open => root.unfolded = open
            onDismissRequested: root.dismissRequested()
            onMainPicked: root.mainPicked()
            onOtherPicked: index => root.otherPicked(index)
            onMarkReadPicked: root.markReadPicked()
        }
    }

    TimeLeft {
        id: left

        objectName: "timeLeft"
        x: K.Tokens.space.s12
        y: root.height - height
        whole: root.width - K.Tokens.space.s12 * 2
        running: root.counting
        held: root.held || root.pointed || root.open
        onFinished: root.timedOut()
    }

    K.FocusRing {
        shown: root.selected
        signs: root.signs
        controlRadius: root.radius
    }
}
