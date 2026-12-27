import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// One of a list too long for radio rows or tabs: `kubaos-ui`'s `select::select`. Shut, it is a
// field's box showing the pick, and open the same box grows into its list, turning to the shell's
// glass; `inline`, it is words and a chevron in a line of text, its list a menu on a popover by
// them. The owner keeps the pick: bind `currentIndex`, handle `picked()`.
//
// The keyboard stays on the select throughout. Enter, Space, ↓ or ↑ opens it on its pick; open, ↑
// and ↓, Home and End and a letter move the highlight, Enter or Space picks, Esc or a press
// elsewhere closes it, and Tab closes it and moves on.
K.Pressable {
    id: root

    property list<string> options
    // By option, each optional: a symbol of its own, a short line under its words in the list, and
    // a quiet symbol at its row's end there.
    property list<string> icons
    property list<string> descriptions
    property list<string> trailing
    property int currentIndex: -1
    // What it shows while nothing is picked.
    property string placeholder: ""
    // A symbol before the value, where the pick has none of its own.
    property string icon: ""
    property bool inline: false
    // `Md`, or `Sm` in a list row.
    property string size: "Md"
    // Whether its list is open.
    property bool open: false
    // What lies behind its list in its own window, which the glass blurs, and whether nothing of
    // the window does: `Popover.behind` and `Popover.overDesktop`.
    property Item behind: null
    property bool overDesktop: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    // The widest it may grow, offered by its parent.
    property real room: Infinity
    // A sample's: how far open it is drawn, 0 to 1, its list in the page's flow, or -1; the option
    // highlighted there; and whether it grows up.
    property real drawn: -1
    property int drawnAt: 0
    property bool drawnUp: false

    signal picked(int index)

    readonly property bool fillWidth: !root.inline
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool sample: root.drawn >= 0
    // How far its box has grown into its list, 0 to 1; an inline one's list is there or it isn't.
    property real way: 0
    readonly property real shown: root.sample ? root.drawn : root.way
    // Over its window, out of whatever clips it: open, or folding.
    readonly property bool floats: !root.sample && (root.open || root.way > 0)
    // Its list is made the first time it opens.
    property bool made: root.sample
    // Where it is on its window, and whether its list is over it.
    property point at: Qt.point(0, 0)
    property bool up: root.drawnUp
    readonly property Item over: root.Window.window ? root.Window.window.contentItem : null
    readonly property K.Menu menu: grown.item?.menu ?? hung.item?.options ?? null

    // It folds over a pick.
    readonly property bool taking: root.menu !== null && root.menu.taken >= 0
    readonly property bool hasPick: root.currentIndex >= 0 && root.currentIndex < root.options.length
    readonly property string value: root.hasPick ? root.options[root.currentIndex] : root.placeholder
    readonly property string mark: root.icons[root.currentIndex] || root.icon
    readonly property var entries: root.options.map((option, index) => ({
                text: option,
                icon: root.icons[index] ?? "",
                description: root.descriptions[index] ?? "",
                trailing: root.trailing[index] ?? ""
            }))
    readonly property bool hasIcons: root.icons.some(name => name !== "")

    readonly property QtObject style: root.size === "Sm" ? Tokens.type.body : Tokens.type.body_large
    readonly property real tall: root.size === "Sm" ? Tokens.size.control_sm : Tokens.size.control_md
    readonly property color ink: root.enabled ? Tokens.color.on_surface : K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    readonly property color muted: root.enabled ? Tokens.color.on_surface_variant : root.ink
    // Lit, hovered and pressed only while shut: open, the keyboard is in its list.
    readonly property bool shut: root.enabled && !root.open && root.shown <= 0 && !root.sample
    readonly property bool lit: root.focused && root.shut
    property real light: root.lit ? 1 : 0
    property real hover: root.hovered && root.shut ? 1 : 0
    property real press: root.down && root.shut ? 1 : 0

    readonly property var probe: ({
            role: "component",
            name: "Select",
            variant: [root.inline ? "inline" : "", root.icon !== "" || root.hasIcons ? "icon" : "", root.descriptions.some(words => words !== "") ? "two-line" : "", root.sample ? "open" : "", root.size === "Sm" ? "Sm" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: root.inline || !root.sample
            }
        })

    function relayout(): void {
        if (root.inline) {
            words.relayout();
            return;
        }
        line.relayout();
        if (root.sample)
            root.menu?.relayout();
    }

    // The room its list may open in: its window, less whatever clips it there.
    function openRoom(): rect {
        let left = 0;
        let top = 0;
        let right = root.over.width;
        let bottom = root.over.height;
        for (let item = root.parent; item && item !== root.over; item = item.parent) {
            if (!item.clip)
                continue;
            const box = item.mapToItem(root.over, 0, 0, item.width, item.height);
            left = Math.max(left, box.x);
            top = Math.max(top, box.y);
            right = Math.min(right, box.x + box.width);
            bottom = Math.min(bottom, box.y + box.height);
        }
        return Qt.rect(left, top, right - left, bottom - top);
    }

    // Follows the select. A place in the window isn't a binding, so it is worked out after each
    // frame drawn while the list shows.
    function place(): void {
        if (!root.over)
            return;
        const at = root.mapToItem(root.over, 0, 0);
        root.at = Qt.point(K.Look.snap(at.x, root.dpr), K.Look.snap(at.y, root.dpr));
    }

    // Opens the list on the pick, the keyboard on the select.
    function show(): void {
        if (!root.over || root.sample || !root.enabled || root.options.length === 0)
            return;
        folding.stop();
        root.forceActiveFocus();
        root.made = true;
        root.open = true;
        root.place();
        const menu = root.menu;
        menu.taken = -1;
        menu.pointed = false;
        menu.currentIndex = Math.max(root.currentIndex, 0);
        menu.relayout();
        const room = root.openRoom();
        const drop = root.inline ? hung.item.implicitHeight + Tokens.space.s4 : menu.implicitHeight;
        const below = room.y + room.height - root.at.y - root.height;
        root.up = below < drop && root.at.y - room.y > below;
        menu.open(menu.currentIndex, 3);
        menu.reveal();
        opening.start();
    }

    // Folds the list away, the keyboard staying on the select.
    function hide(): void {
        if (!root.open)
            return;
        root.open = false;
        opening.stop();
        folding.start();
    }

    // Closes it at once: what holds the select is going (a panel closing, a page swapped out).
    function dismiss(): void {
        root.open = false;
        opening.stop();
        folding.stop();
        root.way = 0;
    }

    function take(index: int): void {
        root.menu.taken = index;
        root.hide();
        root.picked(index);
    }

    // The next option after the highlight whose words start with `letter`, round from the end.
    function starting(letter: string): int {
        const count = root.options.length;
        for (let on = 1; on <= count; on++) {
            const index = (root.menu.currentIndex + on) % count;
            if (root.options[index].toLowerCase().startsWith(letter.toLowerCase()))
                return index;
        }
        return -1;
    }

    function highlight(index: int): void {
        root.menu.pointed = false;
        root.menu.currentIndex = Math.max(0, Math.min(index, root.options.length - 1));
    }

    // Does what `event`'s key does, and says whether the key is the select's. Tab moves on by
    // itself, which closes the list.
    function handle(event: KeyEvent): bool {
        const k = event.key;
        const enters = k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space;
        if (!root.open) {
            if (!enters && k !== Qt.Key_Down && k !== Qt.Key_Up)
                return false;
            if (!event.isAutoRepeat)
                root.show();
            return true;
        }
        const ctrl = event.modifiers & Qt.ControlModifier;
        const here = root.menu.currentIndex;
        if (enters) {
            if (!event.isAutoRepeat)
                root.take(here);
        } else if (k === Qt.Key_Escape)
            root.hide();
        else if (k === Qt.Key_Down || (ctrl && (k === Qt.Key_N || k === Qt.Key_J)))
            root.highlight(here + 1);
        else if (k === Qt.Key_Up || (ctrl && (k === Qt.Key_P || k === Qt.Key_K)))
            root.highlight(here - 1);
        else if (k === Qt.Key_Home)
            root.highlight(0);
        else if (k === Qt.Key_End)
            root.highlight(root.options.length - 1);
        else if (event.text.trim() !== "" && !(event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))) {
            const index = root.starting(event.text);
            if (index >= 0)
                root.highlight(index);
        } else {
            return false;
        }
        return true;
    }

    // Its keys are its own, not a press's.
    function presses(event: KeyEvent): bool {
        return false;
    }

    implicitWidth: root.inline ? words.implicitWidth : 0
    implicitHeight: {
        if (root.inline)
            return words.implicitHeight;
        return root.tall + (root.drawn > 0 ? root.menu?.implicitHeight ?? 0 : 0);
    }
    Accessible.role: Accessible.ComboBox
    Accessible.name: root.value
    onActivated: root.open ? root.hide() : root.show()
    Keys.onPressed: event => {
        if (root.handle(event))
            event.accepted = true;
    }
    onActiveFocusChanged: {
        if (!root.activeFocus)
            root.hide();
    }
    // Its list floats over the window, out of its own visibility.
    onVisibleChanged: {
        if (!root.visible)
            root.dismiss();
    }

    Behavior on light {
        Fade {}
    }

    Behavior on hover {
        Fade {}
    }

    Behavior on press {
        Fade {
            duration: Tokens.duration.micro
        }
    }

    component Fade: NumberAnimation {
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard
    }

    NumberAnimation {
        id: opening

        target: root
        property: "way"
        to: 1
        duration: K.Motion.reduced || root.inline ? Tokens.duration.instant : Tokens.duration.medium
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.emphasized_decel
    }

    // A pick shows its row pressed before the list folds.
    SequentialAnimation {
        id: folding

        PauseAnimation {
            duration: K.Motion.reduced || !root.taking ? Tokens.duration.instant : Tokens.duration.micro
        }

        NumberAnimation {
            target: root
            property: "way"
            to: 0
            duration: K.Motion.reduced || root.inline ? Tokens.duration.instant : Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_accel
        }
    }

    Connections {
        target: root.floats ? root.Window.window : null

        function onFrameSwapped() {
            root.place();
        }
    }

    // A press anywhere else in the window closes the list.
    MouseArea {
        readonly property bool overlay: true

        parent: root.over ?? root
        anchors.fill: parent
        z: 999
        visible: root.open && root.floats
        onPressed: root.hide()
    }

    // The options, in the field's list and in the inline look's menu.
    component Options: K.Menu {
        bare: true
        most: 8
        activeFocusOnTab: false
        entries: root.entries
        picked: root.currentIndex
        onActivated: index => {
            if (root.open && !root.sample)
                root.take(index);
        }

        function settle(): void {
            currentIndex = root.drawnAt;
            open(root.drawnAt, 3);
        }

        onImplicitHeightChanged: {
            if (root.sample)
                Qt.callLater(settle);
        }
    }

    // The field's box, which is the window's while its list shows.
    Item {
        id: box

        readonly property bool overlay: root.floats

        parent: root.floats ? root.over : root
        visible: !root.inline
        x: root.floats ? root.at.x : 0
        y: root.floats ? root.at.y : root.sample && root.up ? root.implicitHeight - root.tall : 0
        z: root.floats ? 1000 : 0
        width: root.width
        height: root.tall

        FieldFace {
            id: face

            anchors.fill: parent
            visible: root.shown <= 0
            status: root.enabled ? "Normal" : "Disabled"
            up: Math.max(root.light, root.hover * Tokens.opacity.hover / Tokens.opacity.press, root.press)
        }

        Loader {
            id: grown

            active: root.made && !root.inline
            sourceComponent: Item {
                id: surface

                readonly property K.Menu menu: list
                readonly property real drop: list.implicitHeight

                visible: root.open || root.shown > 0
                y: root.up ? -K.Look.snap(drop * root.shown, root.dpr) : 0
                width: box.width
                height: root.tall + K.Look.snap(drop * root.shown, root.dpr)

                K.Glass {
                    anchors.fill: parent
                    radius: Tokens.radius.control
                    behind: root.behind
                    // Over its own window's parts with nothing given to blur it is opaque, as a
                    // popover is.
                    setting: root.floats && !root.behind && !root.overDesktop ? 1 : -1
                    risen: root.shown
                    from: face.color
                }

                Rectangle {
                    anchors.fill: parent
                    radius: Tokens.radius.control
                    color: "transparent"
                    border.width: K.Look.hairline(root.dpr)
                    border.color: K.Look.alpha(face.line, 1 - root.shown)
                }

                // Presses on the surface stay on it; one on the value row shuts it.
                MouseArea {
                    enabled: root.floats
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: mouse => {
                        const down = mouse.y - (root.up ? height - root.tall : 0);
                        if (down >= 0 && down < root.tall)
                            root.hide();
                    }
                }

                // The list, cut at the surface's edge and its rounded corners.
                Item {
                    anchors.fill: parent
                    clip: true

                    // HAZARD: as tall as the surface grown. A layer whose size moves is made anew
                    // on every frame of the opening.
                    Item {
                        id: whole

                        y: root.up ? surface.height - height : 0
                        width: parent.width
                        height: root.tall + surface.drop
                        // A row cut by the surface's edge would show past its corner.
                        layer.enabled: root.shown < 1 || list.scrolls
                        layer.effect: MultiEffect {
                            maskEnabled: true
                            maskSource: shape
                            maskThresholdMin: 0.5
                            maskSpreadAtMin: 1
                        }

                        // It stays where it will be while the surface grows over it.
                        Options {
                            id: list

                            y: root.up ? 0 : root.tall
                            width: parent.width
                            inset: Tokens.space.s4
                            enabled: root.open || root.sample
                        }

                        K.Divider {
                            // Over the list, which scrolls away under it, at its edge.
                            readonly property bool overlay: true

                            x: Tokens.space.s12
                            y: root.up ? list.height - height : list.y
                            width: parent.width - Tokens.space.s12 * 2
                            height: implicitHeight
                        }
                    }

                    Item {
                        id: shape

                        y: whole.y
                        width: whole.width
                        height: whole.height
                        visible: false
                        layer.enabled: whole.layer.enabled

                        Rectangle {
                            y: -whole.y
                            width: surface.width
                            height: surface.height
                            radius: Tokens.radius.control
                        }
                    }
                }
            }
        }

        K.Row {
            id: line

            x: Tokens.space.s12
            y: K.Look.centre(root.tall - implicitHeight, root.dpr)
            width: root.width - Tokens.space.s12 * 2
            gap: Tokens.space.s8
            align: "centre"

            K.Icon {
                visible: root.mark !== ""
                name: root.mark
                size: root.style.icon
                color: root.muted
            }

            K.Slot {
                fill: true

                K.Text {
                    text: root.value
                    style: root.style
                    color: root.hasPick ? root.ink : root.muted
                    maximumLines: 1
                }
            }

            K.Icon {
                name: "expand_more"
                size: root.style.icon
                color: root.muted
                turned: 180 * root.shown
            }
        }

        K.FocusRing {
            shown: root.lit
            pressed: root.down
            signs: root.signs
            controlRadius: Tokens.radius.control
        }
    }

    K.ControlFace {
        id: inlineFace

        control: root
        visible: root.inline
        radius: Tokens.radius.row
        lit: root.focused || root.open || root.drawn > 0
        signs: root.signs
        ink: ({
                rest: Tokens.color.on_surface_variant,
                lit: Tokens.color.primary_lit,
                litOff: Tokens.color.primary_lit
            })
    }

    K.Row {
        id: words

        visible: root.inline
        // Its words leave the chevron its room.
        room: root.room - Tokens.type.small.icon
        gap: Tokens.space.s4
        align: "centre"

        K.Text {
            text: root.value
            style: Tokens.type.small
            color: inlineFace.shownInk
            maximumLines: 1
        }

        K.Icon {
            name: "expand_more"
            size: Tokens.type.small.icon
            color: inlineFace.shownInk
            turned: 180 * turn

            property real turn: root.open || root.drawn > 0 ? 1 : 0

            Behavior on turn {
                NumberAnimation {
                    duration: K.Motion.reduced ? Tokens.duration.instant : root.open ? Tokens.duration.short : Tokens.duration.micro
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: root.open ? Tokens.easing.emphasized_decel : Tokens.easing.emphasized_accel
                }
            }
        }
    }

    // The inline look's menu, under its words, the options' in line with the pick's.
    Loader {
        id: hung

        active: root.made && root.inline && !root.sample
        sourceComponent: K.Popover {
            readonly property K.Menu options: list
            readonly property real back: Tokens.space.s4 + Tokens.space.s8 + (root.hasIcons ? Tokens.icon.s16 + Tokens.space.s8 : 0)

            parent: root.over ?? root
            floating: true
            menu: true
            fixedWidth: Tokens.size.menu
            behind: root.behind
            overDesktop: root.overDesktop
            enabled: root.open
            shown: root.way > 0
            x: K.Look.snap(root.at.x - back, root.dpr)
            y: K.Look.snap(root.up ? root.at.y - Tokens.space.s4 - implicitHeight : root.at.y + root.height + Tokens.space.s4, root.dpr)

            Options {
                id: list
            }
        }
    }
}
