import QtQuick

// A page's or a panel's content taller than its room: `kubaos-ui`'s `layout::scroll`. It has no
// edge of its own, so it reaches past its box into the room around it, as far as a glow reaches
// (`focus.far`) and, above and below, up to the part of the panel there (`roomAbove`,
// `roomBelow`) when that is farther, with its content that far in: the content lines up with what
// is around it, a resting control at its edge keeps its whole glow, and the panel's own edge cuts
// what passes it. A room of 0 is an edge, which nothing reaches past.
//
// Under a panel's header it fades at its top once it is scrolled (`headFade`), over a footer band
// at its foot while there is more below (`footFade`): a mask, `HeaderFade`'s.
//
// The thumb is `scrollbar` wide on the box's right edge and along that box alone, a pill in the
// outline variant (the outline while the pointer is on it), floating over the content; it shows
// only while the content is taller than the room. A move the owner makes to `contentY` glides
// over `medium`.
Item {
    id: root

    default property alias content: body.data
    // The room between it and what the panel draws above and below it, all of which it reaches
    // into: content scrolled past its box shows there and stops at that part, never over it.
    property real roomAbove: Tokens.focus.far
    property real roomBelow: Tokens.focus.far
    property bool headFade: false
    property bool footFade: false
    property alias contentY: flick.contentY
    // How far it can scroll: the content's height less the room it shows.
    readonly property real travel: Math.max(0, flick.contentHeight - flick.height)
    // How far past its box it reaches, at its sides, above and below.
    readonly property real reachSides: Tokens.focus.far
    readonly property real reachAbove: root.reachInto(root.roomAbove)
    readonly property real reachBelow: root.reachInto(root.roomBelow)
    // How far inside its box a control scrolled into view stops, clear of the fades.
    readonly property real clearAbove: root.headFade ? Tokens.space.s16 : 0
    readonly property real clearBelow: root.footFade ? Tokens.space.s16 : 0
    // In a layout it takes all the room it is given, as iced's scroll does.
    readonly property bool fillWidth: true
    readonly property var probe: ({
            role: "component",
            name: "Scroll",
            variant: "",
            fixed: {
                width: false,
                height: false
            }
        })

    function reachInto(room: real): real {
        return room > 0 ? Math.max(room, Tokens.focus.far) : 0;
    }

    Item {
        id: view

        readonly property var probe: ({
                role: "scroll",
                reach: {
                    above: root.reachAbove,
                    below: root.reachBelow,
                    left: root.reachSides
                }
            })

        anchors.fill: parent

        Flickable {
            id: flick

            x: -root.reachSides
            y: -root.reachAbove
            width: root.width + root.reachSides * 2
            height: root.height + root.reachAbove + root.reachBelow
            contentWidth: width
            contentHeight: body.implicitHeight + root.reachAbove + root.reachBelow
            clip: true
            boundsBehavior: Flickable.StopAtBounds

            Behavior on contentY {
                enabled: !flick.moving && !drag.pressed

                NumberAnimation {
                    duration: Tokens.duration.medium
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Tokens.easing.standard
                }
            }

            Item {
                id: body

                x: root.reachSides
                y: root.reachAbove
                width: root.width
                // Down to the foot of the lowest child shown: `childrenRect` counts hidden ones
                // too, and a hidden one would give the content room to scroll that shows nothing.
                implicitHeight: {
                    let foot = 0;
                    for (const kid of body.children) {
                        if (kid.visible)
                            foot = Math.max(foot, kid.y + kid.height);
                    }
                    return foot;
                }
                height: implicitHeight
            }
        }

        HeaderFade {
            visible: root.headFade
            y: -root.roomAbove
            width: root.width
            view: root.headFade || root.footFade ? flick : null
            gap: root.roomAbove
            clearAbove: root.reachAbove
            clearBelow: root.reachBelow
            scrolled: root.headFade && flick.contentY >= 1
            more: root.footFade && root.travel - flick.contentY >= 1
        }
    }

    // The thumb, along the box and not the room the content reaches into.
    Rectangle {
        id: thumb

        readonly property real track: root.height

        x: root.width - width
        y: root.travel > 0 ? Math.round((thumb.track - height) * flick.contentY / root.travel) : 0
        width: Tokens.size.scrollbar
        height: root.travel > 0 ? Math.round(thumb.track * flick.height / flick.contentHeight) : thumb.track
        radius: Tokens.radius.full
        visible: root.travel > 1
        color: drag.containsMouse || drag.pressed ? Tokens.color.outline : Tokens.color.outline_variant

        Behavior on color {
            ColorAnimation {
                duration: Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }
        }

        MouseArea {
            id: drag

            property real grabbedAt: 0
            property real fromY: 0

            anchors.fill: parent
            hoverEnabled: true
            onPressed: mouse => {
                grabbedAt = mapToItem(root, mouse.x, mouse.y).y;
                fromY = flick.contentY;
            }
            onPositionChanged: mouse => {
                if (!pressed)
                    return;
                const moved = mapToItem(root, mouse.x, mouse.y).y - grabbedAt;
                const room = Math.max(1, thumb.track - thumb.height);
                flick.contentY = Math.max(0, Math.min(root.travel, fromY + moved / room * root.travel));
            }
        }
    }
}
