import QtQuick
import KubaOS.Components as K

// The floating surface a menu sits on: `kubaos-ui`'s `menu::popover` and `menu::glass_popover`. The
// shell's glass at the control radius, `insetX` inside its sides and `insetY` above and below: 12
// round words, 4 round a menu (`menu`), so the items' corners run parallel to its own. It floats
// where its owner puts it, over the window (`floating`), or off the control it opened from
// (`anchor`), or sits in place where it is laid out (the specimen). Over the window it fades in
// and out as `shown` says.
//
// With `glass` off it is raised on the ladder's step 2 instead: a select's list.
Item {
    id: root

    default property alias content: slot.data
    property alias room: slot.room
    // Over the window, above everything in it; its owner makes it a child of the window's content
    // item, so no clipping panel cuts it.
    property bool floating: false
    // Whether it is open: it fades in over `short` and out over `micro`.
    property bool shown: true
    // Whether it takes the width it is given, as a select's menu takes the select's.
    property bool fillWidth: false
    // A width of its own, a size token (a menu's), or 0 for its content's.
    property real fixedWidth: 0
    property bool glass: true
    // What lies behind the glass in its own window, which it blurs itself (`Glass.behind`).
    property Item behind: null
    // Whether nothing of its own window is under it, so the compositor blurs what is.
    property bool overDesktop: false
    // Whether it holds a menu.
    property bool menu: false
    // The glass's setting, `Glass.setting`. Over its own window's parts with nothing given to blur
    // it is opaque: what is under it would show through sharp.
    property real setting: root.floating && !root.behind && !root.overDesktop ? 1 : -1
    // How far in its content is from its sides, and from its top and bottom.
    property int insetX: root.menu ? Tokens.space.s4 : Tokens.space.s12
    property int insetY: root.insetX
    // The control it stands 8 off, centred across it, `above` it or under it, and the box it keeps
    // inside by `within` and `margin`: the window without one. Its parent is the window's content
    // item.
    property Item anchor: null
    property bool above: true
    property Item within: null
    property real margin: 0

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // A floating popover is no part of the page the geometry check reads.
    readonly property bool overlay: root.floating
    property var probe: ({
            role: "component",
            name: "Popover",
            variant: "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    function relayout(): void {
        slot.relayout();
    }

    // Puts it by its anchor, on whole device pixels. A place in the window isn't a binding, so it is
    // worked out after each frame drawn while it shows: it moves with its anchor.
    function place(): void {
        if (!root.anchor || !root.parent)
            return;
        const at = root.anchor.mapToItem(root.parent, 0, 0);
        const box = root.within ?? root.parent;
        const left = box.mapToItem(root.parent, 0, 0).x + root.margin;
        const right = left + box.width - 2 * root.margin;
        const centred = at.x + (root.anchor.width - root.width) / 2;
        root.x = K.Look.snap(Math.max(left, Math.min(centred, right - root.width)), root.dpr);
        root.y = K.Look.snap(root.above ? at.y - Tokens.space.s8 - root.height : at.y + root.anchor.height + Tokens.space.s8, root.dpr);
    }

    implicitWidth: root.fixedWidth > 0 ? root.fixedWidth : root.fillWidth ? 0 : slot.implicitWidth
    implicitHeight: slot.implicitHeight
    z: root.floating ? 1000 : 0
    opacity: root.shown ? 1 : 0
    visible: root.opacity > 0
    onShownChanged: root.place()
    onAnchorChanged: root.place()

    Behavior on opacity {
        enabled: root.floating

        NumberAnimation {
            duration: K.Motion.reduced ? Tokens.duration.instant : root.shown ? Tokens.duration.short : Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: root.shown ? Tokens.easing.emphasized_decel : Tokens.easing.emphasized_accel
        }
    }

    Connections {
        target: root.anchor && root.shown ? root.Window.window : null

        function onFrameSwapped() {
            root.place();
        }
    }

    K.Glass {
        visible: root.glass
        anchors.fill: parent
        radius: Tokens.radius.control
        behind: root.behind
        setting: root.setting
    }

    K.Raised {
        visible: !root.glass
        anchors.fill: parent
    }

    // Clicks on the surface stay on it.
    MouseArea {
        anchors.fill: parent
    }

    K.Slot {
        id: slot

        width: root.width
        fill: root.fillWidth || root.fixedWidth > 0
        leftPadding: root.insetX
        rightPadding: root.insetX
        topPadding: root.insetY
        bottomPadding: root.insetY
    }
}
