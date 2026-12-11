import QtQuick
import KubaOS.Components as K

// What a control does, on a card over it while the pointer is over it or the keyboard is on it:
// `kubaos-ui`'s `tooltip::tooltip`. Where a `Hint` names a control in one line, a tooltip
// explains one: its name in `label`, the body in `small` under it, and what it holds 8 below (its
// keys, as `KeyHints`). The card is a `Popover` as wide as its words, `size.tooltip` at most, 8
// inside above and below and 12 at the sides. It stands 8 above the control, or 8 below where there
// is no room above (a header's button), starting where it starts (or, `held` at its "end", ending
// where it ends: a choice in the second half of a row of tabs) and kept inside the window, or
// inside `within` (a panel), on whole device pixels: wider than a chip at a
// toolbar's start, a centred card would hang past the panel.
//
// Floating (`floating`, the default), the card is drawn on the window's own content item, as a
// `Hint`'s bubble is, so neither a clipping panel nor what is laid out after the control covers
// it, and it is no part of the page's layout: the tooltip fills its control, its parent. As a
// hint's, it shows only while its control shows whole, never for one a scroll has cut. In place
// (the specimen), it is laid out where it is, as tall as the card.
//
// For a control with a key of its own that its surface doesn't show beside it, `combination`
// names the key and the card is `kubaos-ui`'s `tooltip::key_tooltip`: the keys as keycaps 12 after
// the name, 4 apart, on one line, the body 4 under them.
//
// Over a disabled control it shows under the pointer by itself.
Item {
    id: root

    default property alias content: extra.data
    property string title
    property string body
    property bool shown: false
    // The control's own key, as a combination (`?`, `Ctrl+K`): the card names it beside the title.
    property string combination: ""
    property bool floating: true
    // Where the card sits across its control: "start", its left edge on the control's, or "end",
    // its right edge on the control's.
    property string held: "start"
    // The box the card keeps inside, a panel, rather than the whole window; it opens below where
    // the box leaves no room above.
    property Item within: null
    // Whether the control shows whole where it is: one scrolled out of its view, even part way,
    // shows no card, as a `Hint` shows no bubble. Read as the card is placed.
    property bool inView: true
    // What lies behind the card's glass in its own window, as `Popover.behind`.
    property Item behind: null

    // The control is disabled and the pointer is over it. A disabled control hears no pointer, so
    // the window's does. It is gone before the tooltip as a window closes.
    readonly property bool explaining: pointer !== null && pointer.hovered && !root.enabled && root.visible && root.host !== null && root.contains(root.mapFromItem(root.host, pointer.point.position))
    readonly property bool open: root.shown || root.explaining

    readonly property bool keyed: root.combination !== ""
    // What a geometry dump leaves out: a floating card is no part of the page's flow; the dump
    // reads the card itself, as part of its control, while it shows.
    readonly property bool overlay: root.floating
    readonly property Item floated: root.floating && root.open ? card : null
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Where the card floats: the window's content item, or the control when there is no window.
    readonly property Item host: Window.window ? Window.window.contentItem : null

    // Puts the floating card over the control, on whole device pixels. A place in the window isn't
    // a binding, so it is worked out after each frame drawn while the card shows: it follows a
    // panel sliding in, and costs nothing while nothing moves.
    function place(): void {
        if (!root.floating || !root.host || !root.open)
            return;
        root.inView = K.Look.unclipped(root);
        const at = root.mapToItem(root.host, 0, 0);
        const box = root.within ? root.within.mapToItem(root.host, 0, 0) : Qt.point(0, 0);
        const left = box.x;
        const right = root.within ? box.x + root.within.width : root.host.width;
        const above = at.y - Tokens.space.s8 - card.height;
        const below = at.y + root.height + Tokens.space.s8;
        const start = root.held === "end" ? at.x + root.width - card.width : at.x;
        floater.x = K.Look.snap(Math.max(left, Math.min(start, right - card.width)), root.dpr);
        floater.y = K.Look.snap(above < box.y ? below : above, root.dpr);
    }

    anchors.fill: root.floating ? root.parent : undefined
    implicitWidth: root.floating ? 0 : card.implicitWidth
    implicitHeight: root.floating ? 0 : card.implicitHeight
    z: 1
    onOpenChanged: root.place()
    Component.onCompleted: Qt.callLater(root.place)

    HoverHandler {
        id: pointer

        parent: root.host
        enabled: root.floating && !root.enabled && root.visible
    }

    Connections {
        target: root.floating && root.open ? root.Window.window : null

        function onFrameSwapped() {
            root.place();
        }
    }

    Item {
        id: floater

        readonly property bool overlay: root.floating

        parent: root.floating ? (root.host ?? root) : root
        z: 1
        width: card.width
        height: card.height
        // Its control's visibility, which it no longer inherits on the window's content item.
        visible: floater.opacity > 0 && root.visible
        opacity: !root.floating || root.open && root.inView ? 1 : 0

        Behavior on opacity {
            NumberAnimation {
                duration: Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }
        }

        Item {
            id: card

            readonly property var probe: ({
                    role: "component",
                    name: "Tooltip",
                    floats: root.floating,
                    variant: root.keyed ? "key" : "",
                    fixed: {
                        width: false,
                        height: false
                    }
                })

            implicitWidth: surface.implicitWidth
            implicitHeight: surface.implicitHeight
            width: implicitWidth
            height: implicitHeight

            K.Popover {
                id: surface

                width: implicitWidth
                height: implicitHeight
                behind: root.behind
                setting: root.floating && !root.behind ? 1 : -1
                room: Tokens.size.tooltip
                insetX: Tokens.space.s12
                insetY: Tokens.space.s8

                Named {
                    visible: root.keyed && root.body === ""
                }

                K.Stack {
                    visible: root.keyed && root.body !== ""
                    gap: Tokens.space.s4

                    Named {
                    }

                    K.Text {
                        text: root.body
                        style: Tokens.type.small
                        color: Tokens.color.on_surface_variant
                    }
                }

                K.Stack {
                    visible: !root.keyed
                    gap: Tokens.space.s8

                    K.Stack {
                        gap: Tokens.space.s4

                        K.Text {
                            text: root.title
                            style: Tokens.type.label
                        }

                        K.Text {
                            visible: root.body !== ""
                            text: root.body
                            style: Tokens.type.small
                            color: Tokens.color.on_surface_variant
                        }
                    }

                    K.Slot {
                        id: extra

                        visible: children.length > 0
                    }
                }
            }
        }
    }

    // The name, and its key's keycaps after it.
    component Named: K.Row {
        gap: Tokens.space.s12
        align: "centre"

        K.Text {
            text: root.title
            style: Tokens.type.label
        }

        K.Row {
            gap: Tokens.space.s4
            align: "centre"

            Repeater {
                model: root.keyed ? K.Keys.split(root.combination) : []

                K.Keycap {
                    required property string modelData

                    key: modelData
                }
            }
        }
    }
}
