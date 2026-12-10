import QtQuick
import KubaOS.Components as K

// The button that opens a surface's shortcuts: `kubaos-ui`'s `shortcuts::shortcuts_button`. A Text
// `IconButton`, md, with `info`, named by a tooltip with its key (Shortcuts, `?`), which stays away
// while the shortcuts are open. Open, the `Shortcuts` popover floats 8 above the button from its
// start (below where there is no room above), held inside the window or `within`, fading in over
// `long` (`emphasized_decel`) and out over `medium` (`emphasized_accel`); reduce motion fades it
// over `short`.
//
// It opens and closes on a press of the button, and closes on a press anywhere outside it. The
// surface hands its keys to `take` before its own handling: `?` anywhere opens or closes it, and
// Esc closes it first, so the surface takes Esc only once it is shut. The popover is drawn on the
// window's own content item, as a tooltip's card is, so no clipping panel cuts it.
Item {
    id: root

    // The groups, as `Shortcuts.groups` takes them.
    property var groups: []
    property bool open: false
    // The box the popover keeps inside, a panel, rather than the whole window.
    property Item within: null
    // What lies behind the popover's glass in its own window, as `Shortcuts.behind`.
    property Item behind: null
    // Whether the keyboard is on the button.
    readonly property bool focused: button.focused

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Where the popover floats: the window's content item.
    readonly property Item host: Window.window ? Window.window.contentItem : null

    // Takes a key the surface was handed: `?` opens or closes the shortcuts, Esc closes them while
    // they are open. Returns whether it took the key.
    function take(event: KeyEvent): bool {
        if (event.text === "?") {
            root.open = !root.open;
            return true;
        }
        if (event.key === Qt.Key_Escape && root.open) {
            root.open = false;
            return true;
        }
        return false;
    }

    // Puts the popover over the button, on whole device pixels: worked out after each frame drawn
    // while it is open, so it follows a panel sliding in.
    function place(): void {
        if (!root.host || !root.open)
            return;
        const at = root.mapToItem(root.host, 0, 0);
        const box = root.within ? root.within.mapToItem(root.host, 0, 0) : Qt.point(0, 0);
        const right = root.within ? box.x + root.within.width : root.host.width;
        const above = at.y - Tokens.space.s8 - card.height;
        const below = at.y + root.height + Tokens.space.s8;
        floater.x = K.Look.snap(Math.max(box.x, Math.min(at.x, right - card.width)), root.dpr);
        floater.y = K.Look.snap(above < box.y ? below : above, root.dpr);
    }

    implicitWidth: button.implicitWidth
    implicitHeight: button.implicitHeight
    onOpenChanged: root.place()

    Connections {
        target: root.open ? root.Window.window : null

        function onFrameSwapped() {
            root.place();
        }
    }

    K.IconButton {
        id: button

        icon: "info"
        label: "Shortcuts"
        kind: "Text"
        size: "Md"
        explained: true
        onActivated: root.open = !root.open

        K.Tooltip {
            title: "Shortcuts"
            combination: "?"
            within: root.within
            shown: !root.open && (button.pointerOver || button.focused)
        }
    }

    // A press anywhere outside the popover closes it, and still reaches what it was on.
    MouseArea {
        parent: root.host ?? root
        anchors.fill: parent
        z: 999
        enabled: root.open
        visible: root.open

        onPressed: mouse => {
            const inside = floater.contains(mapToItem(floater, mouse.x, mouse.y)) || button.contains(mapToItem(button, mouse.x, mouse.y));
            if (!inside)
                root.open = false;
            mouse.accepted = false;
        }
    }

    Item {
        id: floater

        // A floating popover is no part of the page the geometry check reads.
        readonly property bool overlay: true

        parent: root.host ?? root
        z: 1000
        width: card.width
        height: card.height
        visible: floater.opacity > 0 && root.visible
        opacity: root.open ? 1 : 0

        Behavior on opacity {
            NumberAnimation {
                duration: K.Motion.reduced ? Tokens.duration.short : root.open ? Tokens.duration.long : Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Motion.reduced ? Tokens.easing.standard : root.open ? Tokens.easing.emphasized_decel : Tokens.easing.emphasized_accel
            }
        }

        K.Shortcuts {
            id: card

            width: implicitWidth
            height: implicitHeight
            groups: root.groups
            behind: root.behind
        }
    }
}
