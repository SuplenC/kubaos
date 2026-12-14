import QtQuick
import KubaOS.Components as K

// A list beside the detail of its selected row, as a shell panel lays them out: the Command menu.
// On the shell's glass at a card's corner, 16 inside and 12 between its parts: the head (a search
// field), the body, and under a hairline across the panel the footer, a small control tall. The
// body is the list in its well beside the pane, the selected row in full, where the panel is wide
// enough for one; or, while not `listing`, whatever else its owner draws there.
//
// It is measured by the screen it opens on, so nothing resizes as rows, the pane or a line of the
// footer come and go. Every measure is a token or a whole count of one, so the panel's edges land
// on the 4 grid, and on whole device pixels at every supported scale.
//
// An app's window lays a list and its detail out another way: `kubaos-ui`'s
// `template::list_detail`.
Item {
    id: root

    // The screen it opens on, in logical pixels.
    property real screenWidth: 0
    property real screenHeight: 0
    // A sample of this many rows in place of the screen's, on a panel with no pane; 0 for the
    // screen's.
    property int few: 0

    // The head's rows, one under the other.
    property alias head: head.data
    // Over the list, 12 clear of it: an app's intro card.
    property alias above: aboveRoom.data
    // The list, in the well: a `ListRows` or a view of the owner's, filling it.
    property alias list: well.view
    // The body in the list's and the pane's place, while not `listing`.
    property alias other: otherRoom.data
    // The footer's line.
    property alias foot: footRoom.data
    // Over the panel, its glass able to blur what is under it (`under`): a popover, a toast.
    property alias over: overRoom.data
    readonly property alias under: underneath

    // Whether the body is the list.
    property bool listing: true
    // The list has no rows: its empty state in the well's place.
    property bool empty: false
    property string emptyTitle: ""
    property string emptyBody: ""

    // How far the body has yet to slide, and how faded in it is: a View pushed or popped.
    property real slide: 0
    property real settle: 1

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The room between its parts.
    readonly property int gap: K.Tokens.space.s12
    readonly property int padding: K.Tokens.space.s16
    // Half the screen's width, from one column to two.
    readonly property int panelWidth: Math.max(K.Tokens.size.column, Math.min(K.Tokens.size.column * 2, root.onGrid(root.screenWidth / 2)))
    // The pane shows on a panel as wide as a dialog beside a rail, and takes two fifths of the
    // room, a rail at the least.
    readonly property bool paneFits: root.panelWidth >= K.Tokens.size.dialog + K.Tokens.size.rail
    readonly property real paneShare: 0.4
    readonly property int paneWidth: root.paneFits ? Math.max(K.Tokens.size.rail, root.onGrid((root.panelWidth - root.padding * 2 - root.gap) * root.paneShare)) : 0
    readonly property bool paneShown: root.paneFits && root.listing
    // A row and the gap under it.
    readonly property int pitch: K.Tokens.size.row_two_line + K.Tokens.space.s4
    // Everything but the body.
    readonly property int chrome: root.padding * 2 + root.gap * 3 + K.Tokens.size.control_md + K.Tokens.size.control_sm
    // Rows fill about two thirds of the screen's height, so a taller screen shows more of them.
    readonly property int minRows: 8
    readonly property int maxRows: 14
    readonly property int rows: root.few > 0 && !root.paneFits ? root.few : Math.max(root.minRows, Math.min(root.maxRows, Math.floor((root.screenHeight * 0.64 - root.chrome) / root.pitch)))
    readonly property int bodyHeight: root.rows * root.pitch - K.Tokens.space.s4
    readonly property int panelHeight: root.chrome + root.bodyHeight
    // Its top, two fifths of the height it leaves free: the screen's optical centre.
    readonly property int screenTop: root.onGrid((root.screenHeight - root.panelHeight) * 0.4)
    // The body's room now, which lines added to the head take from.
    readonly property real bodyRoom: body.height
    // Where the hairline over the footer is, down the panel.
    readonly property real ruleY: root.padding + rule.y
    readonly property var probe: ({
            role: "component",
            name: "ListDetail",
            variant: "menu",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    // `v` down to the 4 grid.
    function onGrid(v: real): int {
        return Math.floor(v / K.Tokens.rules.grid) * K.Tokens.rules.grid;
    }

    // Shows `entry` in the pane, crossfading if `fade`; null for no row. See `ListDetailPane`.
    function show(entry: var, fade: bool): void {
        pane.show(entry, fade);
    }

    function relayout(): void {
        head.relayout();
        aboveRoom.relayout();
        pane.relayout();
    }

    implicitWidth: root.panelWidth
    implicitHeight: root.panelHeight

    Item {
        id: underneath

        anchors.fill: parent

        K.Glass {
            anchors.fill: parent
        }

        Item {
            id: parts

            readonly property var probe: ({
                    role: "layout",
                    axis: "y",
                    gap: root.gap,
                    align: "start"
                })

            x: root.padding
            y: root.padding
            width: root.width - root.padding * 2
            height: root.height - root.padding * 2

            K.Slot {
                id: head

                width: parts.width
                fill: true
                gap: root.gap
            }

            // The panel inside its ring, which cuts the body as it slides: a View pushed or popped
            // travels further than the panel's padding, and is never drawn over the ring or past
            // it.
            Item {
                id: inside

                readonly property real edge: K.Look.hairline(root.dpr)

                x: inside.edge - root.padding
                y: inside.edge - root.padding
                width: root.width - inside.edge * 2
                height: root.height - inside.edge * 2
                clip: true

                Item {
                    id: body

                    readonly property var probe: ({
                            role: "layout",
                            axis: root.listing ? "x" : "y",
                            gap: root.listing ? root.gap : 0,
                            align: "start"
                        })

                    x: root.padding - inside.edge
                    y: root.padding - inside.edge + head.height + root.gap
                    width: parts.width
                    height: rule.y - root.gap - head.height - root.gap
                    opacity: root.settle
                    transform: Translate {
                        x: root.slide
                    }

                    Item {
                        id: listRoom

                        readonly property var probe: ({
                                role: "layout",
                                axis: "y",
                                gap: 0,
                                align: "start"
                            })

                        width: body.width - (root.paneShown ? root.paneWidth + root.gap : 0)
                        height: body.height
                        visible: root.listing

                        K.Slot {
                            id: aboveRoom

                            width: listRoom.width
                            fill: true
                        }

                        Item {
                            readonly property var probe: ({
                                    role: "spacer",
                                    fill: false
                                })

                            y: aboveRoom.height
                            width: root.gap
                            height: root.gap
                            visible: aboveRoom.height > 0
                        }

                        K.ScrollingList {
                            id: well

                            y: aboveRoom.height > 0 ? aboveRoom.height + root.gap : 0
                            width: listRoom.width
                            height: listRoom.height - y
                            // Not hidden: a view hidden drops its rows' fades.
                            opacity: root.empty ? 0 : 1
                        }

                        // Laid out once, while the panel is built, and shown by its opacity, so
                        // showing it never waits on a layout pass.
                        K.EmptyState {
                            y: well.y + K.Look.centre(well.height - implicitHeight, root.dpr)
                            width: listRoom.width
                            opacity: root.empty ? 1 : 0
                            icon: "search_off"
                            title: root.emptyTitle
                            body: root.emptyBody
                        }
                    }

                    K.ListDetailPane {
                        id: pane

                        x: body.width - width
                        width: root.paneWidth
                        height: body.height
                        visible: root.paneShown
                    }

                    Item {
                        id: otherRoom

                        anchors.fill: parent
                        visible: !root.listing
                    }
                }
            }

            // The hairline over the footer runs across the whole panel, at the top of the gap over
            // it, so the panel stays a whole number of pixels tall.
            Item {
                id: rule

                readonly property var probe: ({
                        role: "box"
                    })

                y: footRoom.y - root.gap
                width: parts.width

                K.Divider {
                    x: -root.padding
                    width: root.width
                    height: implicitHeight
                }
            }

            Item {
                id: footRoom

                readonly property var probe: ({
                        role: "layout",
                        axis: "x",
                        gap: 0,
                        align: "centre"
                    })

                y: parts.height - height
                width: parts.width
                height: K.Tokens.size.control_sm
            }
        }
    }

    Item {
        id: overRoom

        anchors.fill: parent
    }
}
