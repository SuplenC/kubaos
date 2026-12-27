import QtQuick
import KubaOS.Components as K
import "words.js" as Words

// The Action panel, Ctrl+K: the selected row's Actions as a `Menu` on a `Popover`, the Item's own
// first, then the Contributed ones of each Extension after a separator, with their keys. Menu.qml
// gives it the keys; the pointer picks too.
//
// It is never taller than `maxHeight`, the room Menu.qml gives it: more Actions than that scroll,
// a whole number of them in view. The keys keep the Action Enter runs in view; the pointer never
// scrolls it, so the one it is on stays under it.
Item {
    id: panel

    // Each `{title, group, shortcut}`, as `KotodamaSearch.actions` gives them; none closes it.
    property var actions: []
    // The Action Enter runs.
    property int current: 0
    // The tallest it grows.
    property real maxHeight: Infinity
    // What lies behind its glass.
    property Item behind: null
    // How far it has to rise as it opens, and sinks as it closes.
    property real travel: 0

    // The Actions last shown, which stay on it while it fades out.
    property var listed: []
    readonly property bool shown: panel.actions.length > 0
    // How far its Actions are scrolled, and its height with room for all of them.
    property alias contentY: menu.contentY
    readonly property real fullHeight: menu.contentHeight + popover.insetY * 2
    // `listed` as the menu's entries, and each Action's place among them.
    readonly property var entries: {
        const entries = [];
        panel.listed.forEach((action, index) => {
            if (index > 0 && action.group !== panel.listed[index - 1].group)
                entries.push({
                    separator: true
                });
            entries.push({
                text: action.title,
                shortcut: index === 0 ? ["↵"] : Words.shortcutKeys(action.shortcut)
            });
        });
        return entries;
    }
    readonly property var places: panel.entries.reduce((places, entry, at) => entry.separator ? places : places.concat(at), [])

    // The pointer chose Action `n`.
    signal picked(int n)

    // Scrolls the Action Enter runs into view.
    function reveal(): void {
        menu.reveal();
    }

    implicitWidth: popover.implicitWidth
    implicitHeight: popover.implicitHeight
    onActionsChanged: {
        if (panel.actions.length === 0)
            return;
        panel.listed = panel.actions;
        menu.pointed = false;
        menu.currentIndex = panel.places[panel.current] ?? -1;
    }
    onCurrentChanged: menu.currentIndex = panel.places[panel.current] ?? -1

    K.Popover {
        id: popover

        floating: true
        shown: panel.shown
        behind: panel.behind
        menu: true
        fixedWidth: panel.width
        transform: Translate {
            y: panel.shown ? 0 : panel.travel

            Behavior on y {
                id: rise

                NumberAnimation {
                    duration: rise.targetValue === 0 ? K.Tokens.duration.short : K.Tokens.duration.micro
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: rise.targetValue === 0 ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.emphasized_accel
                }
            }
        }

        K.Menu {
            id: menu

            activeFocusOnTab: false
            pointerScrolls: false
            entries: panel.entries
            // As many items as fit whole.
            maxHeight: Math.floor((panel.maxHeight - popover.insetY * 2) / K.Tokens.size.control_sm) * K.Tokens.size.control_sm
            // The pointer moved it.
            onCurrentIndexChanged: {
                const at = panel.places.indexOf(menu.currentIndex);
                if (at >= 0)
                    panel.current = at;
            }
            onActivated: index => panel.picked(panel.places.indexOf(index))
        }
    }
}
