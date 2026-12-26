import QtQuick
import QtQuick.Effects
import Quickshell
import Quickshell.Widgets
import Quickshell.Services.SystemTray
import KubaOS.Components as K
import qs.services

// StatusNotifierItem tray. Left click activates, middle click secondary action, right click (or
// left on menu-only items) opens the app's menu, drawn as our own `Menu` on a `Popover` under the
// icon: a modal panel (`traymenu`), so a click elsewhere or Esc closes it and the keyboard moves
// in it. Each app's icon sits in a square as tall as a chip, flat on the glass, and dips as it is
// pressed.
//
// The ⋯ a narrow bar folds its quiet items into (`MoreItem`) opens the same menu on a list of its
// own (`openList`): the tray's apps, each opening its menu in place, then the other items.
BarItem {
    id: root

    required property QsWindow window

    // Whether an icon's RGBA `pixels` are grey and under an icon's 3:1 on the bar's surface: their
    // opaque pixels' average, with little colour in it. A coloured icon's average can be dull
    // while its pixels aren't, so colour rules it out.
    function faint(pixels: var): bool {
        let r = 0, g = 0, b = 0, count = 0, spread = 0;
        for (let i = 0; i < pixels.length; i += 4) {
            if (pixels[i + 3] < 128)
                continue;
            r += pixels[i];
            g += pixels[i + 1];
            b += pixels[i + 2];
            spread += Math.max(pixels[i], pixels[i + 1], pixels[i + 2]) - Math.min(pixels[i], pixels[i + 1], pixels[i + 2]);
            count += 1;
        }
        if (count === 0)
            return false;
        // design-allow(colour): the average measured from an app's own pixels, not a colour we draw.
        const average = Qt.rgba(r / count / 255, g / count / 255, b / count / 255, 1);
        const grey = spread / count / 255 < 0.2;
        return grey && K.Look.contrast(average, K.Tokens.color.surface) < 3;
    }

    // The item whose menu is open, or none, and the submenus opened in it, the one shown last.
    property var menuItem: null
    property var trail: []
    // The bar items listed under the apps, while the menu is the ⋯'s, or null.
    property var listed: null
    readonly property bool menuOpen: root.menuItem !== null || root.listed !== null
    // Whether what shows is the ⋯'s own list, no app's menu opened from it yet.
    readonly property bool listing: root.listed !== null && root.trail.length === 0
    readonly property var submenu: root.trail.length > 0 ? root.trail[root.trail.length - 1] : null
    // Where the menu hangs from, under the icon, in the window's coordinates.
    property real anchorY: 0
    // The open menu's entries, as `Menu` takes them: a submenu's start with the way back.
    readonly property var entries: [...(root.submenu ? [
                {
                    text: "Back",
                    icon: "arrow_back"
                },
                {
                    separator: true
                }
            ] : []), ...(root.listing ? root.list : (opener.children?.values ?? []).map(entry => ({
                    text: entry.text,
                    submenu: entry.hasChildren,
                    checkable: entry.buttonType !== QsMenuButtonType.None,
                    checked: entry.checkState === Qt.Checked,
                    enabled: entry.enabled,
                    separator: entry.isSeparator
                })))]
    // The ⋯'s list: the apps, then the bar's own items.
    readonly property var list: {
        const faint = root.faintApps;
        const apps = SystemTray.items.values.map(item => ({
                    text: item.title || item.tooltipTitle || item.id,
                    picture: item.icon,
                    lifted: faint.includes(item),
                    submenu: item.hasMenu
                }));
        const items = (root.listed ?? []).map(item => ({
                    text: item.label,
                    icon: item.symbol
                }));
        return [...apps, ...(apps.length > 0 && items.length > 0 ? [
                {
                    separator: true
                }
            ] : []), ...items];
    }
    // The apps whose icons the bar draws in the content colour, which the ⋯'s list draws so too.
    property var faintApps: []
    // How many entries come before the app's own: the way back and its separator.
    readonly property int lead: root.submenu ? 2 : 0

    // Opens the menu of the `index`th item, under its icon.
    function openMenu(index: int): void {
        const entry = icons.itemAt(index);
        const window = root.window;
        if (!entry || !window || !entry.modelData.hasMenu)
            return;
        root.listed = null;
        // A press on the icon whose menu is open closes it.
        if (root.menuItem === entry.modelData && Panels.current === "traymenu") {
            root.closeMenu();
            return;
        }
        root.trail = [];
        root.menuItem = entry.modelData;
        root.hang(entry);
    }

    // Opens the ⋯'s list under it, the item `under`: every app, then the bar's `items`.
    function openList(under: Item, items: var): void {
        if (!root.window)
            return;
        if (root.listed !== null && Panels.current === "traymenu") {
            root.closeMenu();
            return;
        }
        root.trail = [];
        root.menuItem = null;
        root.listed = items;
        root.hang(under);
    }

    // Hangs the menu `space.s12` under `item`'s square, a chip tall whatever the item's own height.
    function hang(item: Item): void {
        const at = item.mapToItem(root.window.contentItem, 0, (item.height + K.Tokens.size.chip) / 2 + K.Tokens.space.s12);
        popover.x = Math.max(K.Tokens.space.s8, Math.min(at.x, root.window.width - K.Tokens.size.menu - K.Tokens.space.s8));
        root.anchorY = at.y;
        menu.currentIndex = -1;
        Panels.open("traymenu");
        menu.forceActiveFocus();
    }

    // Takes the `index`th of the ⋯'s list: an app's menu opens in its place, and an app with none, or
    // an item of the bar's, does what a click on it does.
    function takeListed(index: int): void {
        const apps = SystemTray.items.values;
        const app = apps[index];
        if (app?.hasMenu) {
            root.trail = [app.menu];
            menu.currentIndex = -1;
            menu.forceActiveFocus();
            return;
        }
        const item = app ? null : root.listed[index - apps.length - (apps.length > 0 ? 1 : 0)];
        root.closeMenu();
        if (app)
            app.activate();
        else
            item?.clicked();
    }

    // Back out of the submenu shown, or close the menu from its top.
    function back(): void {
        if (root.trail.length === 0) {
            root.closeMenu();
            return;
        }
        root.trail = root.trail.slice(0, -1);
        menu.currentIndex = -1;
        menu.forceActiveFocus();
    }

    function closeMenu(): void {
        root.menuItem = null;
        root.listed = null;
        root.trail = [];
        if (Panels.current === "traymenu")
            Panels.close();
    }

    // What the pointer is on: one app, not the tray.
    pointed: {
        for (let index = 0; index < icons.count; index++) {
            const entry = icons.itemAt(index);
            if (entry?.hovered && root.shows)
                return entry;
        }
        return null;
    }
    wanted: SystemTray.items.values.length > 0
    interactive: false
    spacing: 0
    padding: K.Tokens.space.s4

    Connections {
        target: Panels

        function onCurrentChanged(): void {
            if (Panels.current !== "traymenu") {
                root.menuItem = null;
                root.listed = null;
            }
        }
    }

    QsMenuOpener {
        id: opener

        menu: root.submenu ?? root.menuItem?.menu ?? null
    }

    // Over the frame's window, above everything in the bar.
    K.Popover {
        id: popover

        parent: root.window ? root.window.contentItem : root
        floating: true
        overDesktop: true
        menu: true
        fixedWidth: K.Tokens.size.menu
        // Under the icon. The menu's own room keeps it above the window's foot; this keeps it inside
        // a window too short for even that.
        y: Math.max(K.Tokens.space.s8, Math.min(root.anchorY, parent.height - height - K.Tokens.space.s8))
        // Nothing until the app's first entries arrive, so no bare surface shows while they load. A
        // submenu shows at once with its way back, so the menu, and the keyboard on it, never hide
        // between levels.
        shown: root.menuOpen && Panels.current === "traymenu" && (root.listing || root.trail.length > 0 || (opener.children?.values.length ?? 0) > 0)

        // Kept as they were while the menu fades out.
        Binding {
            target: menu
            property: "entries"
            value: root.entries
            when: popover.shown
            restoreMode: Binding.RestoreNone
        }

        K.Menu {
            id: menu

            // No lower than the window's foot, less the popover's padding; a longer menu scrolls.
            maxHeight: (root.window?.height ?? Infinity) - root.anchorY - K.Tokens.space.s8 - K.Tokens.space.s4 * 2
            onActivated: index => {
                if (root.listing) {
                    root.takeListed(index);
                    return;
                }
                if (index < root.lead) {
                    root.back();
                    return;
                }
                const entry = opener.children.values[index - root.lead];
                if (entry.hasChildren) {
                    root.trail = [...root.trail, entry];
                    menu.currentIndex = -1;
                    menu.forceActiveFocus();
                    return;
                }
                entry.triggered();
                root.closeMenu();
            }
            // Esc backs out one level, and closes the menu from its top.
            onDismissed: root.back()
        }
    }

    Repeater {
        id: icons

        model: SystemTray.items

        delegate: Item {
            id: entry

            required property SystemTrayItem modelData
            required property int index
            // What the bar's edge light reads of it.
            readonly property bool opens: true
            readonly property bool hovered: mouse.containsMouse
            readonly property bool down: mouse.pressed

            implicitWidth: K.Tokens.size.chip
            implicitHeight: K.Tokens.size.chip

            Item {
                id: picture

                anchors.fill: parent
                scale: entry.down ? K.Tokens.scale.press_dip : 1

                Behavior on scale {
                    NumberAnimation {
                        duration: K.Tokens.duration.micro
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: K.Tokens.easing.standard
                    }
                }
            }

            IconImage {
                id: glyph

                parent: picture
                x: (K.Tokens.size.chip - K.Tokens.icon.s16) / 2
                y: (K.Tokens.size.chip - K.Tokens.icon.s16) / 2
                implicitSize: K.Tokens.icon.s16
                source: entry.modelData.icon
                asynchronous: true
                visible: !reader.faint
                // A texture for the ink below to take its shape from, only while it is faint.
                layer.enabled: reader.faint
            }

            // A grey icon that would vanish into the bar is drawn in the content colour exactly, as
            // the bar's own symbols are: the colour, in the icon's shape. A colourising effect
            // keeps the drawing's own lightness, so it can't land on the colour. None of this
            // exists while the icon reads on its own.
            Loader {
                parent: picture
                x: glyph.x
                y: glyph.y
                width: glyph.width
                height: glyph.height
                active: reader.faint

                sourceComponent: MultiEffect {
                    source: ink
                    maskEnabled: true
                    maskSource: glyph
                    maskThresholdMin: 0.5
                    maskSpreadAtMin: 1

                    Rectangle {
                        id: ink

                        width: glyph.width
                        height: glyph.height
                        visible: false
                        layer.enabled: true
                        color: K.Tokens.color.on_surface
                    }
                }
            }

            // Reads the icon's pixels once each time it changes, never per frame: whether the app
            // drew it grey and close to the bar's own surface (a GTK symbolic icon, drawn dark for
            // a light theme), under the 3:1 an icon needs. A coloured icon keeps its colours.
            Canvas {
                id: reader

                property bool faint: false

                Component.onDestruction: root.faintApps = root.faintApps.filter(app => app !== entry.modelData)
                onFaintChanged: root.faintApps = reader.faint ? [...root.faintApps, entry.modelData] : root.faintApps.filter(app => app !== entry.modelData)
                // The icon whose pixels are loaded, unloaded when the next one arrives, so an app
                // that changes its icon often doesn't fill the cache.
                property url loaded: ""

                // Loads `source`, keeping the last reading until its pixels are in: the layer
                // doesn't flicker off and on with every update of the icon.
                function read(source: url): void {
                    if (reader.loaded.toString() !== "")
                        reader.unloadImage(reader.loaded);
                    reader.loaded = source;
                    if (source.toString() !== "")
                        reader.loadImage(source);
                }

                width: K.Tokens.icon.s16
                height: K.Tokens.icon.s16
                opacity: 0
                onImageLoaded: requestPaint()
                onPaint: {
                    const ctx = getContext("2d");
                    ctx.clearRect(0, 0, width, height);
                    if (!isImageLoaded(reader.loaded))
                        return;
                    ctx.drawImage(reader.loaded, 0, 0, width, height);
                    reader.faint = root.faint(ctx.getImageData(0, 0, width, height).data);
                }

                Connections {
                    target: entry.modelData

                    function onIconChanged(): void {
                        reader.read(entry.modelData.icon);
                    }
                }

                Component.onCompleted: reader.read(entry.modelData.icon)
            }

            MouseArea {
                id: mouse

                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton | Qt.MiddleButton | Qt.RightButton
                cursorShape: Qt.PointingHandCursor
                // A wheel's notch is 120 (Qt's QWheelEvent::angleDelta).
                onWheel: wheel => entry.modelData.scroll(wheel.angleDelta.y / 120, false)
                onClicked: mouse => {
                    const item = entry.modelData;
                    if (mouse.button === Qt.MiddleButton) {
                        item.secondaryActivate();
                    } else if (mouse.button === Qt.LeftButton && !item.onlyMenu) {
                        item.activate();
                    } else if (item.hasMenu) {
                        root.openMenu(entry.index);
                    }
                }
            }

            K.Hint {
                text: entry.modelData.tooltipTitle || entry.modelData.title
                shown: text !== "" && mouse.containsMouse
            }
        }
    }
}
