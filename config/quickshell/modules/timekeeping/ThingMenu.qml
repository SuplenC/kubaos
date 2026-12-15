import QtQuick
import KubaOS.Components as K
import qs.services
import "keeping.js" as Keeping

// A thing's menu, a `Menu` on a `Popover` floating over the window at the pointer: Rename, Pin to
// the bar or Unpin for a countdown, then Remove. Esc or a press anywhere else closes it.
Item {
    id: root

    // The thing it is open for, or null while it is closed.
    property var thing: null
    // What had the keyboard before the menu took it, given back when it closes.
    property Item returnTo: null
    // Where it opened, in the window's content coordinates.
    property point at: Qt.point(0, 0)

    readonly property bool open: root.thing !== null
    // The thing its entries are of, kept while the menu fades out.
    property var drawn: null

    // Rename: the sheet asks for the name, once the menu has closed.
    signal renameAsked(var thing)

    // Opens `thing`'s menu with its corner at `at`, in the window's content coordinates.
    function show(thing: var, at: point): void {
        const window = root.Window.window;
        if (!window)
            return;
        root.returnTo = window.activeFocusItem;
        root.parent = window.contentItem;
        root.thing = thing;
        root.at = at;
        menu.currentIndex = 0;
        menu.forceActiveFocus();
    }

    function close(): void {
        root.thing = null;
        const back = root.returnTo;
        root.returnTo = null;
        if (back)
            back.forceActiveFocus();
    }

    // HAZARD: read what was picked before closing. Closing clears the thing.
    function take(index: int): void {
        const thing = root.thing;
        const what = Keeping.menuEntries(thing)[index]?.take ?? "";
        root.close();
        if (what === "rename")
            root.renameAsked(thing);
        else if (what !== "")
            Time.keep(what, thing.key, "");
    }

    onThingChanged: {
        if (root.thing)
            root.drawn = root.thing;
    }
    anchors.fill: parent
    visible: root.open || popover.opacity > 0
    z: 998

    // The thing changed while its menu shows: the menu shows it as it is now. Gone, it takes the
    // menu with it.
    Connections {
        target: Time

        function onThingsChanged(): void {
            if (!root.thing)
                return;
            const now = Time.things.find(each => each.key === root.thing.key);
            if (now)
                root.thing = now;
            else
                root.close();
        }
    }

    MouseArea {
        anchors.fill: parent
        enabled: root.open
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onPressed: root.close()
    }

    K.Popover {
        id: popover

        readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

        floating: true
        menu: true
        shown: root.open
        fixedWidth: K.Tokens.size.menu
        // At the pointer, kept inside the window `space.s8` from its edges.
        x: K.Look.snap(Math.max(K.Tokens.space.s8, Math.min(root.at.x, root.width - width - K.Tokens.space.s8)), dpr)
        y: K.Look.snap(Math.max(K.Tokens.space.s8, Math.min(root.at.y, root.height - height - K.Tokens.space.s8)), dpr)

        K.Menu {
            id: menu

            entries: root.drawn ? Keeping.menuEntries(root.drawn) : []
            onActivated: index => root.take(index)
            onDismissed: root.close()
        }
    }
}
