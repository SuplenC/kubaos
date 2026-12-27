import QtQuick
import KubaOS.Components as K
import qs.services
import "overview.js" as Model

// One screen's part of the Overview (`Overview.qml`), drawn by its frame under the bar: the
// wallpaper, blurred and dimmed as the lock's is; over it every workspace's miniature, the groups'
// new-workspace slots and the waiting groups' names; the windows on them; the marks over them (the
// keyboard's selection, a carry's target, the room a carried workspace would take, the slit a
// window would open between two); the tip, on the focused screen; and the delete slot.
//
// It draws the whole world, moved so its own screen is where it stands: a thing carried across the
// edge of a screen shows on both, each window cutting it at its own edge. Only what stands on its
// screen is drawn; a window's picture is taken here once it has stood on it.
Item {
    id: root

    required property string screenName

    readonly property var desk: Overview.desk
    readonly property var view: Model.viewOf(Overview.views, root.screenName)
    readonly property point at: root.view ? Qt.point(root.view.at.x, root.view.at.y) : Qt.point(0, 0)
    // The screen the keyboard is on now, which the frame gives the keyboard to as the pointer
    // moves: Hyprland's, or, with none yet, the one the desk names.
    readonly property bool focusedScreen: Hypr.focusedScreen ? Hypr.focusedScreen.name === root.screenName : root.desk !== null && root.desk.focused === root.screenName
    // Whether its keys are the ones that take a key pressed now.
    readonly property bool holdsKeys: keys.activeFocus
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The miniatures drawn here, by key, for their windows to ride on.
    property var minis: ({})
    // How far the wallpaper is veiled, 0 to 1: blurred `size.lock_blur` and dimmed by the scrim.
    property real veil: Overview.open ? 1 : 0

    function miniOf(key: string): Item {
        return root.minis[key] ?? null;
    }

    // Where the parts lie in the world, and the layer a refused workspace and its windows are
    // dimmed in as one.
    readonly property Item ground: world
    readonly property Item dimmed: refusedLayer

    function register(key: string, item: Item): void {
        const next = Object.assign({}, root.minis);
        if (item)
            next[key] = item;
        else
            delete next[key];
        root.minis = next;
    }

    // A point on this surface as a point in the world.
    function toWorld(x: real, y: real): point {
        return Qt.point(root.at.x + x, root.at.y + y);
    }

    visible: Overview.drawn && root.view !== null

    // Veiled as the Overview opens over `long`, unveiled as long as it closes; reduced, `short`.
    Behavior on veil {
        enabled: !Overview.still

        NumberAnimation {
            duration: Overview.reduced ? K.Tokens.duration.short : K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    ListModel {
        id: spaceRows
    }

    ListModel {
        id: groupRows
    }

    ListModel {
        id: windowRows
    }

    function rows(): void {
        K.Keyed.apply(spaceRows, Overview.keys.map(key => ({
                        key
                    })));
        K.Keyed.apply(groupRows, (root.desk?.groups ?? []).map(group => ({
                        key: `${group.block}`,
                        block: group.block
                    })));
        K.Keyed.apply(windowRows, Overview.addresses.map(address => ({
                        key: address
                    })));
    }

    Connections {
        target: Overview

        function onKeysChanged(): void {
            root.rows();
        }

        function onAddressesChanged(): void {
            root.rows();
        }

        function onDeskChanged(): void {
            root.rows();
        }
    }

    Component.onCompleted: root.rows()

    // The wallpaper, reaching past the screen by its blur's reach, so blurred it still meets the
    // edges.
    K.DepthPicture {
        id: wallpaper

        readonly property string path: Wallpapers.current
        readonly property string still: Wallpapers.isVideo(wallpaper.path) ? Wallpapers.poster(wallpaper.path) : wallpaper.path

        x: -3 * K.Tokens.size.lock_blur
        y: -3 * K.Tokens.size.lock_blur
        width: root.width + 6 * K.Tokens.size.lock_blur
        height: root.height + 6 * K.Tokens.size.lock_blur
        picture: wallpaper.still !== "" ? `file://${wallpaper.still}` : ""
        depth: false
        probed: false
        blur: K.Tokens.size.lock_blur * root.veil
        dim: root.veil
    }

    // The world, moved so this screen stands at the surface's corner.
    Item {
        id: world

        x: -root.at.x
        y: -root.at.y

        Repeater {
            model: spaceRows

            OverviewSpace {
                surface: root
                behind: wallpaper
                Component.onCompleted: root.register(key, this)
                Component.onDestruction: root.register(key, null)
            }
        }

        Repeater {
            model: groupRows

            NewSlot {}
        }

        Repeater {
            model: groupRows

            GroupName {}
        }

        Repeater {
            model: windowRows

            OverviewWindow {
                required property string key

                address: key
                surface: root
            }
        }

        // Carried, a workspace's lit line round it, drawn over its windows (`OverviewWindow`'s z
        // under a carried miniature's 40 is 401 and 402); it gives way to the slot's red in the
        // slot, and fades where the miniature was last carried. Refused, the miniature dims and
        // its line stays whole.
        Item {
            id: carriedRing

            readonly property Item mini: Overview.carry?.kind === "space" ? root.miniOf(Overview.carry.id) : null
            property Item last: null

            onMiniChanged: {
                if (carriedRing.mini)
                    carriedRing.last = carriedRing.mini;
            }

            z: 403
            x: carriedRing.last?.drawn.x ?? 0
            y: carriedRing.last?.drawn.y ?? 0
            width: carriedRing.last?.width ?? 0
            height: carriedRing.last?.height ?? 0

            K.FocusRing {
                shown: carriedRing.mini !== null && Overview.carry.target?.kind !== "bin"
                tone: "accent"
            }
        }

        // A refused workspace, its card and the windows on it, dimmed as one, so its windows hide
        // its glass as they do undimmed; padded so its lifted shadow is drawn whole. Its lit line
        // stays whole, over it.
        Item {
            id: refusedLayer

            readonly property Item mini: carriedRing.mini
            readonly property bool on: refusedLayer.mini !== null && Overview.carry?.target?.kind === "refused"
            readonly property real pad: K.Tokens.shadow.lifted.y + 2 * K.Tokens.shadow.lifted.blur

            z: 40
            x: refusedLayer.on ? refusedLayer.mini.drawn.x - refusedLayer.pad : 0
            y: refusedLayer.on ? refusedLayer.mini.drawn.y - refusedLayer.pad : 0
            width: refusedLayer.on ? refusedLayer.mini.drawn.w + 2 * refusedLayer.pad : 0
            height: refusedLayer.on ? refusedLayer.mini.drawn.h + 2 * refusedLayer.pad : 0
            opacity: refusedLayer.on ? K.Tokens.opacity.locked : 1
            layer.enabled: refusedLayer.on
        }

        // The room a carried workspace would take: an empty slot.
        Rectangle {
            readonly property var place: {
                const carry = Overview.carry;
                const rooms = carry?.kind === "space" ? Model.roomsNow(carry) : [];
                const last = rooms[rooms.length - 1] ?? null;
                return last ? Model.roomBox(Overview.views, last.group) : null;
            }

            z: 0.5
            x: place?.x ?? 0
            y: place?.y ?? 0
            width: place?.w ?? 0
            height: place?.h ?? 0
            visible: place !== null
            radius: K.Tokens.radius.control
            color: "transparent"
            border.width: K.Look.hairline(root.dpr)
            border.color: K.Look.alpha(K.Tokens.color.outline_variant, K.Tokens.opacity.placeholder)
        }

        // Between two miniatures: a carried window let go here makes a new workspace there.
        Rectangle {
            readonly property var place: {
                const carry = Overview.carry;
                const target = carry?.kind === "window" ? carry.target : null;
                if (target?.kind !== "between")
                    return null;
                for (const v of Overview.views) {
                    const section = v.layout.sections.find(each => each.group === target.group);
                    if (!section)
                        continue;
                    const count = section.places.length;
                    const near = section.places[Math.min(target.index, count - 1)];
                    const before = target.index > 0 ? section.places[target.index - 1] : null;
                    const after = target.index < count ? section.places[target.index] : null;
                    const x = before && after && section.rows[target.index - 1] === section.rows[target.index] ? (before.x + before.w + after.x) / 2 : after ? after.x - Overview.m.gutter / 2 : before.x + before.w + Overview.m.gutter / 2;
                    return {
                        x: v.at.x + x - K.Tokens.space.s4 / 2,
                        y: v.at.y + near.y,
                        w: K.Tokens.space.s4,
                        h: near.h
                    };
                }
                return null;
            }

            z: 30
            x: place?.x ?? 0
            y: place?.y ?? 0
            width: place?.w ?? 0
            height: place?.h ?? 0
            radius: width / 2
            color: K.Tokens.color.primary
            opacity: place !== null ? 1 : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        DeleteSlot {
            z: 30
        }

        // A carry's target: the focus tube round the miniature or the slot it would go to.
        Mark {
            z: 31
            box: {
                const carry = Overview.carry;
                const target = carry?.target ?? null;
                if (!target || !(target.kind === "space" || target.kind === "plus") || carry.kind === "space" && target.kind === "plus")
                    return null;
                return Model.worldBox(Overview.views, target);
            }
        }

        // The keyboard's selection, gliding from one miniature to the next.
        Mark {
            z: 32
            box: Overview.keyed && Overview.open && !Overview.carry && Overview.selected !== "" ? Model.worldBox(Overview.views, {
                kind: "space",
                space: Overview.selected
            }) : null
        }
    }

    // How both drags go, on the focused screen: a Tip line on the shell's glass at the left end of
    // the bottom margin, under every miniature, the delete slot's corner left free. It shows every
    // time until both drags have been made with the pointer, then sinks `space.s16` as it fades
    // over `medium`, for good.
    Item {
        id: tip

        readonly property bool wanted: root.focusedScreen && Overview.open && !Overview.tipGone
        readonly property bool learned: Overview.learned.length === 2
        property real sink: tip.learned && !Overview.reduced ? 1 : 0

        x: K.Tokens.space.s48
        y: K.Look.snap(root.height - K.Tokens.space.s48 / 2 - tip.height / 2 + K.Tokens.space.s16 * tip.sink, root.dpr)
        width: tipLine.width + 2 * K.Tokens.space.s12
        height: tipLine.height + 2 * K.Tokens.space.s4
        visible: opacity > 0
        opacity: tip.wanted && !tip.learned ? 1 : 0

        Behavior on opacity {
            enabled: !Overview.still

            SequentialAnimation {
                PauseAnimation {
                    duration: tip.learned ? 0 : K.Tokens.duration.medium
                }

                NumberAnimation {
                    duration: K.Tokens.duration.medium
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: tip.learned ? K.Tokens.easing.emphasized_accel : K.Tokens.easing.standard
                }
            }
        }

        Behavior on sink {
            enabled: !Overview.still

            NumberAnimation {
                duration: K.Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.emphasized_accel
            }
        }

        K.Glass {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            behind: wallpaper
        }

        // The sentence's own width, which the Line banner, filling what it is given, is given:
        // its rail's lane, the symbol and the gap beside it, then the words.
        K.Sentence {
            id: tipWords

            width: root.width
            // Laid out, so it has a width, but never drawn.
            opacity: 0
            text: tipLine.body
            style: K.Tokens.type.small
            evenLines: true
        }

        K.Banner {
            id: tipLine

            x: K.Tokens.space.s12
            y: K.Tokens.space.s4
            width: K.Tokens.space.s12 + K.Tokens.type.small.icon + K.Tokens.space.s8 + tipWords.implicitWidth
            tone: "Tip"
            size: "Line"
            icon: "lightbulb"
            body: "Drag a window with the left button, a whole workspace with the right button."
        }
    }

    // The pointer: the left button carries a window, the right one its workspace; a press that
    // never becomes a drag goes to what it was on.
    MouseArea {
        id: pointer

        property string over: ""

        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        hoverEnabled: true
        enabled: Overview.open
        cursorShape: Overview.carry ? Qt.ClosedHandCursor : pointer.over === "window" || pointer.over === "space" || pointer.over === "waiting" ? Qt.OpenHandCursor : pointer.over === "plus" ? Qt.PointingHandCursor : Qt.ArrowCursor

        onPressed: mouse => Overview.pressAt(root.toWorld(mouse.x, mouse.y), mouse.button === Qt.RightButton)
        onPositionChanged: mouse => {
            const at = root.toWorld(mouse.x, mouse.y);
            if (pointer.pressed)
                Overview.dragTo(at);
            else if (Overview.desk)
                pointer.over = Overview.hitAt(at).kind;
        }
        onReleased: mouse => Overview.releaseAt(root.toWorld(mouse.x, mouse.y), mouse.button === Qt.RightButton)
        onCanceled: {
            Overview.press = null;
            Overview.drop(true);
        }
        onExited: pointer.over = ""
    }

    // The keys, on the focused screen: the arrows walk the miniatures, Shift and an arrow carry the
    // selected one's focused window that way, Enter goes there, Escape and W close. A panel opened
    // over it has them while it is open, unless it opened by itself and hasn't been pressed.
    Item {
        id: keys

        focus: Overview.open && root.focusedScreen && (Panels.current === "" || Panels.quiet)
        Keys.onPressed: event => {
            const names = {
                [Qt.Key_Escape]: "Escape",
                [Qt.Key_W]: "W",
                [Qt.Key_Left]: "Left",
                [Qt.Key_Right]: "Right",
                [Qt.Key_Up]: "Up",
                [Qt.Key_Down]: "Down",
                [Qt.Key_Return]: "Return",
                [Qt.Key_Enter]: "Return"
            };
            const name = names[event.key];
            if (name !== undefined && event.modifiers & ~Qt.ShiftModifier & ~Qt.KeypadModifier)
                return;
            event.accepted = name !== undefined && Overview.key(name, (event.modifiers & Qt.ShiftModifier) !== 0);
        }

        onFocusChanged: {
            if (keys.focus)
                keys.forceActiveFocus();
        }

        // A panel opened over it took the keyboard: closed, it is given back.
        Connections {
            target: Panels

            function onCurrentChanged(): void {
                if (Panels.current === "" && keys.focus)
                    keys.forceActiveFocus();
            }
        }
    }

    // A ring gliding to `box`, in the world: the focus tube, lit.
    component Mark: Item {
        id: mark

        property var box: null

        Glider {
            id: markGlide

            want: mark.box ?? mark.last
        }

        property var last: ({
                x: 0,
                y: 0,
                w: 0,
                h: 0
            })

        onBoxChanged: {
            if (!mark.box)
                return;
            if (!mark.shown) {
                mark.last = mark.box;
                markGlide.go(0, K.Tokens.easing.standard);
                return;
            }
            const glide = Overview.glideOf("reflow");
            markGlide.go(glide.duration, glide.curve);
            mark.last = mark.box;
        }

        readonly property bool shown: ring.opacity > 0

        x: markGlide.now.x
        y: markGlide.now.y
        width: markGlide.now.w
        height: markGlide.now.h

        K.FocusRing {
            id: ring

            shown: mark.box !== null
            tone: "accent"
        }
    }

    // A group's new-workspace slot, after its last: the plus on the card a workspace has, which
    // lights in the primary while something is carried and deepens as the place proposed; one shut
    // to the carried workspace, its own group's, keeps its rest. Under the pointer with nothing
    // carried, its glass lightens.
    component NewSlot: Item {
        id: slot

        required property int block

        readonly property var box: Model.worldBox(Overview.views, {
            kind: "plus",
            group: slot.block
        })
        readonly property bool carrying: Overview.carry !== null
        readonly property bool shut: Overview.carry?.kind === "space" && !Overview.zones.some(zone => zone.target.kind === "plus" && zone.target.group === slot.block)
        readonly property bool proposed: Overview.carry?.target?.kind === "plus" && Overview.carry.target.group === slot.block
        readonly property bool lit: slot.carrying && !slot.shut
        property real arrive: Overview.open ? 1 : 0

        Glider {
            id: slotGlide

            want: slot.box ?? slot.last
        }

        property var last: ({
                x: 0,
                y: 0,
                w: 0,
                h: 0
            })

        onBoxChanged: {
            if (slot.box)
                slot.last = slot.box;
        }

        Connections {
            target: Overview

            function onMoving(motion: string, subject: string): void {
                const glide = Overview.glideOf(motion);
                slotGlide.go(glide.duration, glide.curve);
            }
        }

        z: 1
        x: slotGlide.now.x
        y: slotGlide.now.y
        width: slotGlide.now.w
        height: slotGlide.now.h
        visible: slot.box !== null && opacity > 0
        opacity: slot.arrive
        scale: K.Tokens.scale.behind + (1 - K.Tokens.scale.behind) * slot.arrive

        Behavior on arrive {
            id: slotArriving

            enabled: !Overview.still

            SequentialAnimation {
                PauseAnimation {
                    duration: Overview.reduced || slotArriving.targetValue <= 0 ? K.Tokens.duration.instant : K.Tokens.duration.micro + K.Tokens.duration.swap_lag
                }

                NumberAnimation {
                    duration: Overview.reduced ? K.Tokens.duration.short : slotArriving.targetValue > 0 ? K.Tokens.duration.long : K.Tokens.duration.medium
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Overview.reduced ? K.Tokens.easing.standard : slotArriving.targetValue > 0 ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.emphasized_accel
                }
            }
        }

        HoverHandler {
            id: slotHover

            enabled: Overview.open && !slot.carrying
        }

        K.Glass {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            behind: wallpaper
        }

        // Its tint over the glass: the primary while lit, the surface under the pointer.
        Rectangle {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            color: slot.lit ? K.Tokens.color.primary : K.Tokens.color.surface
            opacity: slot.lit ? slot.proposed ? K.Tokens.opacity.selection : K.Tokens.opacity.tint : slotHover.hovered ? K.Tokens.opacity.focus : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        Rectangle {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            color: "transparent"
            border.width: K.Look.thin(root.dpr)
            border.color: slot.lit ? K.Tokens.color.primary : K.Tokens.color.outline

            Behavior on border.color {
                ColorAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        K.Icon {
            x: K.Look.snap(Math.floor((slot.width - K.Tokens.icon.s24) / 2), root.dpr)
            y: K.Look.snap(Math.floor((slot.height - K.Tokens.icon.s24) / 2), root.dpr)
            name: "add"
            size: K.Tokens.icon.s24
            color: slot.lit ? K.Tokens.color.primary : K.Tokens.color.on_surface_variant

            Behavior on color {
                ColorAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }
    }

    // A waiting group's name over its miniatures, on the same glass, as the bar names a borrowed
    // group.
    component GroupName: Item {
        id: label

        required property int block

        readonly property var group: root.desk ? Model.groupOfBlock(root.desk, label.block) : null
        readonly property var place: {
            if (!label.group?.waits)
                return null;
            for (const v of Overview.views) {
                const section = v.layout.sections.find(each => each.group === label.block);
                if (section?.label)
                    return {
                        x: v.at.x + section.label.x,
                        y: v.at.y + section.label.y
                    };
            }
            return null;
        }
        property real arrive: Overview.open ? 1 : 0

        z: 1
        x: label.place?.x ?? 0
        y: label.place?.y ?? 0
        width: words.width + 2 * K.Tokens.space.s8
        height: K.Tokens.size.chip
        visible: label.place !== null && opacity > 0
        opacity: label.arrive

        // It comes and goes with the new-workspace slots: in after them over `long`, out over
        // `medium`.
        Behavior on arrive {
            id: labelArriving

            enabled: !Overview.still

            SequentialAnimation {
                PauseAnimation {
                    duration: Overview.reduced || labelArriving.targetValue <= 0 ? K.Tokens.duration.instant : K.Tokens.duration.micro + K.Tokens.duration.swap_lag
                }

                NumberAnimation {
                    duration: Overview.reduced ? K.Tokens.duration.short : labelArriving.targetValue > 0 ? K.Tokens.duration.long : K.Tokens.duration.medium
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Overview.reduced ? K.Tokens.easing.standard : labelArriving.targetValue > 0 ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.emphasized_accel
                }
            }
        }

        Behavior on x {
            enabled: !Overview.still && !Overview.reduced

            NumberAnimation {
                duration: K.Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard_decel
            }
        }

        Behavior on y {
            enabled: !Overview.still && !Overview.reduced

            NumberAnimation {
                duration: K.Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard_decel
            }
        }

        K.Glass {
            anchors.fill: parent
            radius: K.Tokens.radius.full
            behind: wallpaper
        }

        K.Text {
            id: words

            x: K.Tokens.space.s8
            y: K.Look.centre(label.height - words.height, root.dpr)
            text: label.group ? Model.nameOf(label.group) : ""
            style: K.Tokens.type.label
            color: K.Tokens.color.on_surface_variant
        }
    }

    // The delete slot, in the bottom right corner of the screen the pointer carries something on,
    // or that something waits on: on the shell's glass, as wide as what it holds makes it. It rises
    // `space.s24` into place as it fades in over `medium`, and leaves the same way, faster. Its red
    // says how near a delete is: carrying, the glass warmed; something pulled in and held, solid
    // Danger with its glow; let go, red glass and the timer running down over `duration.undo`.
    component DeleteSlot: Item {
        id: slot

        readonly property var pending: Overview.pending
        readonly property bool carrying: Overview.carry !== null
        readonly property bool held: Overview.carry?.target?.kind === "bin" && Overview.carry.target.screen === root.screenName
        readonly property bool here: slot.pending ? slot.pending.screen === root.screenName && !(slot.carrying && Model.viewUnder(Overview.views, Overview.pointer)?.screen.name !== root.screenName) : slot.carrying && Model.viewUnder(Overview.views, Overview.pointer)?.screen.name === root.screenName
        readonly property var box: {
            if (!root.view)
                return null;
            const own = slot.held ? Overview.carry?.own ?? null : null;
            const shape = own ? own.w / own.h : slot.pending ? Overview.pendingShape() : null;
            const world = Model.slotBox(root.view, shape, Model.onScreen(Overview.m, root.view.screen));
            return world;
        }
        readonly property real red: slot.pending ? K.Tokens.opacity.error_fill : slot.carrying ? K.Tokens.opacity.tint : 0
        // The share of its time still to run, while something waits.
        property real hold: 0

        Glider {
            id: binGlide

            want: slot.box ?? ({
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0
                })
        }

        onBoxChanged: {
            const glide = Overview.glideOf("reflow");
            binGlide.go(slot.here ? glide.duration : 0, glide.curve);
        }

        // A new thing waiting runs from the share of its time it has left; covered by a second, its
        // time stands still; uncovered without being let go, it runs again from full.
        property string waits: ""

        onPendingChanged: {
            const id = slot.pending ? `${slot.pending.kind} ${slot.pending.id}` : "";
            if (Overview.still) {
                slot.waits = id;
                slot.hold = slot.pending ? slot.pending.left ?? 1 : 0;
                return;
            }
            if (id !== slot.waits) {
                slot.waits = id;
                holding.stop();
                slot.hold = slot.pending ? slot.pending.left ?? 1 : 0;
                if (slot.pending && !Overview.still) {
                    holding.from = slot.hold;
                    holding.duration = K.Tokens.duration.undo * slot.hold;
                    holding.restart();
                }
                return;
            }
            // Still empty: nothing waits to run.
            if (!slot.pending)
                return;
            if (slot.pending.covered) {
                holding.pause();
            } else if (!Overview.still) {
                holding.stop();
                slot.hold = 1;
                holding.from = 1;
                holding.duration = K.Tokens.duration.undo;
                holding.restart();
            }
        }

        NumberAnimation {
            id: holding

            target: slot
            property: "hold"
            to: 0
        }

        x: binGlide.now.x
        y: binGlide.now.y + (slot.here ? 0 : K.Tokens.space.s24)
        width: binGlide.now.w
        height: binGlide.now.h
        opacity: slot.here ? 1 : 0
        visible: opacity > 0

        Behavior on opacity {
            enabled: !Overview.still

            NumberAnimation {
                duration: slot.here ? K.Tokens.duration.medium : K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: slot.here ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.emphasized_accel
            }
        }

        Behavior on y {
            enabled: !Overview.still

            NumberAnimation {
                duration: slot.here ? K.Tokens.duration.medium : K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: slot.here ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.emphasized_accel
            }
        }

        K.Glass {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            behind: wallpaper
        }

        // Danger warming the glass, and solid while something is pulled in and held.
        Rectangle {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            color: K.Tokens.color.burn_error
            opacity: slot.held ? 1 : slot.red

            Behavior on opacity {
                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        // Its line, `focus.tube` wide with no glow: the Danger tone's unlit glass, full Danger
        // while something is carried or waits. Something pulled in and held lights the ring in its
        // place, with its glow.
        Rectangle {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            color: "transparent"
            border.width: K.Look.stroke(K.Tokens.focus.tube, root.dpr)
            border.color: slot.carrying || slot.pending ? K.Tokens.color.burn_error : K.Tokens.color.burn_error_glass
            opacity: slot.held ? 0 : 1

            Behavior on border.color {
                ColorAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }

            Behavior on opacity {
                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        // Its tube the Danger tone itself, which runs into the solid fill with no line between.
        K.FocusRing {
            shown: slot.held
            tone: "burn_error"
            filled: false
        }

        // The delete symbol, which steps aside while something sits in the slot.
        K.Icon {
            readonly property bool aside: slot.held || slot.pending !== null

            x: K.Look.snap(Math.floor((slot.width - K.Tokens.icon.s32) / 2), root.dpr)
            y: K.Look.snap(Math.floor((slot.height - K.Tokens.icon.s32) / 2), root.dpr)
            name: "delete"
            size: K.Tokens.icon.s32
            color: slot.held ? K.Tokens.color.on_burn_error : K.Tokens.color.burn_error
            opacity: aside ? 0 : 1
            scale: aside ? K.Tokens.scale.behind : 1

            Behavior on opacity {
                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }

            Behavior on scale {
                NumberAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }
        }

        // The timer: a bar `size.progress` tall in the bottom margin, as wide as what waits above
        // it, its fill the time left. Covered by a second thing held, it stands still, inked as the
        // delete symbol is on the solid Danger.
        Rectangle {
            id: timer

            property color ink: slot.held ? K.Tokens.color.on_burn_error : K.Tokens.color.burn_error

            x: K.Tokens.space.s16
            y: slot.height - (K.Tokens.space.s16 + K.Tokens.size.progress) / 2
            width: slot.width - 2 * K.Tokens.space.s16
            height: K.Tokens.size.progress
            radius: height / 2
            color: K.Look.alpha(timer.ink, K.Tokens.opacity.tint)
            visible: slot.pending !== null

            Behavior on ink {
                ColorAnimation {
                    duration: K.Tokens.duration.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.standard
                }
            }

            Rectangle {
                width: parent.width * slot.hold
                height: parent.height
                radius: parent.radius
                color: timer.ink
            }
        }
    }
}
