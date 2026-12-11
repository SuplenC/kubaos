import QtQuick
import KubaOS.Components as K

// Where a dragged row lands: `kubaos-ui`'s `list::dropping`. A pill in the accent, the thin stroke
// thick, in the middle of the gap `above` `row`, or of the one under it, as long as the rows'
// words. It takes no room of its own: a list's layout passes it over.
Rectangle {
    id: root

    // The row it lies beside, among the same parent's children.
    required property Item row
    property bool below: false

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Out of its layout's flow.
    readonly property bool hung: true
    readonly property real gap: Tokens.space.s4
    readonly property var probe: ({
            role: "component",
            name: "ListDropLine",
            variant: "",
            fixed: {
                width: false,
                height: false
            },
            over: true,
            overhangs: true
        })

    x: root.row ? root.row.x + Tokens.space.s12 : 0
    y: root.row ? root.row.y + (root.below ? root.row.height + root.gap : 0) - K.Look.snap((root.gap + height) / 2, root.dpr) : 0
    z: 1
    width: root.row ? root.row.width - Tokens.space.s12 * 2 : 0
    height: K.Look.thin(root.dpr)
    radius: Tokens.radius.full
    color: Tokens.color.primary
}
