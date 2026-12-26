import QtQuick
import KubaOS.Components as K

// The inside of a shell panel's `Sheet`, a template: the header band, its title over its subtitle
// line and the panel's icon buttons at its end; the tabs, if it has them; the body, the only part
// that scrolls; and a footer band, if it has one. The bands and the body are `space.s16` apart, the
// panel `space.s16` inside at its top and its foot, and each takes the container's padding at its
// sides.
//
// It is as tall as its content, up to `tallest`; past that only the body gives up height and
// scrolls, under a fade over the gap above it. It is `size.panel` wide, or as wide as its body
// (`sized`). The subtitle line is always there, so nothing under it ever moves.
Item {
    id: root

    property string title: ""
    // The line under the title: the panel's pun, or its status. Never empty.
    property string subtitle: ""
    // The subtitle line's colour: a pun that warns takes its state's colour, as the system
    // monitor's mood line does.
    property color subtitleColor: Tokens.color.on_surface_variant
    // The panel's icon buttons, at the end of the header band.
    property alias actions: headRow.data
    // Tabs right under the header, which don't scroll.
    property alias tabs: tabsBand.content
    default property alias content: scroll.content
    // The footer band's action, at its end.
    property alias footer: footRow.data
    // As wide as its body rather than `size.panel`.
    property bool sized: false
    // The most height it may take: its sheet's `room`.
    property real tallest: Infinity
    // The least: a panel that reaches from the bar to the screen's foot whatever it holds.
    property real least: 0
    property alias contentY: scroll.contentY
    // How far the body can scroll.
    readonly property alias travel: scroll.travel

    readonly property int padding: Tokens.space.s16
    readonly property bool hasTabs: tabsBand.content.length > 0
    readonly property bool hasFooter: footRow.children.length > 1
    // The height of all but the body.
    readonly property real bands: {
        const above = root.padding + header.height + (root.hasTabs ? root.padding + tabsBand.height : 0) + root.padding;
        return above + (root.hasFooter ? root.padding + footerBand.height : 0) + root.padding;
    }
    readonly property real bodyWidth: Array.from(scroll.content).reduce((widest, kid) => Math.max(widest, kid.implicitWidth ?? 0), 0)
    readonly property var probe: ({
            role: "component",
            name: "PanelPage",
            variant: [root.hasTabs ? "tabs" : "", root.hasFooter ? "footer" : "", root.sized ? "sized" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: !root.sized,
                height: false,
                holds: true
            }
        })

    implicitWidth: root.sized ? root.bodyWidth + 2 * Tokens.containerPaddingAround(root.bodyWidth) : Tokens.size.panel
    implicitHeight: Math.min(root.tallest, Math.max(root.least, root.bands + scroll.natural))

    K.Container {
        id: header

        // Over the body's fade, so a tooltip hanging under the header is never faded.
        z: 1
        y: root.padding
        width: root.width
        height: implicitHeight

        K.Row {
            id: headRow

            fill: true
            gap: Tokens.space.s8
            align: "centre"

            K.Stack {
                fill: true

                K.Text {
                    text: root.title
                    style: Tokens.type.heading
                    maximumLines: 1
                }

                K.Text {
                    text: root.subtitle
                    style: Tokens.type.small
                    color: root.subtitleColor
                    maximumLines: 1
                }
            }
        }
    }

    K.Container {
        id: tabsBand

        visible: root.hasTabs
        z: 1
        y: header.y + header.height + root.padding
        width: root.width
        height: implicitHeight
    }

    K.Container {
        id: body

        y: (root.hasTabs ? tabsBand.y + tabsBand.height : header.y + header.height) + root.padding
        width: root.width
        height: Math.max(0, root.height - root.bands)

        K.Scroll {
            id: scroll

            implicitHeight: Math.max(0, Math.min(scroll.natural, root.height - root.bands))
            roomAbove: root.padding
            roomBelow: root.padding
            endsCard: !root.hasFooter
            headFade: true
            thumbOut: body.padding
        }
    }

    K.Container {
        id: footerBand

        visible: root.hasFooter
        y: root.height - root.padding - height
        width: root.width
        height: implicitHeight

        K.Row {
            id: footRow

            fill: true
            gap: Tokens.space.s8
            align: "centre"

            K.Fill {
            }
        }
    }
}
